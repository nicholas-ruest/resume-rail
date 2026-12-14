fn main() {
    println!(
        "{}",
        serde_json::to_string_pretty(&rr_benchmark::run()).expect("benchmark result serializes")
    );
}
