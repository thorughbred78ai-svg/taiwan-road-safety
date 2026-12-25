---
name: taiwan-road-safety
description: "警政署A1/A2事故地圖、熱點聚集與風險排序、主題分析（機車/酒駕/行人/校園關鍵字）、統計儀表板與去識別CSV下載；資料即時抓取開放資料並快取。NPA A1/A2 crash map, hotspot clustering and risk ranking, topic analysis, statistics dashboard and de-identified CSV download; open data fetched live with cache. 使用者要查交通事故熱點/風險排序、縣市或主題（機車、酒駕、行人、校園周邊）事故統計，或下載去識別事故CSV時。Use for crash hotspots, topic statistics and de-identified crash CSV."
---

# 台灣道安開放平台（taiwan-road-safety）

**Taiwan Road Safety Open Platform** · Creator: HHHuang · License: MIT · Repo: https://github.com/thorughbred78ai-svg/taiwan-road-safety

## 用途與觸發時機 / Purpose & when to use

警政署A1/A2事故地圖、熱點聚集與風險排序、主題分析（機車/酒駕/行人/校園關鍵字）、統計儀表板與去識別CSV下載；資料即時抓取開放資料並快取。NPA A1/A2 crash map, hotspot clustering and risk ranking, topic analysis, statistics dashboard and de-identified CSV download; open data fetched live with cache.

觸發：使用者要查交通事故熱點/風險排序、縣市或主題（機車、酒駕、行人、校園周邊）事故統計，或下載去識別事故CSV時。Use for crash hotspots, topic statistics and de-identified crash CSV.

## 安裝與啟動 / Install & run

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-road-safety.git
cd taiwan-road-safety
cargo run --release   # http://127.0.0.1:8914（binary名稱 taiwan-road-safety）
# 或下載 GitHub Releases 的 Linux x86_64 binary 直接執行（若該 repo 有 release）
curl http://127.0.0.1:8914/api/health   # 先確認服務已啟動
```

環境變數 / Environment: `PORT`（預設8914）、`IDLE_TIMEOUT_SECS`（預設600，0停用）。
另有 `systemd/` socket activation 單位（127.0.0.1:8914、閒置600秒自動停）可供本機常駐喚醒。

服務僅綁 `127.0.0.1:8914`、無登入、無需 Authorization header。Agent 呼叫前先打健康檢查；連不上時先啟動服務（或確認 socket activation），不要假造結果。The service binds localhost only; health-check before calling and never fabricate results if it is down.

## API 端點 / API endpoints

完整說明見 [docs/API.md](docs/API.md)；MCP 包裝方式見 [mcp/README.md](mcp/README.md)（本 repo 未內建 MCP server，以 HTTP 呼叫為準）。

| 方法 Method | 路徑 Path | 說明 Description | 輸入 Input | 輸出 Output |
|---|---|---|---|---|
| GET | `/` | 網頁介面 Web UI | - | HTML |
| GET | `/api/health` | 健康檢查 | - | JSON {status,service,version} |
| GET | `/api/sources` | 資料集目錄、授權、個資說明（含需自備金鑰的TDX） | - | JSON {datasets[{key,label_zh,label_en,data_gov_tw,key_required,url,...}]} |
| GET | `/api/view` | 事故檢視（地圖點、熱點、統計） | query key?=a1|a2-01..a2-12|hist-110-a1,county?,vehicle?,topic?=all|moto|drunk|pedestrian|school,month?,grid?=0.005|0.01,refresh?=1 | JSON {dataset{key,label_zh,source_url,fetched_at,total_accidents,has_cause},統計/熱點/點位} |
| GET | `/api/export.csv` | 去識別CSV下載（同view篩選參數） | query 同/api/view | CSV |

## curl 範例 / Examples

```bash
curl http://127.0.0.1:8914/api/health
curl http://127.0.0.1:8914/api/sources
curl "http://127.0.0.1:8914/api/view?key=a1&topic=all"
curl "http://127.0.0.1:8914/api/view?key=a2-01&county=桃園市&topic=moto&grid=0.005"
curl "http://127.0.0.1:8914/api/export.csv?key=a1" -o crashes.csv
```

## 輸入輸出 / Input & output notes

key預設與合法值以/api/sources目錄為準（a1、a2-01..a2-12、hist-110-a1等）；refresh=1強制重新抓取上游。資料抓取後快取於記憶體，上游失敗回502 JSON {error}。export.csv為去識別資料，仍須依OGDL授權標示來源。examples/另有sdk.py、sdk.js與Rust範例。

## 限制 / Limitations

- 校園周邊：資料無學校座標與距離欄位，僅以發生地點文字關鍵字判定，非實際校園半徑範圍，件數必然低估。
- 酒駕：以主要肇因含「酒醉（後）駕駛」判定；歷史資料（6欄格式）無肇因欄位，酒駕與肇因/天候/光線/年齡統計為空，介面明示不假造。
- 熱點分數：相對排序工具，未做車流量（曝光量）校正；A2少數無效座標已排除於地圖與熱點、保留於清單；板橋500公尺網格單月758件可能含來源定位聚集，解讀請留意。
- 即時資料：警政署定期更新，本平台抓取後快取於記憶體，可用refresh=1更新；非秒級即時。
- TDX需自行申請金鑰，本服務未內建金鑰；實際可用API與額度依TDX會員權限。

## 安全 / Safety

僅綁127.0.0.1、免金鑰；會對警政署開放資料發出唯讀HTTPS請求並快取。事故資料涉個資敏感性，僅用去識別匯出、勿嘗試再識別；TDX金鑰由使用者自備，不得寫入repo。

- 不要把任何金鑰/token 寫入本檔、README、程式碼或 commit；需要金鑰時用環境變數或單次請求帶入，範例一律佔位符。Never commit keys/tokens; use environment variables or per-request fields with placeholders in docs.
- 本工具為輔助參考，AI 產出須經使用者專業判斷，不得作為行政處分/正式判定之唯一依據。AI output requires professional human judgment and must not be the sole basis for official decisions.

## 雙語摘要 / Bilingual summary

- 繁體中文：台灣道安開放平台，本機 Rust axum 服務（`http://127.0.0.1:8914`），端點與限制如上表；先健康檢查、再呼叫、結果附限制說明。
- English: Taiwan Road Safety Open Platform, a local Rust axum service at `http://127.0.0.1:8914`. Health-check first, call the endpoints above, and report results together with the stated limitations.
