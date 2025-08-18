#![allow(unused, dead_code)]

#[derive(Debug, serde::Serialize)]
struct Config {
    precision: usize,
    unit: Unit,
}

#[derive(Debug, Default, serde::Serialize)]
enum Unit {
    #[default]
    Meter,
    Second,
}

fn main() {
    let config = Config {
        precision: 5,
        unit: Unit::Meter,
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&config).expect("Failed to serialize config")
    );
}
