#![allow(unused, dead_code)]

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Config {
    #[serde(default = "default_precision")]
    precision: usize,
    #[serde(default)]
    unit: Unit,
}

fn default_precision() -> usize {
    2
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Unit {
    #[default]
    Meter,
    Second,
}

fn main() {
    let config_file = std::fs::read_to_string("config.json").expect("Failed to read config file");
    let config: Config = serde_json::from_str(&config_file).expect("Failed to parse config file");
    println!("{config:#?}");
}
