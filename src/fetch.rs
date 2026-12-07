use scraper::{Html, Selector};
use std::collections::HashSet;
use url::Url;

pub struct Page {
    pub ext: String,
    pub words: u64,
    pub links: Vec<String>,
}

pub async fn fetch_and_parse(http: &reqwest::Client, url: &str, base: &str) -> Option<Page> {
    let resp = match http.get(url).send().await {
        Ok(r) if r.status().is_success() => r,
        Ok(_) => return None, // 404 etc.
        Err(e) => {
            eprintln!("fetch failed {url}: {e}");
            return None;
        }
    };

    let ext = extension_of(&Url::parse(url).ok()?);
    let final_url = resp.url().clone(); // after redirects; relative links resolve against this

    if !is_html(&resp) {
        return Some(Page { ext, words: 0, links: vec![] });
    }

    let body = resp.text().await.ok()?;
    let (words, links) = parse_html(&body, &final_url, base);
    Some(Page { ext, words, links })
}

fn is_html(resp: &reqwest::Response) -> bool {
    resp.headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|ct| {
            let ct = ct.to_ascii_lowercase();
            ct.starts_with("text/html") || ct.starts_with("application/xhtml+xml")
        })
        .unwrap_or(false)
}

fn extension_of(url: &Url) -> String {
    url.path_segments()
        .and_then(|segs| segs.last())
        .and_then(|seg| seg.rsplit_once('.'))
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .filter(|ext| !ext.is_empty())
        .unwrap_or_else(|| "html".to_string())
}

fn parse_html(body: &str, page_url: &Url, base: &str) -> (u64, Vec<String>) {
    let doc = Html::parse_document(body);


    let sel = Selector::parse("a[href]").unwrap();
    let mut links = HashSet::new();
    for el in doc.select(&sel) {
        let Some(href) = el.value().attr("href") else { continue };
        let Ok(mut u) = page_url.join(href.trim()) else { continue };
        if !matches!(u.scheme(), "http" | "https") {
            continue;
        }
        u.set_fragment(None);
        let s = u.to_string();
        if s.starts_with(base) {
            links.insert(s);
        }
    }


    let mut words = 0u64;
    for node in doc.tree.nodes() {
        let Some(text) = node.value().as_text() else { continue };
        let in_code = node
            .parent()
            .and_then(|p| p.value().as_element())
            .map_or(false, |e| matches!(e.name(), "script" | "style"));
        if in_code {
            continue;
        }
        words += text
            .to_lowercase()
            .split_whitespace()
            .filter(|w| w.starts_with(|c: char| c.is_ascii_lowercase()))
            .count() as u64;
    }

    (words, links.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions() {
        let ext = |s: &str| extension_of(&Url::parse(s).unwrap());
        assert_eq!(ext("https://x.org/a/B.JPEG"), "jpeg");
        assert_eq!(ext("https://x.org/api/"), "html");
        assert_eq!(ext("https://x.org/docs/intro"), "html");
        assert_eq!(ext("https://x.org/v1.2/intro"), "html");
    }

    #[test]
    fn words_and_links() {
        let html = r#"<html><body><!-- hidden words --><p class="Foo">Ant ant 42 (paren)</p>
            <a href="/docs/a.html#x">a</a><a href="https://other.com/">o</a>
            <script>var x = 1;</script></body></html>"#;
        let page = Url::parse("https://x.org/docs/").unwrap();
        let (words, links) = parse_html(html, &page, "https://x.org/docs/");
        assert_eq!(words, 4);
        assert_eq!(links, vec!["https://x.org/docs/a.html"]);
    }
}