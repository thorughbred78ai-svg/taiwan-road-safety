# API 說明 / API Reference — taiwan-road-safety

台灣道安開放平台 / Taiwan Road Safety Open Platform · Creator: HHHuang · MIT

Base URL: `http://127.0.0.1:8914`（僅綁 127.0.0.1、無登入、無需 Authorization header；個別端點的金鑰需求見下表與限制）

警政署A1/A2事故地圖、熱點聚集與風險排序、主題分析（機車/酒駕/行人/校園關鍵字）、統計儀表板與去識別CSV下載；資料即時抓取開放資料並快取。NPA A1/A2 crash map, hotspot clustering and risk ranking, topic analysis, statistics dashboard and de-identified CSV download; open data fetched live with cache.

## 啟動 / Run

```bash
cargo run --release   # http://127.0.0.1:8914
curl http://127.0.0.1:8914/api/health
```

環境變數 / Environment: `PORT`（預設8914）、`IDLE_TIMEOUT_SECS`（預設600，0停用）。

## 端點 / Endpoints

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

## 輸入輸出 / Input & output

key預設與合法值以/api/sources目錄為準（a1、a2-01..a2-12、hist-110-a1等）；refresh=1強制重新抓取上游。資料抓取後快取於記憶體，上游失敗回502 JSON {error}。export.csv為去識別資料，仍須依OGDL授權標示來源。examples/另有sdk.py、sdk.js與Rust範例。

## 錯誤處理 / Errors

參數不合法時回 4xx 與 JSON 錯誤訊息（部分端點為中英雙語 `{error,error_zh}`）；上游資料抓取失敗時，具快取的端點回舊快取並標示 `stale`，無快取時回 502 類錯誤。Agent 應把錯誤原文與狀態碼回報使用者，不要以猜測值替代。On error, report the status code and message verbatim; do not substitute guessed values.

## 限制與安全 / Limitations & safety

- 校園周邊：資料無學校座標與距離欄位，僅以發生地點文字關鍵字判定，非實際校園半徑範圍，件數必然低估。
- 酒駕：以主要肇因含「酒醉（後）駕駛」判定；歷史資料（6欄格式）無肇因欄位，酒駕與肇因/天候/光線/年齡統計為空，介面明示不假造。
- 熱點分數：相對排序工具，未做車流量（曝光量）校正；A2少數無效座標已排除於地圖與熱點、保留於清單；板橋500公尺網格單月758件可能含來源定位聚集，解讀請留意。
- 即時資料：警政署定期更新，本平台抓取後快取於記憶體，可用refresh=1更新；非秒級即時。
- TDX需自行申請金鑰，本服務未內建金鑰；實際可用API與額度依TDX會員權限。

- 僅綁127.0.0.1、免金鑰；會對警政署開放資料發出唯讀HTTPS請求並快取。事故資料涉個資敏感性，僅用去識別匯出、勿嘗試再識別；TDX金鑰由使用者自備，不得寫入repo。
- 金鑰/token 不得寫入 repo 或文件；範例一律佔位符。Never write keys/tokens into the repo or docs.

## 日夜主題／六語／本機 AI（批次 B）/ Theme, six languages, local AI

- Primer+Linear 日間／夜間切換（hh-theme-v1，附加 CSS/JS，不改原操作；地圖圖磚/canvas/狀態色維持原色，深色非全頁）。
- 六語 UI（繁中/English/日本語/한국어/Français/Deutsch，`?lang=ja|ko|fr|de`）：部分翻譯，僅主要文案，未譯處維持繁中/英文並於 UI 標示。
- 本機 AI：摘要/分類/問答/異常偵測/報告草稿，Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載與 90°C 溫度降載/延後、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。
- 證據：`GET /api/evidence`，未記錄逐筆來源為 cannot_judge，不代表安全。PMTiles：`GET /api/pmtiles` 目前 cannot_judge（writer 已納入、collection 未接線，絕不回空檔）。
- 離線行為見上方離線小節；主題/六語/AI 卡為本機附加資源，AI 推論需本機 Ollama，雲端升級需操作者自備金鑰（mode 600，勿入 repo）。
- 截圖缺口：`docs/screenshot.png` 為改版前畫面（未含日夜切換與 AI 卡），待實機重拍，未偽造新圖。
