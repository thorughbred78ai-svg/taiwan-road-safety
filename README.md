# Taiwan Road Safety — Accident hotspots, ranked

> **Pain point:** Crash data rarely becomes action. This maps A1/A2 accidents and ranks hotspots, with motorcycle, drunk-driving and pedestrian themes.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-road-safety && cd taiwan-road-safety && cargo run --release → http://127.0.0.1:8914`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣道安開放平台（taiwan-road-safety）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-road-safety)](https://github.com/thorughbred78ai-svg/taiwan-road-safety/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![主畫面截圖 Screenshot](docs/screenshot.png)

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/taiwan-road-safety.git && cd taiwan-road-safety && cargo run --release`，然後開啟 <http://127.0.0.1:8914>。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/taiwan-road-safety/releases)。

創作者：HHHuang。授權：MIT（見 LICENSE）。**非官方平台，與內政部警政署及任何機關無隸屬關係；統計結果應經專業判斷後使用，不得作為行政處分、工程改善排序或歸責認定之唯一依據。**

Rust axum 單一服務（綁 `127.0.0.1:8914`，前端內嵌 binary；地圖 MapLibre GL JS CDN + OpenStreetMap／國土測繪中心 NLSC 圖磚，需網路），串接警政署交通事故開放資料（免金鑰）：

- **資料集**：即時 A1 類（24 小時內死亡，data.gov.tw 12818 CSV／57023 JSON）、即時 A2 類月別 ZIP（受傷，13139，115 年 1–12 月）、歷史交通事故（12197，102–110 年度 A1/A2 共 21 檔）；TDX 需自備金鑰，瀏覽器直連、不送本伺服器、不落地
- **事故地圖**：MapLibre GL JS，底圖 OSM／NLSC EMAP 切換，依死傷嚴重度優先顯示（上限 3,000 點並標明截斷），點位 popup 含日期、地點、死傷、肇因、車種
- **肇事熱點聚類與風險排名**：500 公尺／1 公里網格聚類，風險分數 = 死亡×10 + 受傷×2 + 件數，Top 50 表格 + 地圖熱點圈
- **專題分析**：機車、酒駕（主要肇因判定）、行人涉入、校園周邊（地點關鍵字判定，限制見下），含件數／死傷／占比／主要縣市／主要肇因／尖峰時段
- **統計儀表板**：縣市、24 小時時段、月份、星期、車種、主要肇因 Top 15、年齡層（彙總）、天候／光線／道路類別／事故型態；篩選：資料集、縣市、車種、專題、月份、網格
- **資料下載**：篩選後去識別 CSV（`/api/export.csv`）
- **SDK 範例**：Python（stdlib）／JavaScript（fetch）／Rust（ureq），見 `examples/` 與平台內 SDK 區塊
- **雙語介面**：繁體中文／English 即時切換（含分類值英譯對照；發生地點地址為專名，英文模式標示 zh-TW address）
- **個資處理**：當事者性別與確切年齡於解析時即捨棄，不儲存、不回傳、不進 CSV；年齡僅轉粗分齡層（未滿 18／18–24／25–44／45–64／65 以上／不明）做彙總統計。地點與座標依官方開放資料原樣呈現

## 資料實測（2026-12-25 建置時）

| 資料集 | 格式 | 來源列數 | 欄位 | 事故件數 | 備註 |
|---|---|---|---|---|---|
| 即時 A1（12818） | CSV 2.3MB | 3,642 當事者列 | 51 | 1,399 | 死亡 1,445、受傷 612；JSON 版（57023）total 3,642 一致 |
| 即時 A2 115 年 1 月（13139） | ZIP 3.6MB（內含 CSV 51MB） | 80,618 當事者列 | 51 | 35,739 | 受傷 47,736、死亡 0（A2 定義） |
| 歷史 110 年度 A1（12197） | CSV 0.3MB | 1,806 事故列 | 6 | 1,806 | 死亡 1,860；無肇因／天候／年齡欄位 |

當事者列以「日期+時間+地點」彙整為事故件。A1 專題實測：機車 984 件（70.3%）、行人涉入 383 件（27.4%）、酒駕肇因 57 件（4.1%）、校園關鍵字 7 件（0.5%）。A2 一月：機車 31,715 件（88.7%）、酒駕 304 件、行人 5,704 件、校園關鍵字 120 件。

## 限制（不假造）

- **校園周邊**：資料無學校座標與距離欄位，僅以發生地點文字含學校／國小／國中／高中／大學／學區等關鍵字判定，非實際校園半徑範圍，僅供初步篩選，件數必然低估。
- **酒駕**：以主要肇因含「酒醉（後）駕駛」判定；歷史資料（6 欄格式）無肇因欄位，酒駕與肇因／天候／光線／年齡統計為空，介面明示不假造。
- **熱點分數**：相對排序工具，未做車流量（曝光量）校正；座標為來源定位結果，A2 資料另有少數無效座標（如緯度 9），已排除於地圖與熱點、保留於清單。板橋一帶 500 公尺網格 A2 單月 758 件為 distinct 地點之資料原樣，可能含來源定位聚集，解讀時請留意。
- **即時資料**：警政署定期更新（A1 資料提供日期見來源檔尾），本平台抓取後快取於記憶體，可按「重新抓取來源」更新；非秒級即時。
- **TDX**：需自行申請金鑰；範例查詢為國道即時路況事件，實際可用 API 與額度依 TDX 會員權限。

## API

- `GET /api/health`、`GET /api/sources`（資料集目錄、授權、個資說明）
- `GET /api/view?key=a1|a2-01..a2-12|hist-110-a1[&county=&vehicle=&topic=all|moto|drunk|pedestrian|school&month=&grid=0.005|0.01&refresh=1]`
- `GET /api/export.csv?key=...`（同篩選參數，去識別）

## 部署（systemd socket activation）

`systemd/` 內含 user socket（127.0.0.1:8914）+ service（閒置 600 秒自動停止、mimalloc 環境變數 `MIMALLOC_ARENA_EAGER_COMMIT=0`、`MIMALLOC_PURGE_DELAY=0`）。mimalloc 為 Cargo feature default，`cargo build --release --no-default-features` 可停用。直接執行 binary 亦可（`PORT` 環境變數改埠、`IDLE_TIMEOUT_SECS=0` 停用閒置停止）。

## 資料來源與授權

資料來源：內政部警政署，經政府資料開放平臺取得——[12818](https://data.gov.tw/dataset/12818)、[57023](https://data.gov.tw/dataset/57023)、[13139](https://data.gov.tw/dataset/13139)、[12197](https://data.gov.tw/dataset/12197)；依政府資料開放授權條款第 1 版（OGDL v1）使用並註明來源。底圖：© OpenStreetMap contributors；國土測繪中心 NLSC EMAP。TDX：交通部運輸資料流通服務，需自備金鑰。

---

## Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/summary`、`/hotspots`、`/topics`、`/sources` 指令查詢與新 A1 事故訂閱推播。token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## English

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-road-safety)](https://github.com/thorughbred78ai-svg/taiwan-road-safety/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![Screenshot](docs/screenshot.png)

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/taiwan-road-safety.git && cd taiwan-road-safety && cargo run --release`, then open <http://127.0.0.1:8914>. Prebuilt Linux x86_64 binary: [Releases](https://github.com/thorughbred78ai-svg/taiwan-road-safety/releases).

Creator: HHHuang. License: MIT OR Apache-2.0 (see LICENSE). **Unofficial platform, not affiliated with the National Police Agency or any agency; use statistics with professional judgment, never as the sole basis for administrative action, improvement prioritisation, or liability.**

A single Rust axum service (binds `127.0.0.1:8914`, front end embedded; MapLibre GL JS CDN map with OpenStreetMap / NLSC tiles, network required) over National Police Agency crash open data (no key):

- **Datasets**: real-time A1 (fatal within 24h; data.gov.tw 12818 CSV / 57023 JSON), real-time A2 monthly ZIP (injury; 13139, ROC 115 months 1-12), historical crashes (12197, ROC 102-110 A1/A2, 21 files); TDX needs your own key, called browser-direct, never sent to this server or stored
- **Crash map**: MapLibre GL JS with OSM / NLSC EMAP basemap switch, severity-first display (cap 3,000 points, truncation noted), popups with date, location, casualties, cause, vehicles
- **Hotspot clustering and risk ranking**: 500 m / 1 km grid clustering, risk score = deaths x10 + injured x2 + crashes, top-50 table plus map circles
- **Topic analysis**: motorcycle, drunk driving (by primary cause), pedestrian involved, near schools (location keywords, limits below), with counts / casualties / share / top county / top cause / peak hour
- **Statistics dashboard**: county, 24-hour, month, weekday, vehicle, top-15 causes, age bands (aggregate), weather / light / road class / crash type; filters for dataset, county, vehicle, topic, month, grid
- **Download**: filtered de-identified CSV (`/api/export.csv`)
- **SDK examples**: Python (stdlib) / JavaScript (fetch) / Rust (ureq) in `examples/` and in the in-page SDK section
- **Bilingual UI**: Traditional Chinese / English instant switch (category values translated; location addresses are proper names, labelled zh-TW address in English mode)
- **Privacy**: party sex and exact age are discarded at parse time, never stored, returned, or exported; age becomes coarse bands (under 18 / 18-24 / 25-44 / 45-64 / 65+ / unknown) for aggregate statistics only. Location and coordinates are shown as published

## Measured data (at build time, 2026-12-25)

| Dataset | Format | Source rows | Fields | Crashes | Notes |
|---|---|---|---|---|---|
| Real-time A1 (12818) | CSV 2.3 MB | 3,642 party rows | 51 | 1,399 | 1,445 deaths, 612 injured; JSON edition (57023) total 3,642 matches |
| Real-time A2 ROC 115 Jan (13139) | ZIP 3.6 MB (51 MB CSV inside) | 80,618 party rows | 51 | 35,739 | 47,736 injured, 0 deaths (by A2 definition) |
| Historical ROC 110 A1 (12197) | CSV 0.3 MB | 1,806 accident rows | 6 | 1,806 | 1,860 deaths; no cause/weather/age fields |

Party rows are grouped into crashes by date+time+location. A1 topics measured: motorcycle 984 (70.3%), pedestrian 383 (27.4%), drunk-driving cause 57 (4.1%), school keywords 7 (0.5%). A2 January: motorcycle 31,715 (88.7%), drunk 304, pedestrian 5,704, school keywords 120.

## Limits (nothing fabricated)

- **Near schools**: the data has no school coordinates or distance field; this is only a location-text keyword match (school / elementary / junior high / senior high / university / school zone), not a true campus radius, and necessarily undercounts.
- **Drunk driving**: judged by primary cause containing drunk driving; historical data (6-field format) has no cause field, so drunk/cause/weather/light/age statistics are empty there and the UI says so.
- **Hotspot score**: a relative ranking tool without traffic-volume (exposure) adjustment; coordinates are as geocoded by the source. A2 contains a few invalid coordinates (e.g. latitude 9), excluded from map/hotspots, kept in tables. One 500 m Banqiao grid cell holds 758 A2 crashes in a month across distinct locations as published, possibly including source geocoding clustering; interpret with care.
- **Real-time data**: updated periodically by the NPA (see the provision date in the source file); this platform caches in memory, use "Refetch source" to update. Not second-level real time.
- **TDX**: apply for your own key; the example query is Highway Live Traffic events, actual APIs and quotas depend on your TDX membership.

## API

- `GET /api/health`, `GET /api/sources` (dataset catalog, license, privacy notes)
- `GET /api/view?key=a1|a2-01..a2-12|hist-110-a1[&county=&vehicle=&topic=all|moto|drunk|pedestrian|school&month=&grid=0.005|0.01&refresh=1]`
- `GET /api/export.csv?key=...` (same filters, de-identified)

## Deployment (systemd socket activation)

`systemd/` contains a user socket (127.0.0.1:8914) plus service (600 s idle auto-stop, mimalloc env `MIMALLOC_ARENA_EAGER_COMMIT=0`, `MIMALLOC_PURGE_DELAY=0`). mimalloc is a default Cargo feature; disable with `cargo build --release --no-default-features`. Running the binary directly also works (`PORT` to change port, `IDLE_TIMEOUT_SECS=0` to disable idle stop).

## Sources and license

Source: National Police Agency, Ministry of the Interior, via data.gov.tw: [12818](https://data.gov.tw/dataset/12818), [57023](https://data.gov.tw/dataset/57023), [13139](https://data.gov.tw/dataset/13139), [12197](https://data.gov.tw/dataset/12197); used under the Open Government Data License v1 (OGDL v1) with attribution. Basemaps: (c) OpenStreetMap contributors; NLSC EMAP. TDX: MOTC Transport Data eXchange, bring your own key.

## Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/summary`, `/hotspots`, `/topics`, `/sources` queries plus new A1 crash subscription pushes. Token via environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

## AI Agent / Skill / MCP

AI Agent 使用說明見 [SKILL.md](SKILL.md)（用途、觸發時機、端點表、curl 範例、限制與安全）；完整 API 說明見 [docs/API.md](docs/API.md)；MCP 調用方式（本 repo 未內建 MCP server，以 HTTP 呼叫或通用 wrapper 映射）見 [mcp/README.md](mcp/README.md)。服務本機位址 `http://127.0.0.1:8914`，呼叫前先 `curl http://127.0.0.1:8914/api/health`。

For AI agents: see [SKILL.md](SKILL.md), [docs/API.md](docs/API.md), and [mcp/README.md](mcp/README.md) (no built-in MCP server; call the local HTTP API at `http://127.0.0.1:8914` or map it with a generic wrapper).

## 地圖引擎 / Map engine

- 繁體中文：互動地圖使用 MapLibre GL JS 4.7.1 與 OpenFreeMap 向量圖磚（OpenStreetMap 資料）；NLSC 臺灣通用電子地圖與 WMS 疊圖仍可切換。縮放、拖曳、popup 與搜尋行為維持不變；無資料或無法判讀時不標示安全。
- English: Interactive maps use MapLibre GL JS 4.7.1 with OpenFreeMap vector tiles (OpenStreetMap data); NLSC e-Map raster and WMS overlays remain switchable. Zoom, pan, popups and search are preserved; missing or cannot-judge data is never shown as safe.

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：本機服務可離線啟動，但前端 CDN 資源與地圖圖磚需連網，離線時地圖可能空白、部分前端功能不可用；上游即時資料亦需連線至官方來源，斷網或來源失敗時資料無法更新、可能缺漏或過期，不得視為即時狀態或安全結論（無法判讀不等於安全）。本套未提供 service worker 離線快取。
- English: The local service starts offline, but CDN assets and map tiles need connectivity, so offline the map may be blank and some front-end features unavailable; upstream realtime data also requires reaching the official sources, and when the network or a source fails the data cannot update and may be missing or stale — never treat it as live state or a safety conclusion (cannot-judge is not safe). No service-worker offline cache is provided.

## 日夜主題／六語／本機 AI（批次 B）/ Theme, six languages, local AI

- Primer+Linear 日間／夜間切換（hh-theme-v1，附加 CSS/JS，不改原操作；地圖圖磚/canvas/狀態色維持原色，深色非全頁）。
- 六語 UI（繁中/English/日本語/한국어/Français/Deutsch，`?lang=ja|ko|fr|de`）：部分翻譯，僅主要文案，未譯處維持繁中/英文並於 UI 標示。
- 本機 AI：摘要/分類/問答/異常偵測/報告草稿，Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載與 90°C 溫度降載/延後、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。
- 證據：`GET /api/evidence`，未記錄逐筆來源為 cannot_judge，不代表安全。PMTiles：`GET /api/pmtiles` 目前 cannot_judge（writer 已納入、collection 未接線，絕不回空檔）。
- 離線行為見上方離線小節；主題/六語/AI 卡為本機附加資源，AI 推論需本機 Ollama，雲端升級需操作者自備金鑰（mode 600，勿入 repo）。
- 截圖缺口：`docs/screenshot.png` 為改版前畫面（未含日夜切換與 AI 卡），待實機重拍，未偽造新圖。


Dual-licensed under MIT OR Apache-2.0; see `LICENSE` and `LICENSE-APACHE`. 本專案採 MIT OR Apache-2.0 雙授權。
