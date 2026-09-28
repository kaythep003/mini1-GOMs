use redis::AsyncCommands;
#[tokio::main]
async fn main() -> redis::RedisResult<()> {
    // Connect to the Redis instance running via Docker on localhost
    let client = redis::Client::open("redis://127.0.0.1:6379/")?;
    let mut con = client.get_multiplexed_tokio_connection().await?;

    // Set a key-value pair
    let _: () = con.set("my_key", "Hello from Rust!").await?;

    // Read the value back
    let value: String = con.get("my_key").await?;
    println!("Value from Redis: {}", value);

    Ok(())
}