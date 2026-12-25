// JavaScript SDK example (Node 18+ or browser fetch) for taiwan-road-safety.
const BASE = "http://127.0.0.1:8914";

async function main() {
  // A2 month 1, drunk-driving topic, ~1 km hotspot grid
  const view = await (await fetch(`${BASE}/api/view?key=a2-01&topic=drunk&grid=0.01`)).json();
  console.log("summary:", view.summary);
  console.log("top hotspots:", view.hotspots.slice(0, 3));
  console.log("drunk topic:", view.topics.drunk);

  // Historical A1 (ROC 110) county statistics
  const hist = await (await fetch(`${BASE}/api/view?key=hist-110-a1`)).json();
  console.log("hist by_county:", hist.stats.by_county);

  // TDX requires your own key: exchange a token browser-direct at
  // https://tdx.transportdata.tw/auth/realms/TDXConnect/protocol/openid-connect/token
  // then call https://tdx.transportdata.tw/api/basic/v2/... with the Bearer token.
  // Never send your TDX secret to this platform's server.
}

main().catch((e) => { console.error(e); process.exit(1); });
