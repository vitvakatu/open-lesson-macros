use measure::measure;

#[measure]
fn some_long_running_function() -> i32 {
    std::thread::sleep(std::time::Duration::from_millis(1430));
    42
}

fn main() {
    let result = some_long_running_function();
    println!("result: {result}");
}
