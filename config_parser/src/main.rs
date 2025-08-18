#![allow(unused, dead_code)]
use clap::Parser;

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

#[derive(Debug, clap::Parser)]
#[clap(version, about)]
struct Args {
    config_path: String,
    #[clap(short, long, default_value = "2")]
    default_precision: usize,
}

fn main() {
    let args = Args::parse();
    DEFAULT_PRECISION
        .set(args.default_precision)
        .expect("Failed to set default precision");

    let config_file =
        std::fs::read_to_string(args.config_path).expect("Failed to read config file");
    let config: Config = serde_json::from_str(&config_file).expect("Failed to parse config file");
    println!("{config:#?}");
}
