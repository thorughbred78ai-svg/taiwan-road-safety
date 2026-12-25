// Rust SDK example for taiwan-road-safety (ureq + serde_json).
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = "http://127.0.0.1:8914";

    // A1 crashes, pedestrian topic
    let mut resp = ureq::get(&format!("{base}/api/view?key=a1&topic=pedestrian")).call()?;
    let view: serde_json::Value = resp.body_mut().read_json()?;
    println!("summary: {}", view["summary"]);
    println!("top hotspot: {}", view["hotspots"][0]);
    println!("pedestrian topic: {}", view["topics"]["pedestrian"]);

    // Sources catalog (dataset ids, license, privacy notes)
    let mut resp = ureq::get(&format!("{base}/api/sources")).call()?;
    let sources: serde_json::Value = resp.body_mut().read_json()?;
    println!("datasets: {}", sources["datasets"]);
    Ok(())
}
