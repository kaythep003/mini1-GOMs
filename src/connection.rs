use std::{sync::Arc, time::Duration};
use redis::aio::ConnectionManager;
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct Ctx {
    pub redis: ConnectionManager,
    pub http: reqwest::Client,
    pub permits: Arc<Semaphore>,   
}

impl Ctx {
    pub async fn new(redis_addr: &str) -> anyhow::Result<Self> {
        Self::with_concurrency(redis_addr, 10).await
    }

    pub async fn with_concurrency(redis_addr: &str, max_in_flight: usize) -> anyhow::Result<Self> {
        let client = redis::Client::open(format!("redis://{redis_addr}"))?;
        let redis = ConnectionManager::new(client).await?;

        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("goms-crawler/1.0")
            .build()?;

        Ok(Self { redis, http, permits: Arc::new(Semaphore::new(max_in_flight)) })
    }
}
