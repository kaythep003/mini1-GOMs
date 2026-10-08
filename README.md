# mini1 - Distributed Asynchronous Web Crawler

 `main.rs`   
 
 `cli.rs` -- Declare `node`, `submit`, `status`, and `stats` commands 
 
 `connection.rs`  -- Redis connection, HTTP client, and Semaphore cap requests  
 
 `commands.rs`-- The logic behind `submit`, `status`, and `stats`. Talks only through Redis. 
 
 `node.rs` -- claim a URL, crawled , record the result, queue newly found links, and detect when a job is finished. 
 
 `fetch.rs` --  decides whether a page is HTML, extracts links, counts words, and works out the file extension. 

### 1. Start Redis

```bash
docker compose up -d
```
### 2. Build

```bash
cargo build --release
```
### 3. Start N nodes

```bash
./target/release/crawl node
```
or 

```bash
./target/release/crawl --redis 192.168.1.5:6379 node
```

### 4. Submit one or more URLs

```bash
./target/release/crawl submit https://example.org/docs/ https://example.org/blog/
# job 7f3a9c21 https://example.org/docs/
# job 91c2e0b4 https://example.org/blog/
```

### 5. Read the status

```bash
./target/release/crawl status 7f3a9c21        # one snapshot
./target/release/crawl status -f 7f3a9c21     # follow, like tail -f
```

### 6. Read the stats after the crawl finishes

```bash
./target/release/crawl stats 7f3a9c21
```

### 7. Resetting and re-crawling

```bash
docker exec crawl-redis redis-cli FLUSHALL
```

### Commands
 `crawl node`  -- Joins the cluster and crawls. Each node has at most 10 requests in flight
 
 `crawl node --concurrency <N>` can set the number of requests to that particular node from 1-10 (maximum)
 
 `crawl submit <url>...`  -- Creates one job per URL and prints each job ID 
 
 `crawl status <job>`  Prints a snapshot of progress.
 
 `crawl status -f <job>` --  Follows progress and exits when the job finishes
 
 `crawl stats <job>` -- Prints the final statistics of a finished job 

## How the nodes coordinate

Each job has one shared frontier list. Every node loops, wait for a free slot, pop a URL from some active job, spawn a task to
process it. Each node never talks to each other. The coomunication has to been done only through Redis. The starting job will be rotated for each iteration.


## How each page is crawled once
A link is queued only if adding it to the visited set reports that it was new `SADD job:{id}:visited <url>`.  
While the claiming process of taking a URL from the frontier is also atomic, so two nodes cannottake the same queued URL.
Between these 2 atomic operations, each URL enters the queue once and leaves it once.

## How progress is tracked

| **crawled** | Files confirmed to exist so far  |
| **frontier** | URLs waiting to be taken by a node | 
| **in flight** | URLs a node has taken and is processing right now |
| **done** | Whether the job has finished |

`status -f` is set to repeat the tracking every 500 ms and will print a line only when
something changed, and exits once the job is done.

`status` reads the job's state first and the counters after. The final stats
are written before the job is marked done.

`crawl stats` prints the final result if and only if the job is done 

## How the cluster knows a job is done
The job has pending status to check whether it is finished or not
1. It starts at 1 when the job is created (the start page).
2. Every newly queued link adds 1, before the link is pushed onto the frontier.
3. Every page that finishes subtracts 1, after all of its own links have
   already been added.
4. The node in which subtraction returns 0 marks the job done.

## Files, URLs, words, extensions, and base path
- **Fragments are dropped.** `page.html#a` and `page.html#b` are one file. 
- **Query strings are kept.** `?page=2` and `?page=3` are different files.
- **Only `<a href>` links are followed.** 
- **The base path is a plain string-prefix match** on the normalized URL.
  Because it is a plain prefix, a base of `.../docs` (no trailing slash) would
  also match `.../docs-old`; submit the base with a trailing slash to avoid that.
- **Relative links resolve against the final URL after redirects.** A `<base
  href>` tag is ignored.
- **Broken links are not files.** 
- **HTML is detected from the `Content-Type` header**  not from the URL.
- **One request per URL.**
- **Extensions come from the last path segment, lowercased.** A URL with no
  extension (`/api/`, `/docs/intro`) counts as `html`. `jpg` and `jpeg` stay
  different. The extension comes from the URL even if the `Content-Type`
  disagrees. Whatever follows the last dot is taken literally, for example, a name such
  as `printf.3` is counted under the extension `3`.
- **Words:** only text nodes count (and text inside `<script>` and `<style>` is also excluded. Text is
  lowercased, split on whitespace, and a token counts as a word only if it
  starts with `a`-`z`.
- **Resubmitting the same URL** including a variant that differs only by its
  fragment maps to the same job






