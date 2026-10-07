use std::time::Duration;

use redis::{aio::ConnectionManager, AsyncCommands};
use sha2::{Digest, Sha256};
use url::Url;

use crate::connection::Ctx;



pub fn normalize(raw: &str) -> anyhow::Result<String> {
    let mut u = Url::parse(raw)?;
    anyhow::ensure!(matches!(u.scheme(), "http" | "https"), "only http(s) URLs: {raw}");
    u.set_fragment(None);
    Ok(u.to_string())
}

pub async fn submit(redis_addr: &str, urls: Vec<String>) -> anyhow::Result<()> {
    let mut conn = Ctx::new(redis_addr).await?.redis;
    for raw in urls {
        match submit_one(&mut conn, &raw).await {
            Ok((id, url)) => println!("job {id} {url}"),
            Err(e) => eprintln!("skipping {raw}: {e}"),
        }
    }
    Ok(())
}

async fn submit_one(conn: &mut ConnectionManager, raw: &str) -> anyhow::Result<(String, String)> {
    let url = normalize(raw)?;
    let digest = Sha256::digest(url.as_bytes());
    let id: String = digest.iter().take(4).map(|b| format!("{b:02x}")).collect();


    let created: bool = conn.hset_nx("jobs:by_url", &url, &id).await?;
    if !created {
        let existing: String = conn.hget("jobs:by_url", &url).await?;
        return Ok((existing, url));
    }


    let _: () = redis::pipe()
        .atomic()
        .hset(format!("job:{id}:meta"), "base", &url).ignore()
        .hset(format!("job:{id}:meta"), "state", "running").ignore()
        .set(format!("job:{id}:pending"), 1).ignore()
        .sadd(format!("job:{id}:visited"), &url).ignore()
        .lpush(format!("job:{id}:frontier"), &url).ignore()
        .sadd("jobs:active", &id).ignore()
        .query_async(conn)
        .await?;

    Ok((id, url))
}


struct Snapshot {
    crawled: i64,
    frontier: i64,
    in_flight: i64,
    done: bool,
}

async fn snapshot(conn: &mut ConnectionManager, job: &str) -> anyhow::Result<Snapshot> {

    let state: Option<String> = conn.hget(format!("job:{job}:meta"), "state").await?;
    let state = state.ok_or_else(|| anyhow::anyhow!("no such job: {job}"))?;

    let crawled: Option<i64> = conn.hget(format!("job:{job}:stats"), "num_files").await?;
    let frontier: i64 = conn.llen(format!("job:{job}:frontier")).await?;
    let pending: Option<i64> = conn.get(format!("job:{job}:pending")).await?;

    Ok(Snapshot {
        crawled: crawled.unwrap_or(0),
        frontier,

        in_flight: (pending.unwrap_or(0) - frontier).max(0),
        done: state == "done",
    })
}

pub async fn status(redis_addr: &str, job: &str, follow: bool) -> anyhow::Result<()> {
    let mut conn = Ctx::new(redis_addr).await?.redis;
    let mut last = String::new();

    loop {
        let s = snapshot(&mut conn, job).await?;
        let line = format!(
            "crawled {} frontier {} in flight {} {}",
            s.crawled, s.frontier, s.in_flight,
            if s.done { "done" } else { "running" }
        );
        if line != last {
            println!("{line}");
            last = line;
        }
        if !follow || s.done {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}



pub async fn stats(redis_addr: &str, job: &str) -> anyhow::Result<()> {
    let mut conn = Ctx::new(redis_addr).await?.redis;

    let state: Option<String> = conn.hget(format!("job:{job}:meta"), "state").await?;
    match state.as_deref() {
        None => anyhow::bail!("no such job: {job}"),
        Some("done") => {}
        Some(_) => {
            println!("job {job} is not finished yet (try `status -f {job}`)");
            return Ok(());
        }
    }

    let files: Option<u64> = conn.hget(format!("job:{job}:stats"), "num_files").await?;
    let words: Option<u64> = conn.hget(format!("job:{job}:stats"), "total_word_count").await?;
    let mut exts: Vec<(String, u64)> = conn.hgetall(format!("job:{job}:exts")).await?;
    exts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))); // biggest first, ties alphabetical

    println!(
        "files: {} extensions: {} words: {}",
        files.unwrap_or(0), exts.len(), words.unwrap_or(0)
    );
    let line: Vec<String> = exts.iter().map(|(e, c)| format!("{e} {c}")).collect();
    println!("{}", line.join("  "));
    Ok(())
}

