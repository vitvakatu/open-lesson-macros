macro_rules! unit {
    () => {
        compile_error!(r#"Usage: unit!(Meter :: "m", Second :: "s", Milliseconds :: "ms")"#);
    };
    ($($name:ident :: $suffix:literal),* $(,)?) => {
        $(
            unit!(@ $name, $suffix);
        )*
    };
    (@ $name:ident, $suffix:literal) => {
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        pub struct $name(pub f64);

        impl std::ops::Add for $name {
            type Output = Self;

            fn add(self, other: Self) -> Self::Output {
                $name(self.0 + other.0)
            }
        }

        impl std::ops::Sub for $name {
            type Output = Self;

            fn sub(self, other: Self) -> Self::Output {
                $name(self.0 - other.0)
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{} {}", self.0, $suffix)
            }
        }
    };
}

unit! {}

fn main() {}
