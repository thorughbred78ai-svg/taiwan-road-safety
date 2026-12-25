#!/usr/bin/env python3
"""Telegram query/push example for taiwan-road-safety.

Standard library only. The bot token is read from the environment and is
never stored in this repository. Only chat IDs listed in
TELEGRAM_ALLOWED_CHAT_IDS may query data or subscribe to pushes.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

API_BASE = os.environ.get("ROAD_API_BASE", "http://127.0.0.1:8914").rstrip("/")
STATE_PATH = Path(os.environ.get("TELEGRAM_STATE_PATH", "telegram_subscriptions.json"))
PUSH_INTERVAL_SECS = int(os.environ.get("TELEGRAM_PUSH_INTERVAL_SECS", "21600"))
MAX_MESSAGE = 3900

HELP = """台灣道安開放平台 / Taiwan road safety
/summary [縣市] - A1 事故彙總
/hotspots [縣市] - 肇事熱點 Top 5（風險分數排序）
/topics - 專題分析（機車／酒駕／行人／校園關鍵字）
/sources - 資料集目錄
/subscribe [縣市或關鍵字] - 訂閱新 A1 事故推播
/unsubscribe - 取消訂閱
/subscriptions - 查看訂閱
/id - 顯示 chat id（設定白名單用）
也可直接輸入：彙總、熱點
非官方平台；統計應經專業判斷，不得作為行政處分或歸責認定唯一依據。"""
ALIASES = {"彙總": "/summary", "熱點": "/hotspots"}

PUSH_HEADING = "🔔 新 A1 事故"


def view(county: str = "") -> dict[str, Any]:
    params: dict[str, Any] = {"key": "a1"}
    if county:
        params["county"] = county
    return api_get("/api/view", params)


def top_text(rows: list[dict[str, Any]], limit: int = 5) -> str:
    parts = []
    for row in rows[:limit]:
        name = row.get("name") or row.get("key") or row.get("label") or ""
        count = row.get("count", row.get("value", ""))
        parts.append(f"{name} {count}".strip())
    return "、".join(parts)


def format_summary(data: dict[str, Any], county: str = "") -> str:
    dataset = data.get("dataset") or {}
    summary = data.get("summary") or {}
    by_county = (data.get("stats") or {}).get("by_county") or []
    lines = [
        f"📊 A1 事故彙總{('（' + county + '）') if county else ''}",
        f"資料集：{dataset.get('label_zh', 'A1')}｜抓取：{dataset.get('fetched_at', '?')}",
        f"事故：{summary.get('accidents', '?')} 件｜死亡：{summary.get('deaths', '?')}｜受傷：{summary.get('injured', '?')}",
    ]
    if by_county and not county:
        lines.append(f"主要縣市：{top_text(by_county)}")
    lines.append("統計應經專業判斷，不得作為行政處分或歸責認定唯一依據。")
    return clip("\n".join(lines))


def format_hotspots(data: dict[str, Any], county: str = "") -> str:
    hotspots = data.get("hotspots") or []
    if not hotspots:
        return "📍 肇事熱點\n查無符合熱點。"
    lines = [f"📍 肇事熱點 Top {min(5, len(hotspots))}{('（' + county + '）') if county else ''}（風險=死亡×10+受傷×2+件數，未校正車流量）"]
    for i, h in enumerate(hotspots[:5], 1):
        lines.append(
            f"{i}. {h.get('county', '')} {h.get('location', '')}｜風險 {h.get('risk', '?')}｜"
            f"{h.get('accidents', '?')} 件，死亡 {h.get('deaths', '?')}、受傷 {h.get('injured', '?')}"
        )
    return clip("\n".join(lines))


def format_topics(data: dict[str, Any]) -> str:
    topics = data.get("topics") or {}
    labels = {"moto": "機車", "drunk": "酒駕（主要肇因）", "pedestrian": "行人涉入", "school": "校園關鍵字"}
    lines = ["🧩 A1 專題分析"]
    for key, label in labels.items():
        t = topics.get(key) or {}
        lines.append(f"{label}：{t.get('accidents', '?')} 件（{t.get('share_pct', '?')}%）｜死亡 {t.get('deaths', '?')}、受傷 {t.get('injured', '?')}")
    lines.append("校園周邊僅地點關鍵字判定，非實際半徑範圍，件數必然低估。")
    return clip("\n".join(lines))


def format_sources(data: dict[str, Any]) -> str:
    datasets = data.get("datasets") or []
    lines = [f"🗂️ 資料集目錄（{len(datasets)} 個）"]
    for d in datasets[:10]:
        key_note = "（需自備金鑰）" if d.get("key_required") else ""
        lines.append(f"- {d.get('key', '')}：{d.get('label_zh', '')}{key_note}")
    return clip("\n".join(lines))


def format_accident(item: dict[str, Any]) -> str:
    lines = [f"🚨 {item.get('date', '')} {item.get('time', '')}｜{item.get('county', '')} {item.get('location', '')}"]
    lines.append(f"死亡 {item.get('deaths', '?')}、受傷 {item.get('injured', '?')}")
    if item.get("cause"):
        lines.append(f"主要肇因：{item['cause']}")
    return "\n".join(lines)


def fetch_items(keyword: str = "") -> list[dict[str, Any]]:
    county = keyword if keyword.endswith(("市", "縣")) else ""
    data = view(county)
    items = []
    for row in data.get("table") or []:
        text = format_accident(row)
        if keyword and keyword not in text:
            continue
        items.append({"id": f"{row.get('date', '')}|{row.get('time', '')}|{row.get('location', '')}", "text": text})
    return items


def handle_command(command: str, arg: str) -> str | None:
    if command == "/summary":
        return format_summary(view(arg), arg)
    if command == "/hotspots":
        return format_hotspots(view(arg), arg)
    if command == "/topics":
        return format_topics(view())
    if command == "/sources":
        return format_sources(api_get("/api/sources"))
    return None


def format_sample() -> str:
    return format_accident({"date": "2026-12-25", "time": "08:00", "county": "桃園市",
                            "location": "示範路", "deaths": 1, "injured": 0, "cause": "示範肇因"})


def self_test_extra() -> None:
    assert "桃園市" in format_sample()
    assert "事故：10" in format_summary({"dataset": {}, "summary": {"accidents": 10}, "stats": {}})


def dry_run() -> str:
    data = view()
    return format_summary(data) + "\n\n" + format_hotspots(data)


def allowed_chat_ids() -> set[str]:
    raw = os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "")
    return {part.strip() for part in raw.split(",") if part.strip()}


def is_authorized(chat_id: Any) -> bool:
    return str(chat_id) in allowed_chat_ids()


def api_get(path: str, params: dict[str, Any] | None = None) -> dict[str, Any]:
    url = API_BASE + path
    if params:
        url += "?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=90) as resp:
        return json.loads(resp.read().decode("utf-8"))


def clip(text: str) -> str:
    return text if len(text) <= MAX_MESSAGE else text[: MAX_MESSAGE - 20] + "\n…（已截斷）"


def load_state() -> dict[str, Any]:
    if not STATE_PATH.exists():
        return {"subscriptions": {}}
    try:
        data = json.loads(STATE_PATH.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {"subscriptions": {}}
    if not isinstance(data.get("subscriptions"), dict):
        data["subscriptions"] = {}
    return data


def save_state(state: dict[str, Any]) -> None:
    tmp = STATE_PATH.with_suffix(STATE_PATH.suffix + ".tmp")
    tmp.write_text(json.dumps(state, ensure_ascii=False, indent=2), encoding="utf-8")
    tmp.replace(STATE_PATH)


def subscribe(chat_id: Any, keyword: str, state: dict[str, Any]) -> str:
    items = fetch_items(keyword)
    state["subscriptions"][str(chat_id)] = {
        "keyword": keyword,
        "seen_ids": [str(item["id"]) for item in items if item.get("id")],
    }
    save_state(state)
    return f"已訂閱「{keyword or '全部'}」推播（目前 {len(items)} 筆作為基準，不補推舊資料）。"


def new_push_messages(state: dict[str, Any]) -> list[tuple[str, str]]:
    """Return (chat_id, text) for newly seen matching items; updates state."""
    messages: list[tuple[str, str]] = []
    changed = False
    for chat_id, sub in list(state.get("subscriptions", {}).items()):
        keyword = str(sub.get("keyword") or "")
        items = fetch_items(keyword)
        seen = set(sub.get("seen_ids") or [])
        fresh = [item for item in items if str(item.get("id")) not in seen]
        if fresh:
            body = "\n\n".join(item["text"] for item in fresh[:5])
            messages.append((chat_id, clip(f"{PUSH_HEADING}（{keyword or '全部'}，共 {len(fresh)} 筆）\n\n{body}")))
        sub["seen_ids"] = [str(item["id"]) for item in items if item.get("id")]
        changed = True
    if changed:
        save_state(state)
    return messages


def handle_text(chat_id: Any, text: str, state: dict[str, Any]) -> str:
    text = (text or "").strip()
    if text in {"/id", "id"}:
        return f"chat id: {chat_id}\n請將此值加入 TELEGRAM_ALLOWED_CHAT_IDS 後重新啟動。"
    if not is_authorized(chat_id):
        return "未授權的 chat。請先傳 /id，並由管理者加入白名單。"
    if text in ALIASES:
        text = ALIASES[text]
    parts = text.split(maxsplit=1)
    command = parts[0].split("@", 1)[0].lower() if parts else ""
    arg = parts[1].strip() if len(parts) > 1 else ""
    try:
        if command in {"/start", "/help"}:
            return HELP
        if command == "/subscribe":
            return subscribe(chat_id, arg, state)
        if command == "/unsubscribe":
            existed = state["subscriptions"].pop(str(chat_id), None) is not None
            save_state(state)
            return "已取消訂閱。" if existed else "目前沒有訂閱。"
        if command == "/subscriptions":
            sub = state["subscriptions"].get(str(chat_id))
            return f"目前訂閱：{sub.get('keyword') or '全部'}" if sub else "目前沒有訂閱。"
        result = handle_command(command, arg)
        if result is not None:
            return result
    except Exception as exc:  # keep bot alive; never echo token-bearing URLs
        return f"查詢失敗：{type(exc).__name__}。請確認本機平台已啟動（{API_BASE}）。"
    return HELP


class Telegram:
    def __init__(self, token: str):
        self.base = f"https://api.telegram.org/bot{token}"

    def call(self, method: str, payload: dict[str, Any]) -> dict[str, Any]:
        req = urllib.request.Request(
            f"{self.base}/{method}",
            data=json.dumps(payload).encode("utf-8"),
            headers={"Content-Type": "application/json"},
        )
        with urllib.request.urlopen(req, timeout=40) as resp:
            return json.loads(resp.read().decode("utf-8"))

    def send(self, chat_id: Any, text: str) -> None:
        self.call("sendMessage", {"chat_id": chat_id, "text": clip(text), "disable_web_page_preview": True})


def run_bot() -> int:
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    if not token:
        print("TELEGRAM_BOT_TOKEN is required", file=sys.stderr)
        return 2
    if not allowed_chat_ids():
        print("TELEGRAM_ALLOWED_CHAT_IDS is empty; only /id will answer", file=sys.stderr)
    tg = Telegram(token)
    state = load_state()
    offset = 0
    next_push = time.monotonic() + PUSH_INTERVAL_SECS
    while True:
        try:
            data = tg.call("getUpdates", {"offset": offset, "timeout": 5})
            for update in data.get("result", []):
                offset = max(offset, int(update.get("update_id", 0)) + 1)
                message = update.get("message") or {}
                chat_id = (message.get("chat") or {}).get("id")
                if chat_id is not None and message.get("text"):
                    tg.send(chat_id, handle_text(chat_id, message["text"], state))
            if time.monotonic() >= next_push:
                for chat_id, text in new_push_messages(state):
                    if is_authorized(chat_id):
                        tg.send(chat_id, text)
                next_push = time.monotonic() + PUSH_INTERVAL_SECS
        except KeyboardInterrupt:
            return 0
        except Exception as exc:
            print(f"polling error: {type(exc).__name__}", file=sys.stderr)
            time.sleep(5)


def self_test() -> int:
    os.environ["TELEGRAM_ALLOWED_CHAT_IDS"] = "123"
    state: dict[str, Any] = {"subscriptions": {}}
    assert "未授權" in handle_text(999, "/help", state)
    assert "123" in handle_text(123, "/id", state)
    self_test_extra()
    print("self-test ok")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="offline logic test")
    parser.add_argument("--dry-run", action="store_true", help="query local API and print, no Telegram")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.dry_run:
        print(dry_run())
        return 0
    return run_bot()


if __name__ == "__main__":
    raise SystemExit(main())
