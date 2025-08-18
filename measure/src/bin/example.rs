fn some_long_running_function() -> i32 {
    std::thread::sleep(std::time::Duration::from_millis(1430));
    42
}

fn main() {
    let start = std::time::Instant::now();

    let result = some_long_running_function();

    let duration = start.elapsed();
    println!(
        "some_long_running_function took: {:?} seconds",
        duration.as_secs_f64()
    );

    println!("result: {result}");
}
