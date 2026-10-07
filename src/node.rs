use std::{collections::HashMap, time::Duration};
use redis::{aio::ConnectionManager, AsyncCommands};

use crate::{connection::Ctx, fetch::fetch_and_parse};

pub async fn run(ctx: Ctx) -> anyhow::Result<()> {
    let mut conn = ctx.redis.clone();
    let mut bases: HashMap<String, String> = HashMap::new();
    let mut rotate = 0usize;

    println!("node started, waiting for work");
    loop {

        let permit = ctx.permits.clone().acquire_owned().await?;


        match claim(&mut conn, &mut rotate).await? {
            Some((job, url)) => {
                let base = match bases.get(&job) {
                    Some(b) => b.clone(),
                    None => {
                        let b: String = conn.hget(format!("job:{job}:meta"), "base").await?;
                        bases.insert(job.clone(), b.clone());
                        b
                    }
                };


                let ctx = ctx.clone();
                tokio::spawn(async move {
                    process(&ctx, &job, &url, &base).await;
                    drop(permit);
                });
            }
            None => {
                drop(permit);
                tokio::time::sleep(Duration::from_millis(150)).await;
            }
        }
    }
}

async fn claim(
    conn: &mut ConnectionManager,
    rotate: &mut usize,
) -> anyhow::Result<Option<(String, String)>> {
    let mut jobs: Vec<String> = conn.smembers("jobs:active").await?;
    if jobs.is_empty() {
        return Ok(None);
    }
    jobs.sort();
    *rotate = rotate.wrapping_add(1);

    let n = jobs.len();
    for i in 0..n {
        let job = &jobs[(*rotate + i) % n];

        let url: Option<String> = conn.rpop(format!("job:{job}:frontier"), None).await?;
        if let Some(url) = url {
            return Ok(Some((job.clone(), url)));
        }
    }
    Ok(None)
}


async fn process(ctx: &Ctx, job: &str, url: &str, base: &str) {
    let mut conn = ctx.redis.clone();

    if let Err(e) = work(ctx, &mut conn, job, url, base).await {
        eprintln!("[{job}] error on {url}: {e}");
    }
    if let Err(e) = finish(&mut conn, job).await {
        eprintln!("[{job}] finish failed for {url}: {e}");
    }
}

async fn work(
    ctx: &Ctx,
    conn: &mut ConnectionManager,
    job: &str,
    url: &str,
    base: &str,
) -> anyhow::Result<()> {

    let Some(page) = fetch_and_parse(&ctx.http, url, base).await else {
        return Ok(());
    };


    let _: () = redis::pipe()
        .hincr(format!("job:{job}:stats"), "num_files", 1).ignore()
        .hincr(format!("job:{job}:stats"), "total_word_count", page.words).ignore()
        .hincr(format!("job:{job}:exts"), &page.ext, 1).ignore()
        .query_async(conn)
        .await?;


    for link in page.links {
        let is_new: bool = conn.sadd(format!("job:{job}:visited"), &link).await?;
        if is_new {
            let _: i64 = conn.incr(format!("job:{job}:pending"), 1).await?;
            let _: () = conn.lpush(format!("job:{job}:frontier"), &link).await?;
        }
    }
    Ok(())
}

async fn finish(conn: &mut ConnectionManager, job: &str) -> anyhow::Result<()> {
    let left: i64 = conn.decr(format!("job:{job}:pending"), 1).await?;
    if left == 0 {
        let _: () = redis::pipe()
            .atomic()
            .hset(format!("job:{job}:meta"), "state", "done").ignore()
            .srem("jobs:active", job).ignore()
            .query_async(conn)
            .await?;
    }
    Ok(())
}