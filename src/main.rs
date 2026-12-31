// Taiwan road safety open platform (taiwan-road-safety).
//
// Data: National Police Agency (NPA) open data via data.gov.tw, no API key:
//   - Real-time A1 crashes (fatal within 24h): dataset 12818 (CSV) / 57023 (JSON)
//   - Real-time A2 crashes (injury): dataset 13139, monthly ZIP (ROC 115)
//   - Historical crashes ROC 102-110: dataset 12197 (6-field accident-level CSV)
// TDX (Transport Data eXchange) requires a personal key: the front end lets the
// user paste their own Client Id/Secret and calls TDX directly from the browser;
// keys are never sent to or stored by this server.
//
// Privacy: party-level personal fields in the source (sex, exact age) are
// discarded at parse time and never stored or returned. Exact age is converted
// to a coarse age band for aggregate statistics only. Location text and
// coordinates are as published in the official open data.
//
// This is an unofficial platform, not affiliated with any agency. Statistics are
// for reference and must not be the sole basis for administrative decisions.

#[cfg(feature = "mimalloc")]
service_core::define_global_allocator!();

use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json},
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::net::SocketAddr;
use std::sync::{Arc, RwLock};

mod ai_feature;
mod ai_status;
#[allow(dead_code)]
mod pmtiles;
const INDEX: &str = include_str!("index.html");
const MAX_DOWNLOAD: u64 = 220 * 1024 * 1024;
const MAP_LIMIT: usize = 3000;
const TABLE_LIMIT: usize = 200;

const A1_CSV_URL: &str = "https://opdadm.moi.gov.tw/api/v1/no-auth/resource/api/dataset/02D40248-7CAA-4354-82EA-E27AB8DCAB39/resource/36278BEE-3966-4FB7-88FA-657B8EA4C7F0/download";
const A1_JSON_URL: &str = "https://opdadm.moi.gov.tw/api/v1/no-auth/resource/api/dataset/F4077949-50CC-4640-8114-79958CC8BBEA/resource/B416159A-CEDA-48CF-8A98-7A2D95FDEE94/download";

/// A2 monthly ZIP resource ids (ROC 115, months 01-12), dataset 13139.
const A2_MONTHS: [&str; 12] = [
    "42949676-C88A-412A-B082-1805EF221603", "E0DC330A-CF5E-4BE1-A7F8-1EA6D412961D",
    "B245141E-02A7-4DF4-A044-A08DA3703FCB", "D96DE7E1-7579-4E9D-90AA-E357FACD6514",
    "780EDC40-4F2D-4F56-A236-8560AF4C4D6D", "01B1D0E1-5B4A-4F37-9307-257EB786D490",
    "CED6A65C-CA6D-4CB2-A500-A201560D8306", "CEA70F74-7665-4234-9CF5-830945DAA513",
    "260E0ADF-2617-460C-8E6E-87B58DFA649A", "51F0B427-6E94-414A-9FC8-9BEC1168A374",
    "DE5D92B9-72C3-4DF8-A3C5-70A77186CF2A", "49D4D8B5-15EE-40DE-AACF-21F642509E8B",
];
const A2_DATASET: &str = "986931B3-0E46-4F94-BF52-A2911499301F";
const HIST_DATASET: &str = "67781E29-8AAD-46A9-A2C8-C3F339592C27";

/// Historical catalog (dataset 12197): (key, label_zh, label_en, resource id).
const HIST: &[(&str, &str, &str, &str)] = &[
    ("hist-102-a1", "102年度A1類", "ROC 102 A1", "D19DB0CE-80FE-47A2-BDAE-22369414928B"),
    ("hist-102-a2", "102年度A2類", "ROC 102 A2", "7A71AEC5-6E65-4D07-9CE5-BB218A95769E"),
    ("hist-103-a1", "103年度A1類", "ROC 103 A1", "F27B8D3A-4506-4C07-99B4-22FCF3FC175C"),
    ("hist-103-a2", "103年度A2類", "ROC 103 A2", "2E87C2D1-7A0F-4DDC-B7F1-71A12D7A7004"),
    ("hist-104-a1", "104年度A1類", "ROC 104 A1", "490930C2-D2DC-4CAC-B25C-676DB189F71B"),
    ("hist-104-a2", "104年度A2類", "ROC 104 A2", "DA6214C7-D0E6-4A96-9BF1-04ED3D0964DD"),
    ("hist-105-a1", "105年度A1類", "ROC 105 A1", "1DC6F66F-0AED-446C-AA1E-7A3C84C808C8"),
    ("hist-105-a2", "105年度A2類", "ROC 105 A2", "63EAAE9B-8D1B-4272-BCD7-27A2E887B87E"),
    ("hist-106-a1", "106年度A1類", "ROC 106 A1", "A1EB8BBB-CB45-45F4-95BA-686D00D0FE25"),
    ("hist-106-a2", "106年度A2類", "ROC 106 A2", "EBDEDDC7-4B42-41F5-B437-1C641E9A13E3"),
    ("hist-107-a1", "107年度A1類", "ROC 107 A1", "B63FA948-6474-42DB-B191-D84977B0C9CC"),
    ("hist-107-a2", "107年度A2類", "ROC 107 A2", "FCD897F6-4CD1-4D31-8CE7-92639D1112C8"),
    ("hist-108-a1", "108年度A1類", "ROC 108 A1", "6CF6661A-FA44-41DC-AF25-7BA9FF0F9652"),
    ("hist-108-a2a", "108年度A2類(1-6月)", "ROC 108 A2 (Jan-Jun)", "0F6EEADB-DF91-4B8B-A3EF-54173C6533C0"),
    ("hist-108-a2b", "108年度A2類(7-12月)", "ROC 108 A2 (Jul-Dec)", "701C543A-6D89-496D-9AB3-CAE2881788C5"),
    ("hist-109-a1", "109年度A1類", "ROC 109 A1", "179FF667-2832-43D2-A4E4-26D5B031A186"),
    ("hist-109-a2a", "109年度A2類(1-6月)", "ROC 109 A2 (Jan-Jun)", "7CE87B70-68D5-4EAA-9F99-E3FF6E99CEA1"),
    ("hist-109-a2b", "109年度A2類(7-12月)", "ROC 109 A2 (Jul-Dec)", "649FB516-F037-4D9C-9FF7-9181D9AB22F5"),
    ("hist-110-a1", "110年度A1類", "ROC 110 A1", "A9F35ABD-0826-4403-800D-D4ACDC1A151A"),
    ("hist-110-a2a", "110年度A2類(1-6月)", "ROC 110 A2 (Jan-Jun)", "58CC4AD0-A2A5-4F8E-A035-C32CAEF377E7"),
    ("hist-110-a2b", "110年度A2類(7-12月)", "ROC 110 A2 (Jul-Dec)", "AC183E22-B5A1-489E-AAD7-6A4B7795E61A"),
];

const COUNTIES: [&str; 22] = [
    "臺北市", "新北市", "桃園市", "臺中市", "臺南市", "高雄市", "基隆市", "新竹市",
    "嘉義市", "新竹縣", "苗栗縣", "彰化縣", "南投縣", "雲林縣", "嘉義縣", "屏東縣",
    "宜蘭縣", "花蓮縣", "臺東縣", "澎湖縣", "金門縣", "連江縣",
];

fn county_of(location: &str) -> String {
    for c in COUNTIES {
        if location.starts_with(c) {
            return c.to_string();
        }
    }
    // Some locations start with a district or road name; search anywhere.
    for c in COUNTIES {
        if location.contains(c) {
            return c.to_string();
        }
    }
    "其他/不明".to_string()
}

/// Age band codes: 0 unknown, 1 <18, 2 18-24, 3 25-44, 4 45-64, 5 65+.
fn age_band(age: i64) -> u8 {
    match age {
        0..=17 => 1,
        18..=24 => 2,
        25..=44 => 3,
        45..=64 => 4,
        65..=130 => 5,
        _ => 0,
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Accident {
    pub date: String, // YYYY-MM-DD
    pub time: String, // HH:MM
    pub hour: u8,
    pub month: u8,
    pub weekday: u8, // 0=Sun
    pub county: String,
    pub location: String,
    pub lat: f64,
    pub lon: f64,
    pub deaths: u32,
    pub injured: u32,
    pub cause: String,
    pub weather: String,
    pub light: String,
    pub road_class: String,
    pub speed_limit: String,
    pub crash_type: String,
    pub vehicles: Vec<String>, // party vehicle major categories
    pub parties: u32,
    pub moto: bool,
    pub drunk: bool,
    pub pedestrian: bool,
    pub school_kw: bool,
    #[serde(skip)]
    pub age_bands: Vec<u8>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Dataset {
    pub key: String,
    pub label_zh: String,
    pub label_en: String,
    pub source_url: String,
    pub fetched_at: String,
    pub party_rows: usize,
    pub fields: usize,
    pub has_cause: bool,
    pub accidents: Vec<Accident>,
}

#[derive(Clone, Default)]
struct AppState {
    cache: Arc<RwLock<HashMap<String, Arc<Dataset>>>>,
}

// ---------------- CSV / ZIP parsing (no extra deps beyond flate2) ----------------

pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut chars = text.chars().peekable();
    let mut in_quotes = false;
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else {
            match c {
                '"' if field.is_empty() => in_quotes = true,
                ',' => row.push(std::mem::take(&mut field)),
                '\r' => {}
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                _ => field.push(c),
            }
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// Extract the largest .csv entry from a ZIP archive (stored or deflate).
pub fn unzip_largest_csv(data: &[u8]) -> Result<String, String> {
    // Find End Of Central Directory record.
    let mut eocd = None;
    if data.len() >= 22 {
        for i in (0..=data.len() - 22).rev() {
            if &data[i..i + 4] == b"PK\x05\x06" {
                eocd = Some(i);
                break;
            }
        }
    }
    let eocd = eocd.ok_or("zip: EOCD not found")?;
    let cd_offset = u32::from_le_bytes(data[eocd + 16..eocd + 20].try_into().unwrap()) as usize;
    let count = u16::from_le_bytes(data[eocd + 10..eocd + 12].try_into().unwrap()) as usize;
    let mut best: Option<(usize, u32, u32, u16)> = None; // (local offset, comp size, uncomp size, method)
    let mut p = cd_offset;
    for _ in 0..count {
        if p + 46 > data.len() || &data[p..p + 4] != b"PK\x01\x02" {
            break;
        }
        let method = u16::from_le_bytes(data[p + 10..p + 12].try_into().unwrap());
        let comp = u32::from_le_bytes(data[p + 20..p + 24].try_into().unwrap());
        let uncomp = u32::from_le_bytes(data[p + 24..p + 28].try_into().unwrap());
        let name_len = u16::from_le_bytes(data[p + 28..p + 30].try_into().unwrap()) as usize;
        let extra_len = u16::from_le_bytes(data[p + 30..p + 32].try_into().unwrap()) as usize;
        let comment_len = u16::from_le_bytes(data[p + 32..p + 34].try_into().unwrap()) as usize;
        let local = u32::from_le_bytes(data[p + 42..p + 46].try_into().unwrap()) as usize;
        let name = String::from_utf8_lossy(&data[p + 46..p + 46 + name_len]).to_string();
        if name.to_lowercase().ends_with(".csv")
            && best.map(|b| uncomp > b.2).unwrap_or(true)
        {
            best = Some((local, comp, uncomp, method));
        }
        p += 46 + name_len + extra_len + comment_len;
    }
    let (local, comp, _uncomp, method) = best.ok_or("zip: no csv entry")?;
    if local + 30 > data.len() || &data[local..local + 4] != b"PK\x03\x04" {
        return Err("zip: bad local header".into());
    }
    let name_len = u16::from_le_bytes(data[local + 26..local + 28].try_into().unwrap()) as usize;
    let extra_len = u16::from_le_bytes(data[local + 28..local + 30].try_into().unwrap()) as usize;
    let start = local + 30 + name_len + extra_len;
    let end = start + comp as usize;
    if end > data.len() {
        return Err("zip: truncated".into());
    }
    let raw = &data[start..end];
    let bytes = match method {
        0 => raw.to_vec(),
        8 => {
            let mut out = Vec::new();
            flate2::read::DeflateDecoder::new(raw)
                .read_to_end(&mut out)
                .map_err(|e| format!("zip inflate: {e}"))?;
            out
        }
        m => return Err(format!("zip: unsupported method {m}")),
    };
    Ok(String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_string())
}

// ---------------- date helpers ----------------

/// Days since civil epoch (Howard Hinnant algorithm).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    tw_data_utils::days_from_civil(y, m, d)
}

fn weekday_of(y: i64, m: u32, d: u32) -> u8 {
    // 1970-01-01 was Thursday (4).
    ((days_from_civil(y, m, d) + 4).rem_euclid(7)) as u8
}

fn parse_deaths_injured(s: &str) -> (u32, u32) {
    // Format: 死亡1;受傷0
    let mut deaths = 0;
    let mut injured = 0;
    for part in s.split(';') {
        let num: String = part.chars().filter(|c| c.is_ascii_digit()).collect();
        let n: u32 = num.parse().unwrap_or(0);
        if part.contains('死') {
            deaths = n;
        } else if part.contains('傷') {
            injured = n;
        }
    }
    (deaths, injured)
}

/// Taiwan bounding box; source data contains a few invalid coordinates
/// (e.g. lat=9, lon=120) which are excluded from map/hotspots but kept in tables.
pub fn valid_coord(lat: f64, lon: f64) -> bool {
    (21.0..=26.5).contains(&lat) && (118.0..=122.5).contains(&lon)
}

fn school_keyword(location: &str) -> bool {
    ["學校", "國小", "國中", "高中", "高職", "大學", "學區", "幼兒園"]
        .iter()
        .any(|k| location.contains(k))
}

// ---------------- dataset parsing ----------------

/// Parse the 51-field party-level schema (real-time A1/A2).
/// Personal fields (sex, exact age) are discarded here; age -> band only.
pub fn parse_party_csv(text: &str) -> (Vec<Accident>, usize, usize) {
    let rows = parse_csv(text.trim_start_matches('\u{feff}'));
    if rows.is_empty() {
        return (vec![], 0, 0);
    }
    let header = &rows[0];
    let fields = header.len();
    let idx = |name: &str| header.iter().position(|h| h.trim() == name);
    let (i_date, i_time, i_loc, i_di, i_veh, i_age, i_lon, i_lat) = (
        idx("發生日期"), idx("發生時間"), idx("發生地點"), idx("死亡受傷人數"),
        idx("當事者區分-類別-大類別名稱-車種"), idx("當事者事故發生時年齡"),
        idx("經度"), idx("緯度"),
    );
    let (i_cause, i_weather, i_light, i_road, i_speed, i_type, i_month) = (
        idx("肇因研判子類別名稱-主要"), idx("天候名稱"), idx("光線名稱"),
        idx("道路類別-第1當事者-名稱"), idx("速限-第1當事者"),
        idx("事故類型及型態子類別名稱"), idx("發生月份"),
    );
    let get = |r: &[String], i: Option<usize>| -> String {
        i.and_then(|i| r.get(i)).map(|s| s.trim().to_string()).unwrap_or_default()
    };
    let mut map: BTreeMap<String, Accident> = BTreeMap::new();
    let mut party_rows = 0usize;
    for r in rows.iter().skip(1) {
        let date_raw = get(r, i_date);
        if date_raw.len() != 8 || !date_raw.chars().all(|c| c.is_ascii_digit()) {
            continue; // footer lines (資料提供日期 etc.)
        }
        party_rows += 1;
        let time_raw = get(r, i_time);
        let loc = get(r, i_loc);
        let key = format!("{date_raw}|{time_raw}|{loc}");
        let veh = get(r, i_veh);
        let age: i64 = get(r, i_age).parse().unwrap_or(-1);
        let entry = map.entry(key).or_insert_with(|| {
            let (y, m, d) = (
                date_raw[0..4].parse::<i64>().unwrap_or(0),
                date_raw[4..6].parse::<u32>().unwrap_or(1),
                date_raw[6..8].parse::<u32>().unwrap_or(1),
            );
            let hh = time_raw.get(0..2).unwrap_or("00").to_string();
            let mm = time_raw.get(2..4).unwrap_or("00").to_string();
            let (deaths, injured) = parse_deaths_injured(&get(r, i_di));
            Accident {
                date: format!("{}-{}-{}", &date_raw[0..4], &date_raw[4..6], &date_raw[6..8]),
                time: format!("{hh}:{mm}"),
                hour: hh.parse().unwrap_or(0),
                month: get(r, i_month).parse().unwrap_or(m as u8),
                weekday: weekday_of(y, m, d),
                county: county_of(&loc),
                location: loc.clone(),
                lat: get(r, i_lat).parse().unwrap_or(0.0),
                lon: get(r, i_lon).parse().unwrap_or(0.0),
                deaths,
                injured,
                cause: get(r, i_cause),
                weather: get(r, i_weather),
                light: get(r, i_light),
                road_class: get(r, i_road),
                speed_limit: get(r, i_speed),
                crash_type: get(r, i_type),
                vehicles: vec![],
                parties: 0,
                moto: false,
                drunk: false,
                pedestrian: false,
                school_kw: school_keyword(&loc),
                age_bands: vec![],
            }
        });
        entry.parties += 1;
        if !veh.is_empty() {
            entry.vehicles.push(veh.clone());
        }
        if veh == "機車" {
            entry.moto = true;
        }
        if veh == "人" {
            entry.pedestrian = true;
        }
        if entry.cause.contains("酒醉") || entry.cause.contains("酒駕") {
            entry.drunk = true;
        }
        entry.age_bands.push(age_band(age));
    }
    (map.into_values().collect(), party_rows, fields)
}

/// Parse the 6-field historical schema (accident-level, ROC dates).
/// Fields: 發生時間,發生地點,死亡受傷人數,車種,經度,緯度
pub fn parse_hist_csv(text: &str) -> (Vec<Accident>, usize, usize) {
    let rows = parse_csv(text.trim_start_matches('\u{feff}'));
    if rows.is_empty() {
        return (vec![], 0, 0);
    }
    let fields = rows[0].len();
    let mut out = Vec::new();
    for r in rows.iter().skip(1) {
        if r.len() < 6 {
            continue;
        }
        // e.g. 110年01月01日 04時49分00秒
        let t = r[0].trim();
        let nums: Vec<i64> = t
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse().ok())
            .collect();
        if nums.len() < 5 {
            continue;
        }
        let (roc, m, d, hh, mm) = (nums[0], nums[1] as u32, nums[2] as u32, nums[3], nums[4]);
        let y = roc + 1911;
        let loc = r[1].trim().to_string();
        let (deaths, injured) = parse_deaths_injured(&r[2]);
        // 車種: 普通重型-機車;自用-小貨車(含客、貨兩用) -> major after last '-'
        let vehicles: Vec<String> = r[3]
            .split(';')
            .filter_map(|v| v.rsplit('-').next().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .collect();
        out.push(Accident {
            date: format!("{y:04}-{m:02}-{d:02}"),
            time: format!("{hh:02}:{mm:02}"),
            hour: hh as u8,
            month: m as u8,
            weekday: weekday_of(y, m, d),
            county: county_of(&loc),
            school_kw: school_keyword(&loc),
            location: loc,
            lat: r[5].trim().parse().unwrap_or(0.0),
            lon: r[4].trim().parse().unwrap_or(0.0),
            deaths,
            injured,
            cause: String::new(),
            weather: String::new(),
            light: String::new(),
            road_class: String::new(),
            speed_limit: String::new(),
            crash_type: String::new(),
            moto: vehicles.iter().any(|v| v == "機車"),
            drunk: false,
            pedestrian: vehicles.iter().any(|v| v == "人"),
            parties: vehicles.len() as u32,
            vehicles,
            age_bands: vec![],
        });
    }
    let n = out.len();
    (out, n, fields)
}

// ---------------- fetching ----------------

fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(180)))
        .build()
        .into();
    let mut resp = agent
        .get(url)
        .header("User-Agent", "taiwan-road-safety/1.0 (open data client)")
        .call()
        .map_err(|e| format!("fetch failed: {e}"))?;
    let mut buf = Vec::new();
    resp.body_mut()
        .as_reader()
        .take(MAX_DOWNLOAD)
        .read_to_end(&mut buf)
        .map_err(|e| format!("read failed: {e}"))?;
    Ok(buf)
}

fn now_iso() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    // Asia/Taipei = UTC+8
    let t = secs + 8 * 3600;
    let (days, rem) = (t.div_euclid(86400), t.rem_euclid(86400));
    // civil from days (Hinnant)
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} (Asia/Taipei)",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn dataset_url(key: &str) -> Option<(String, String, String, bool)> {
    // (url, label_zh, label_en, is_zip)
    if key == "a1" {
        return Some((A1_CSV_URL.into(), "即時A1類（115年，24小時內死亡）".into(),
                     "Real-time A1 (ROC 115, fatal within 24h)".into(), false));
    }
    if let Some(m) = key.strip_prefix("a2-") {
        let month: usize = m.parse().ok()?;
        if (1..=12).contains(&month) {
            return Some((
                format!("https://opdadm.moi.gov.tw/api/v1/no-auth/resource/api/dataset/{A2_DATASET}/resource/{}/download", A2_MONTHS[month - 1]),
                format!("即時A2類（115年{month}月，受傷）"),
                format!("Real-time A2 (ROC 115 month {month}, injury)"),
                true,
            ));
        }
        return None;
    }
    for (k, zh, en, rid) in HIST {
        if *k == key {
            return Some((
                format!("https://opdadm.moi.gov.tw/api/v1/no-auth/resource/api/dataset/{HIST_DATASET}/resource/{rid}/download"),
                format!("歷史{zh}"),
                format!("Historical {en}"),
                false,
            ));
        }
    }
    None
}

fn load_dataset(key: &str) -> Result<Dataset, String> {
    let (url, label_zh, label_en, is_zip) =
        dataset_url(key).ok_or_else(|| format!("unknown dataset key: {key}"))?;
    let bytes = fetch_bytes(&url)?;
    let text = if is_zip {
        unzip_largest_csv(&bytes)?
    } else {
        String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_string()
    };
    let is_hist = key.starts_with("hist-");
    let (accidents, party_rows, fields) = if is_hist {
        parse_hist_csv(&text)
    } else {
        parse_party_csv(&text)
    };
    if accidents.is_empty() {
        return Err("parsed 0 accidents (source format may have changed)".into());
    }
    Ok(Dataset {
        key: key.to_string(),
        label_zh,
        label_en,
        source_url: url,
        fetched_at: now_iso(),
        party_rows,
        fields,
        has_cause: !is_hist,
        accidents,
    })
}

async fn get_dataset(state: &AppState, key: &str) -> Result<Arc<Dataset>, String> {
    if let Some(d) = state.cache.read().unwrap().get(key) {
        return Ok(d.clone());
    }
    let key_owned = key.to_string();
    let ds = tokio::task::spawn_blocking(move || load_dataset(&key_owned))
        .await
        .map_err(|e| format!("join error: {e}"))??;
    let arc = Arc::new(ds);
    state.cache.write().unwrap().insert(key.to_string(), arc.clone());
    Ok(arc)
}

// ---------------- filtering / statistics / hotspots ----------------

#[derive(Deserialize, Default)]
pub struct ViewParams {
    pub key: Option<String>,
    pub county: Option<String>,
    pub vehicle: Option<String>,
    pub topic: Option<String>, // all|moto|drunk|pedestrian|school
    pub month: Option<u8>,
    pub grid: Option<f64>, // degrees: 0.005 (~500m) or 0.01 (~1km)
    pub refresh: Option<u8>,
}

fn filtered<'a>(ds: &'a Dataset, p: &ViewParams) -> Vec<&'a Accident> {
    ds.accidents
        .iter()
        .filter(|a| {
            if let Some(c) = &p.county {
                if !c.is_empty() && &a.county != c {
                    return false;
                }
            }
            if let Some(v) = &p.vehicle {
                if !v.is_empty() && !a.vehicles.iter().any(|x| x == v) {
                    return false;
                }
            }
            if let Some(m) = p.month {
                if m >= 1 && a.month != m {
                    return false;
                }
            }
            match p.topic.as_deref() {
                Some("moto") => a.moto,
                Some("drunk") => a.drunk,
                Some("pedestrian") => a.pedestrian,
                Some("school") => a.school_kw,
                _ => true,
            }
        })
        .collect()
}

fn top_counts<'a, I: Iterator<Item = &'a str>>(iter: I, limit: usize) -> Vec<serde_json::Value> {
    let mut map: HashMap<&str, u64> = HashMap::new();
    for k in iter {
        if !k.is_empty() {
            *map.entry(k).or_default() += 1;
        }
    }
    let mut v: Vec<(&str, u64)> = map.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v.truncate(limit);
    v.into_iter().map(|(k, n)| json!({"name": k, "count": n})).collect()
}

/// Grid clustering hotspot ranking. Risk score = deaths*10 + injured*2 + accidents.
pub fn hotspots(accidents: &[&Accident], grid: f64, limit: usize) -> Vec<serde_json::Value> {
    #[derive(Default)]
    struct Cell {
        accidents: u64,
        deaths: u64,
        injured: u64,
        lat_sum: f64,
        lon_sum: f64,
        locations: HashMap<String, u64>,
        counties: HashMap<String, u64>,
    }
    let mut cells: HashMap<(i64, i64), Cell> = HashMap::new();
    for a in accidents {
        if !valid_coord(a.lat, a.lon) {
            continue;
        }
        let key = ((a.lat / grid).floor() as i64, (a.lon / grid).floor() as i64);
        let c = cells.entry(key).or_default();
        c.accidents += 1;
        c.deaths += a.deaths as u64;
        c.injured += a.injured as u64;
        c.lat_sum += a.lat;
        c.lon_sum += a.lon;
        *c.locations.entry(a.location.clone()).or_default() += 1;
        *c.counties.entry(a.county.clone()).or_default() += 1;
    }
    let mut ranked: Vec<serde_json::Value> = cells
        .into_values()
        .map(|c| {
            let risk = c.deaths * 10 + c.injured * 2 + c.accidents;
            let top_loc = c.locations.iter().max_by_key(|(_, n)| *n).map(|(k, _)| k.clone()).unwrap_or_default();
            let top_county = c.counties.iter().max_by_key(|(_, n)| *n).map(|(k, _)| k.clone()).unwrap_or_default();
            json!({
                "lat": c.lat_sum / c.accidents as f64,
                "lon": c.lon_sum / c.accidents as f64,
                "accidents": c.accidents, "deaths": c.deaths, "injured": c.injured,
                "risk": risk, "county": top_county, "location": top_loc,
            })
        })
        .collect();
    ranked.sort_by(|a, b| {
        b["risk"].as_u64().cmp(&a["risk"].as_u64())
            .then(b["accidents"].as_u64().cmp(&a["accidents"].as_u64()))
    });
    ranked.truncate(limit);
    ranked
}

fn topic_summary(accidents: &[&Accident], all: usize) -> serde_json::Value {
    let summarize = |sel: &[&Accident]| {
        let deaths: u64 = sel.iter().map(|a| a.deaths as u64).sum();
        let injured: u64 = sel.iter().map(|a| a.injured as u64).sum();
        let mut hours = [0u64; 24];
        for a in sel {
            if (a.hour as usize) < 24 {
                hours[a.hour as usize] += 1;
            }
        }
        json!({
            "accidents": sel.len(), "deaths": deaths, "injured": injured,
            "share_pct": if all > 0 { (sel.len() as f64 * 1000.0 / all as f64).round() / 10.0 } else { 0.0 },
            "by_hour": hours,
            "by_county": top_counts(sel.iter().map(|a| a.county.as_str()), 5),
            "by_cause": top_counts(sel.iter().map(|a| a.cause.as_str()), 5),
        })
    };
    let pick = |f: &dyn Fn(&Accident) -> bool| -> Vec<&Accident> {
        accidents.iter().copied().filter(|a| f(a)).collect()
    };
    json!({
        "moto": summarize(&pick(&|a| a.moto)),
        "drunk": summarize(&pick(&|a| a.drunk)),
        "pedestrian": summarize(&pick(&|a| a.pedestrian)),
        "school": summarize(&pick(&|a| a.school_kw)),
    })
}

fn build_view(ds: &Dataset, p: &ViewParams) -> serde_json::Value {
    let all_filtered = filtered(ds, p);
    let deaths: u64 = all_filtered.iter().map(|a| a.deaths as u64).sum();
    let injured: u64 = all_filtered.iter().map(|a| a.injured as u64).sum();
    let mut hours = [0u64; 24];
    let mut months = [0u64; 12];
    let mut weekdays = [0u64; 7];
    let mut age_bands = [0u64; 6];
    for a in &all_filtered {
        if (a.hour as usize) < 24 { hours[a.hour as usize] += 1; }
        if (1..=12).contains(&a.month) { months[(a.month - 1) as usize] += 1; }
        if (a.weekday as usize) < 7 { weekdays[a.weekday as usize] += 1; }
        for b in &a.age_bands {
            if (*b as usize) < 6 { age_bands[*b as usize] += 1; }
        }
    }
    let grid = p.grid.filter(|g| *g > 0.0 && *g <= 0.05).unwrap_or(0.005);
    // Map points: cap and note truncation; prefer higher severity first.
    let mut sorted: Vec<&Accident> = all_filtered.clone();
    sorted.sort_by(|a, b| {
        (b.deaths * 10 + b.injured).cmp(&(a.deaths * 10 + a.injured)).then(b.date.cmp(&a.date))
    });
    let map_points: Vec<serde_json::Value> = sorted
        .iter()
        .filter(|a| valid_coord(a.lat, a.lon))
        .take(MAP_LIMIT)
        .map(|a| json!({
            "lat": a.lat, "lon": a.lon, "date": a.date, "time": a.time,
            "county": a.county, "location": a.location,
            "deaths": a.deaths, "injured": a.injured, "cause": a.cause,
            "vehicles": a.vehicles,
        }))
        .collect();
    let mut recent: Vec<&Accident> = all_filtered.clone();
    recent.sort_by(|a, b| b.date.cmp(&a.date).then(b.time.cmp(&a.time)));
    let table: Vec<serde_json::Value> = recent
        .iter()
        .take(TABLE_LIMIT)
        .map(|a| json!({
            "date": a.date, "time": a.time, "county": a.county, "location": a.location,
            "deaths": a.deaths, "injured": a.injured, "cause": a.cause,
            "vehicles": a.vehicles, "weather": a.weather, "light": a.light,
            "road_class": a.road_class, "speed_limit": a.speed_limit,
            "crash_type": a.crash_type, "lat": a.lat, "lon": a.lon,
        }))
        .collect();
    json!({
        "dataset": {
            "key": ds.key, "label_zh": ds.label_zh, "label_en": ds.label_en,
            "source_url": ds.source_url, "fetched_at": ds.fetched_at,
            "party_rows": ds.party_rows, "fields": ds.fields,
            "total_accidents": ds.accidents.len(), "has_cause": ds.has_cause,
        },
        "summary": {
            "accidents": all_filtered.len(), "deaths": deaths, "injured": injured,
            "map_shown": map_points.len(),
            "map_truncated": all_filtered.len() > map_points.len(),
        },
        "stats": {
            "by_county": top_counts(all_filtered.iter().map(|a| a.county.as_str()), 22),
            "by_hour": hours, "by_month": months, "by_weekday": weekdays,
            "by_vehicle": top_counts(all_filtered.iter().flat_map(|a| a.vehicles.iter().map(|v| v.as_str())), 15),
            "by_cause": top_counts(all_filtered.iter().map(|a| a.cause.as_str()), 15),
            "by_weather": top_counts(all_filtered.iter().map(|a| a.weather.as_str()), 10),
            "by_light": top_counts(all_filtered.iter().map(|a| a.light.as_str()), 10),
            "by_road_class": top_counts(all_filtered.iter().map(|a| a.road_class.as_str()), 10),
            "by_crash_type": top_counts(all_filtered.iter().map(|a| a.crash_type.as_str()), 15),
            "age_bands": age_bands,
        },
        "hotspots": hotspots(&all_filtered, grid, 50),
        "grid_deg": grid,
        "topics": topic_summary(&all_filtered, all_filtered.len()),
        "map_points": map_points,
        "table": table,
    })
}

fn export_csv(ds: &Dataset, p: &ViewParams) -> String {
    let mut out = String::from(
        "date,time,county,location,latitude,longitude,deaths,injured,cause,vehicles,weather,light,road_class,speed_limit,crash_type\n",
    );
    let esc = |s: &str| -> String {
        if s.contains(',') || s.contains('"') || s.contains('\n') {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    };
    for a in filtered(ds, p) {
        out.push_str(&format!(
            "{},{},{},{},{:.6},{:.6},{},{},{},{},{},{},{},{},{}\n",
            a.date, a.time, esc(&a.county), esc(&a.location), a.lat, a.lon,
            a.deaths, a.injured, esc(&a.cause), esc(&a.vehicles.join(";")),
            esc(&a.weather), esc(&a.light), esc(&a.road_class),
            esc(&a.speed_limit), esc(&a.crash_type),
        ));
    }
    out
}

// ---------------- HTTP handlers ----------------

async fn health() -> impl IntoResponse {
    Json(json!({"status": "ok", "service": "taiwan-road-safety", "version": env!("CARGO_PKG_VERSION")}))
}

async fn sources() -> impl IntoResponse {
    let hist: Vec<serde_json::Value> = HIST
        .iter()
        .map(|(k, zh, en, _)| json!({"key": k, "label_zh": zh, "label_en": en}))
        .collect();
    Json(json!({
        "datasets": [
            {"key": "a1", "data_gov_tw": 12818, "label_zh": "即時交通事故資料(A1類) CSV",
             "label_en": "Real-time crashes (A1) CSV", "key_required": false,
             "url": "https://data.gov.tw/dataset/12818", "download": A1_CSV_URL},
            {"key": "a1-json", "data_gov_tw": 57023, "label_zh": "即時交通事故資料(A1類)(json格式)",
             "label_en": "Real-time crashes (A1) JSON", "key_required": false,
             "url": "https://data.gov.tw/dataset/57023", "download": A1_JSON_URL},
            {"key": "a2", "data_gov_tw": 13139, "label_zh": "即時交通事故資料(A2類) 月別ZIP",
             "label_en": "Real-time crashes (A2) monthly ZIP", "key_required": false,
             "url": "https://data.gov.tw/dataset/13139"},
            {"key": "hist", "data_gov_tw": 12197, "label_zh": "歷史交通事故資料(102-110年度)",
             "label_en": "Historical crashes (ROC 102-110)", "key_required": false,
             "url": "https://data.gov.tw/dataset/12197"},
            {"key": "tdx", "label_zh": "TDX 運輸資料流通服務(需自備金鑰,瀏覽器直連,不落地)",
             "label_en": "TDX Transport Data eXchange (bring your own key, browser-direct, never stored)",
             "key_required": true, "url": "https://tdx.transportdata.tw/"},
        ],
        "historical": hist,
        "license_zh": "政府資料開放授權條款-第1版(OGDL v1);使用時請註明來源:內政部警政署,經政府資料開放平臺取得。",
        "license_en": "Open Government Data License v1 (OGDL v1); attribute: National Police Agency, Ministry of the Interior, via data.gov.tw.",
        "privacy_zh": "當事者性別與確切年齡於解析時即捨棄,不儲存、不回傳;年齡僅轉為粗分齡層做彙總統計。地點與座標依官方開放資料原樣呈現。",
        "privacy_en": "Party sex and exact age are discarded at parse time, never stored or returned; age is converted to coarse bands for aggregate statistics only. Location and coordinates are shown as published.",
    }))
}

async fn view(
    State(state): State<AppState>,
    Query(p): Query<ViewParams>,
) -> impl IntoResponse {
    let key = p.key.clone().unwrap_or_else(|| "a1".into());
    if p.refresh == Some(1) {
        state.cache.write().unwrap().remove(&key);
    }
    match get_dataset(&state, &key).await {
        Ok(ds) => (StatusCode::OK, Json(build_view(&ds, &p))).into_response(),
        Err(e) => (StatusCode::BAD_GATEWAY, Json(json!({"error": e}))).into_response(),
    }
}

async fn export(
    State(state): State<AppState>,
    Query(p): Query<ViewParams>,
) -> impl IntoResponse {
    let key = p.key.clone().unwrap_or_else(|| "a1".into());
    match get_dataset(&state, &key).await {
        Ok(ds) => {
            let csv = export_csv(&ds, &p);
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
                    (header::CONTENT_DISPOSITION,
                     format!("attachment; filename=\"taiwan-road-safety-{key}.csv\"")),
                ],
                csv,
            )
                .into_response()
        }
        Err(e) => (StatusCode::BAD_GATEWAY, Json(json!({"error": e}))).into_response(),
    }
}



// ---- Batch B flagship rollout: local AI gate + evidence + PMTiles info ----
fn ai_gate_b() -> &'static std::sync::atomic::AtomicBool {
    static GATE: std::sync::OnceLock<std::sync::atomic::AtomicBool> = std::sync::OnceLock::new();
    GATE.get_or_init(|| std::sync::atomic::AtomicBool::new(
        std::env::var("AI_ENABLED").map(|v| v.trim() != "0").unwrap_or(true)))
}
fn ai_enabled_b() -> bool { ai_gate_b().load(std::sync::atomic::Ordering::Relaxed) }
async fn ai_status_h() -> axum::Json<serde_json::Value> {
    axum::Json(ai_feature::status(ai_enabled_b(), "127.0.0.1:11434"))
}
async fn ai_start_h() -> axum::Json<serde_json::Value> {
    ai_gate_b().store(true, std::sync::atomic::Ordering::Relaxed);
    axum::Json(ai_feature::status(ai_enabled_b(), "127.0.0.1:11434"))
}
async fn ai_stop_h() -> axum::Json<serde_json::Value> {
    ai_gate_b().store(false, std::sync::atomic::Ordering::Relaxed);
    axum::Json(ai_feature::status(false, "127.0.0.1:11434"))
}
async fn ai_task_h(axum::Json(req): axum::Json<serde_json::Value>) -> axum::Json<serde_json::Value> {
    let enabled = ai_enabled_b();
    axum::Json(tokio::task::spawn_blocking(move || {
        ai_feature::run_task(enabled, &req, "road traffic accidents, hotspots and risk ranking (not corrected for traffic volume)", "127.0.0.1:11434")
    }).await.unwrap_or_else(|_| serde_json::json!({"status":"cannot_judge","cannot_judge":true,"reason":"task_panicked"})))
}
async fn evidence_h() -> axum::Json<serde_json::Value> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0);
    axum::Json(serde_json::json!({
        "service": "taiwan-road-safety",
        "evidence_status": "partial",
        "provenance_zh": "資料來源清單見 README.md 與 docs/API.md；本服務未儲存逐筆來源紀錄，未記錄者為 cannot_judge，不代表安全/正常/合格",
        "provenance_en": "Sources are listed in README.md and docs/API.md; per-record provenance is not stored by this service and unrecorded provenance is cannot_judge, never safe",
        "per_record_provenance": "cannot_judge",
        "ai_status_endpoint": "/api/ai/status",
        "generated_at_unix": now
    }))
}

async fn pmtiles_info_h() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "service": "taiwan-road-safety", "status": "cannot_judge", "judgeable": false,
        "format": "PMTiles v3 (MVT, uncompressed)",
        "reason_zh": "PMTiles v3 writer 已納入 src/pmtiles.rs（含單元測試），但本批尚未將本服務 collection 接上封存產生；回 cannot_judge，絕不回空檔或臆測幾何",
        "reason_en": "PMTiles v3 writer is included (src/pmtiles.rs, unit-tested) but no collection of this service is wired to archive generation in this batch; cannot_judge, never an empty or guessed archive",
        "existing_geo_endpoints": [],
        "max_zoom_range": [0, 14],
        "languages": ["zh-TW", "en", "ja", "ko", "fr", "de"],
        "i18n_note": "Homepage main copy only in six languages; untranslated content remains zh-TW/en (partial, labelled in UI)"
    }))
}

#[tokio::main]
async fn main() {
    let state = AppState::default();
    let app = Router::new()
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/ai/status", axum::routing::get(ai_status_h))
        .route("/api/ai/start", axum::routing::post(ai_start_h))
        .route("/api/ai/stop", axum::routing::post(ai_stop_h))
        .route("/api/ai/task", axum::routing::post(ai_task_h))
        .route("/api/evidence", axum::routing::get(evidence_h))
        .route("/api/pmtiles", axum::routing::get(pmtiles_info_h))
        .route("/api/health", get(health))
        .route("/api/sources", get(sources))
        .route("/api/view", get(view))
        .route("/api/export.csv", get(export))
        .with_state(state);
    let port: u16 = std::env::var("PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(8914);
    let addr = service_core::resolve_bind(std::env::var("BIND_ADDR").ok().as_deref(), None, port);
    println!("taiwan-road-safety listening on http://{addr}");
    let listener = match service_core::runtime::make_listener(&addr).await {
        Ok(v) => v,
        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }
    };
    let activity = std::sync::Arc::new(service_core::Activity::new());
    let idle_secs = service_core::idle_secs_from_env();
    let app = service_core::runtime::with_activity_tracking(app, activity.clone());
    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))
        .await { eprintln!("error: server failed: {e }"); std::process::exit(1); }
}

// ---------------- tests ----------------

#[cfg(test)]
mod tests {
    use super::*;

    const PARTY_CSV: &str = "發生年度,發生月份,發生日期,發生時間,事故類別名稱,處理單位名稱警局層,發生地點,天候名稱,光線名稱,道路類別-第1當事者-名稱,速限-第1當事者,事故類型及型態子類別名稱,肇因研判子類別名稱-主要,死亡受傷人數,當事者區分-類別-大類別名稱-車種,當事者屬-性-別名稱,當事者事故發生時年齡,經度,緯度\n\
2026,1,20260101,053700,A1,新北市政府警察局,新北市淡水區中正路 / 新北市淡水區真理街,雨,有照明且開啟,市區道路,50,追撞,酒醉(後)駕駛,死亡1;受傷1,機車,男,23,121.433604,25.174412\n\
2026,1,20260101,053700,A1,新北市政府警察局,新北市淡水區中正路 / 新北市淡水區真理街,雨,有照明且開啟,市區道路,50,追撞,酒醉(後)駕駛,死亡1;受傷1,人,女,70,121.433604,25.174412\n\
2026,2,20260203,221500,A1,桃園市政府警察局,桃園市中壢區某國小前,晴,無照明,市區道路,30,穿越道路中,未依規定減速,死亡1;受傷0,小客車(含客、貨兩用),男,40,121.22,24.95\n\
資料提供日期：115年12月22日,,,,,,,,,,,,,,,,,,\n";

    #[test]
    fn party_csv_groups_and_discards_personal_fields() {
        let (acc, party_rows, fields) = parse_party_csv(PARTY_CSV);
        assert_eq!(party_rows, 3);
        assert_eq!(fields, 19);
        assert_eq!(acc.len(), 2);
        let a = &acc[0];
        assert_eq!(a.county, "新北市");
        assert_eq!(a.deaths, 1);
        assert_eq!(a.injured, 1);
        assert!(a.moto && a.drunk && a.pedestrian);
        assert_eq!(a.age_bands, vec![2, 5]); // 23 -> 18-24, 70 -> 65+; exact age dropped
        assert!(acc[1].school_kw);
        // Serialized output must not contain sex or exact age.
        let s = serde_json::to_string(&acc).unwrap();
        assert!(!s.contains('男') && !s.contains('女'));
        assert!(!s.contains("\"age\""));
    }

    #[test]
    fn hist_csv_parses_roc_dates_and_vehicles() {
        let csv = "發生時間,發生地點,死亡受傷人數,車種,經度,緯度\n\
110年01月01日 04時49分00秒,屏東縣萬巒鄉鹿寮村三多路1-8號前,死亡1;受傷0,普通重型-機車;自用-小貨車(含客、貨兩用),120.560111,22.567105\n";
        let (acc, rows, fields) = parse_hist_csv(csv);
        assert_eq!((rows, fields, acc.len()), (1, 6, 1));
        assert_eq!(acc[0].date, "2021-01-01");
        assert_eq!(acc[0].county, "屏東縣");
        assert!(acc[0].moto);
        assert!(acc[0].cause.is_empty()); // historical schema has no cause field
    }

    #[test]
    fn csv_quoted_fields() {
        let rows = parse_csv("a,\"b,c\",\"d\"\"e\"\n1,2,3\n");
        assert_eq!(rows[0], vec!["a", "b,c", "d\"e"]);
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn hotspot_risk_ranking() {
        let (acc, _, _) = parse_party_csv(PARTY_CSV);
        let refs: Vec<&Accident> = acc.iter().collect();
        let hs = hotspots(&refs, 0.005, 10);
        assert_eq!(hs.len(), 2);
        // First cell: 1 accident, 1 death, 1 injured -> risk 10+2+1=13.
        assert_eq!(hs[0]["risk"], 13);
        assert_eq!(hs[0]["county"], "新北市");
    }

    #[test]
    fn weekday_and_age_band() {
        assert_eq!(weekday_of(2026, 1, 1), 4); // Thursday
        assert_eq!(age_band(-1), 0);
        assert_eq!(age_band(17), 1);
        assert_eq!(age_band(65), 5);
    }

    #[test]
    fn dataset_keys() {
        assert!(dataset_url("a1").is_some());
        assert!(dataset_url("a2-12").is_some());
        assert!(dataset_url("a2-13").is_none());
        assert!(dataset_url("hist-110-a1").is_some());
        assert!(dataset_url("nope").is_none());
        assert_eq!(HIST.len(), 21);
    }

    #[test]
    fn export_csv_has_no_personal_columns() {
        let (acc, party_rows, fields) = parse_party_csv(PARTY_CSV);
        let ds = Dataset {
            key: "a1".into(), label_zh: String::new(), label_en: String::new(),
            source_url: String::new(), fetched_at: String::new(),
            party_rows, fields, has_cause: true, accidents: acc,
        };
        let csv = export_csv(&ds, &ViewParams::default());
        assert!(csv.starts_with("date,time,county,location"));
        assert!(!csv.contains("性別") && !csv.contains("年齡"));
        assert_eq!(csv.lines().count(), 3);
    }
}
