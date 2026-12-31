# MCP 調用說明 / MCP Invocation — taiwan-road-safety

台灣道安開放平台 / Taiwan Road Safety Open Platform · Creator: HHHuang · MIT

## 現況（誠實標示）/ Current state

**本 repo 未內建 MCP server**，也未發布 MCP 套件。服務本體是本機 HTTP（Rust axum，`http://127.0.0.1:8914`）；AI Agent 目前應直接以 HTTP/curl 呼叫（見 [../SKILL.md](../SKILL.md) 與 [../docs/API.md](../docs/API.md)）。若你的 MCP host 需要 tool 介面，可用任一通用 HTTP-to-MCP wrapper 把下表端點逐一映射為 tool；映射是呼叫端設定，不是本 repo 提供的程式。

**This repo does not ship an MCP server.** Call the local HTTP API directly, or map the endpoints below to tools with a generic HTTP-to-MCP wrapper on the caller side.

## 建議 tool 映射 / Suggested tool mapping

| Tool 名稱（建議） | 對應 HTTP | 用途 |
|---|---|---|
| `taiwan_road_safety_get_api_health` | GET `/api/health` | 健康檢查 |
| `taiwan_road_safety_get_api_sources` | GET `/api/sources` | 資料集目錄、授權、個資說明（含需自備金鑰的TDX） |
| `taiwan_road_safety_get_api_view` | GET `/api/view` | 事故檢視（地圖點、熱點、統計） |
| `taiwan_road_safety_get_api_export_csv` | GET `/api/export.csv` | 去識別CSV下載（同view篩選參數） |

## Wrapper 設定要點 / Wrapper configuration notes

- Base URL 固定 `http://127.0.0.1:8914`；先以 `GET /api/health` 健康檢查，服務未啟動時回報錯誤，不要回傳假造資料。
- Tool 的 input schema 直接採 [../docs/API.md](../docs/API.md) 表格的「輸入」欄；輸出原樣回傳 JSON/CSV/GeoJSON，錯誤時回傳 HTTP 狀態碼與錯誤訊息。
- 寫入型端點（POST/PUT）若有覆寫或持久化效果，wrapper 應標示為需確認操作，不要自動重試。
- 金鑰類參數（如有）只能由使用者當次提供或經環境變數注入 wrapper，**不得**寫入 wrapper 設定檔後 commit、不得寫入本 repo 任何檔案；文件與範例一律佔位符。
- 服務僅綁 127.0.0.1；wrapper 與服務應在同一台機器，不要為了遠端 MCP 把服務改綁公網位址。

## 設定範例 / Configuration example（通用 wrapper 概念示意，非本 repo 提供的程式）

```json
{
  "mcpServers": {
    "taiwan-road-safety": {
      "command": "<your-http-to-mcp-wrapper>",
      "args": ["--base-url", "http://127.0.0.1:8914"],
      "env": {}
    }
  }
}
```

實際欄位依你使用的 MCP host / wrapper 文件為準；重點是 base URL 指向本機服務且不內嵌任何金鑰。

## 直接呼叫範例 / Direct call examples

```bash
curl http://127.0.0.1:8914/api/health
curl http://127.0.0.1:8914/api/sources
curl "http://127.0.0.1:8914/api/view?key=a1&topic=all"
curl "http://127.0.0.1:8914/api/view?key=a2-01&county=<縣市名稱>&topic=moto&grid=0.005"
curl "http://127.0.0.1:8914/api/export.csv?key=a1" -o crashes.csv
```

## 限制 / Limitations

- 校園周邊：資料無學校座標與距離欄位，僅以發生地點文字關鍵字判定，非實際校園半徑範圍，件數必然低估。
- 酒駕：以主要肇因含「酒醉（後）駕駛」判定；歷史資料（6欄格式）無肇因欄位，酒駕與肇因/天候/光線/年齡統計為空，介面明示不假造。
- 熱點分數：相對排序工具，未做車流量（曝光量）校正；A2少數無效座標已排除於地圖與熱點、保留於清單；板橋500公尺網格單月758件可能含來源定位聚集，解讀請留意。
- 即時資料：警政署定期更新，本平台抓取後快取於記憶體，可用refresh=1更新；非秒級即時。
- TDX需自行申請金鑰，本服務未內建金鑰；實際可用API與額度依TDX會員權限。
