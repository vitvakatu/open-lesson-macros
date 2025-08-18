#![allow(unused, dead_code)]

#[derive(Debug)]
struct Config {
    precision: usize,
    unit: Unit,
}

#[derive(Debug, Default)]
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
    println!("{config:#?}");
}
