#![allow(unused, dead_code)]

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Config {
    #[serde(default = "default_precision")]
    precision: usize,
    #[serde(default)]
    unit: Unit,
}

static DEFAULT_PRECISION: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
fn default_precision() -> usize {
    *DEFAULT_PRECISION.get_or_init(|| {
        eprintln!("Default precision was not set, using 2 as a fallback");
        2
    })
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Unit {
    #[default]
    Meter,
    Second,
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<String>>();
    let config_path = args.get(0).expect("No config path provided");
    let default_precision = args
        .get(1)
        .map(|s| s.parse::<usize>().expect("Invalid precision"));
    if let Some(precision) = default_precision {
        DEFAULT_PRECISION
            .set(precision)
            .expect("Failed to set default precision");
    }

    let config_file = std::fs::read_to_string(config_path).expect("Failed to read config file");
    let config: Config = serde_json::from_str(&config_file).expect("Failed to parse config file");
    println!("{config:#?}");
}
