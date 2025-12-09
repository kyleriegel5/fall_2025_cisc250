use std::time::Instant;
use tokio::task;
use tokio::time::{sleep, Duration};

fn fibonacci(number: u64) -> u64 {
    if number <= 1 {return number}

    return fibonacci(number - 2) + fibonacci(number - 1)
}

#[tokio::main]
async fn main() {
    let numbers: Vec<u64> = vec![25, 30, 35, 40, 45];

    let mut handles: Vec<task::JoinHandle<(u64, u64, u128)>> = Vec::new();

    for number in numbers {
        handles.push(task::spawn(async move {
            let start: Instant = Instant::now();
            let result: u64 = fibonacci(number);
            let duration: u128  = start.elapsed().as_millis();
            (number, result, duration)
        }));
    }

    for handle in handles {
        let (number, result, duration) = handle.await.unwrap();
        println!("The fibonacci number of {} is {}, and took {:?} milliseconds to compute", number, result, duration);
        sleep(Duration::from_millis(500)).await;
    }
}
