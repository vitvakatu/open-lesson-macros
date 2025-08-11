#![allow(unused)]

macro_rules! add {
    ($a:expr, $b:expr) => {
        $a + $b
    };
}

fn main() {
    let a = 1;
    let b = 2;
    let c = add!(a, b);
}
