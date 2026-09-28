use std::sync::Arc;
use tokio::sync::Semaphore;

#[tokio::main]
async fn main() {
    // Limit to 5 concurrent requests at a time
    let max_concurrent_requests = 10;
    let semaphore = Arc::new(Semaphore::new(max_concurrent_requests));

    let mut handles = vec![];

    for i in 0..20 {
        // Clone the semaphore reference for the spawned task
        let permit = semaphore.clone().acquire_owned().await.unwrap();

        let handle = tokio::spawn(async move {
            println!("Starting request {}", i);

            // Simulate an HTTP request or heavy work
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;

            println!("Finished request {}", i);

            // Explicitly dropping the permit releases the slot back to the semaphore
            drop(permit);
        });

        handles.push(handle);
    }

    // Wait for all tasks to complete
    for handle in handles {
        let _ = handle.await;
    }
}