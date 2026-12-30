use std::thread::sleep;
use std::time::{Duration, Instant};

fn main() {
    let start: Instant = Instant::now();

    sleep(Duration::from_millis(50));

    let took: Duration = start.elapsed();
    println!("took {took:?}");
}
