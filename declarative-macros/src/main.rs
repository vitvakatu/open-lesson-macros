// === Meters ===

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Meter(pub f64);

impl std::ops::Add for Meter {
    type Output = Meter;

    fn add(self, other: Meter) -> Meter {
        Meter(self.0 + other.0)
    }
}

impl std::ops::Sub for Meter {
    type Output = Meter;

    fn sub(self, other: Meter) -> Meter {
        Meter(self.0 - other.0)
    }
}

impl std::fmt::Display for Meter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} m", self.0)
    }
}

// === Seconds ===

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Second(pub f64);

impl std::ops::Add for Second {
    type Output = Second;

    fn add(self, other: Second) -> Second {
        Second(self.0 + other.0)
    }
}

impl std::ops::Sub for Second {
    type Output = Second;

    fn sub(self, other: Second) -> Second {
        Second(self.0 - other.0)
    }
}

impl std::fmt::Display for Second {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} s", self.0)
    }
}

fn main() {
    let a = Meter(1.0);
    let b = Meter(2.0);
    let c = a + b;
    println!("{}", c);

    let d = Second(5.0);
    let e = Second(4.0);
    let f = d - e;
    println!("{}", f);
}
