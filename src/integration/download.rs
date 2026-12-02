use ::laravel::http::client;
use ::laravel::stream::TryStreamExt;
use ::laravel::time::ExactDuration;

/// A downloaded PTT list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Download {
    /// The file: a spreadsheet or a zip archive that holds one.
    pub bytes: Vec<u8>,
    /// The URL the file came from, after redirects and without a query string.
    pub url: String,
    /// The last path segment of [`url`](Self::url), for example `pk_20241031.xlsx`.
    pub file_name: Option<String>,
    /// The `Last-Modified` header, when the server sent one.
    pub last_modified: Option<String>,
}

struct Fetched {
    bytes: Vec<u8>,
    url: String,
    content_type: String,
    last_modified: Option<String>,
}

async fn fetch(url: &str, timeout: ExactDuration, max_bytes: u64) -> ::laravel::Result<Fetched> {
    let response = client::get(url)
        .user_agent("laravel-turkiye")
        .timeout(timeout)
        .ensure_successful()
        .stream()
        .await?;

    if let Some(length) = response
        .header("content-length")
        .and_then(|value| value.parse::<u64>().ok())
        && length > max_bytes
    {
        return Err(::laravel::Error::msg(format!(
            "the download is {length} bytes, more than the allowed {max_bytes} (TURKIYE_PTT_MAX_BYTES)"
        )));
    }

    let content_type = response.header("content-type").unwrap_or_default().to_lowercase();
    let last_modified = response.header("last-modified").map(str::to_owned);
    let final_url = response.url().to_owned();
    let mut chunks = response.chunks();
    let mut bytes: Vec<u8> = Vec::new();

    while let Some(chunk) = chunks.try_next().await? {
        if (bytes.len() + chunk.len()) as u64 > max_bytes {
            return Err(::laravel::Error::msg(format!(
                "the download is larger than the allowed {max_bytes} bytes (TURKIYE_PTT_MAX_BYTES)"
            )));
        }

        bytes.extend_from_slice(&chunk);
    }

    Ok(Fetched {
        bytes,
        url: final_url,
        content_type,
        last_modified,
    })
}

fn looks_like_html(fetched: &Fetched) -> bool {
    if fetched.content_type.contains("html") {
        return true;
    }

    let head = &fetched.bytes[..fetched.bytes.len().min(512)];

    String::from_utf8_lossy(head).trim_start().starts_with('<') && !fetched.bytes.starts_with(b"PK")
}

/// The URL without its query string and fragment: the part that is safe to store and show.
fn strip_query(url: &str) -> &str {
    url.split(['?', '#']).next().unwrap_or(url)
}

/// `(scheme, host with port)` of an absolute http(s) URL.
fn origin(url: &str) -> Option<(&str, &str)> {
    let (scheme, rest) = url.split_once("://")?;

    if !matches!(scheme, "http" | "https") {
        return None;
    }

    let host = rest.split(['/', '?', '#']).next()?;

    (!host.is_empty()).then_some((scheme, host))
}

/// Resolve a link of a page against the page's URL. Only http(s) links on the same host are returned.
fn resolve_link(base: &str, href: &str) -> Option<String> {
    let base = strip_query(base);
    let (scheme, host) = origin(base)?;
    let href = href.trim();

    // `javascript:`, `data:`, `mailto:` and the like are not relative paths.
    if !href.contains("://") && href.split('/').next().is_some_and(|first| first.contains(':')) {
        return None;
    }

    let absolute = if href.starts_with("//") {
        format!("{scheme}:{href}")
    } else if href.contains("://") {
        href.to_owned()
    } else if href.starts_with('/') {
        format!("{scheme}://{host}{href}")
    } else {
        let directory = base.rsplit_once('/').map_or(base, |(directory, _)| directory);

        format!("{directory}/{href}")
    };

    let (_, link_host) = origin(&absolute)?;

    link_host.eq_ignore_ascii_case(host).then_some(absolute)
}

/// The first link of an HTML page that points to a `.zip` or `.xlsx` file (a download page).
pub(crate) fn find_file_link(html: &str, page_url: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let mut search_from = 0;

    while let Some(position) = lower[search_from..].find("href=") {
        let start = search_from + position + "href=".len();
        let rest = &html[start..];
        let Some(quote) = rest.chars().next().filter(|c| matches!(c, '"' | '\'')) else {
            search_from = start;
            continue;
        };
        let rest = &rest[1..];

        if let Some(end) = rest.find(quote) {
            let href = &rest[..end];
            let path = strip_query(href).to_lowercase();

            if (path.ends_with(".zip") || path.ends_with(".xlsx"))
                && let Some(url) = resolve_link(page_url, href)
            {
                return Some(url);
            }
        }

        search_from = start;
    }

    None
}

/// Download the PTT postal code list.
///
/// `url` is the file itself or a page that links to it: when the answer is an HTML page, the first link to a `.zip`
/// or `.xlsx` file on the same host is downloaded instead. At most `max_bytes` are read.
///
/// # Errors
///
/// Fails when the request fails, the answer is larger than `max_bytes`, or an HTML page has no such link. The error
/// message names the `--file` option as the way out.
pub async fn download_list(url: &str, timeout: ExactDuration, max_bytes: u64) -> ::laravel::Result<Download> {
    let mut fetched = fetch(url, timeout, max_bytes).await?;

    if looks_like_html(&fetched) {
        let html = String::from_utf8_lossy(&fetched.bytes).into_owned();
        let Some(link) = find_file_link(&html, &fetched.url) else {
            return Err(::laravel::Error::msg(format!(
                "{} is a web page without a link to a .zip or .xlsx file. Download the postal code list from PTT yourself and run turkiye:install --file=path",
                strip_query(&fetched.url)
            )));
        };

        fetched = fetch(&link, timeout, max_bytes).await?;

        if looks_like_html(&fetched) {
            return Err(::laravel::Error::msg(format!(
                "{} answered with a web page, not a file. Download the postal code list from PTT yourself and run turkiye:install --file=path",
                strip_query(&fetched.url)
            )));
        }
    }

    let url = strip_query(&fetched.url).to_owned();
    let file_name = url
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
        .map(str::to_owned);

    Ok(Download {
        bytes: fetched.bytes,
        url,
        file_name,
        last_modified: fetched.last_modified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_file_link_on_the_same_host() {
        let html = r#"<a href="/about">x</a> <a href='https://cdn.example.org/pk.zip'>off host</a>
            <a href="/Upload/files/pk_list.zip?v=2">list</a>"#;

        assert_eq!(
            find_file_link(html, "https://www.example.com/posta-kodu?x=1").as_deref(),
            Some("https://www.example.com/Upload/files/pk_list.zip?v=2")
        );
        assert_eq!(find_file_link("<a href=\"/a.pdf\">", "https://www.example.com/"), None);
    }

    #[test]
    fn resolves_relative_links() {
        assert_eq!(
            resolve_link("https://h.example/a/b", "files/pk.xlsx").as_deref(),
            Some("https://h.example/a/files/pk.xlsx")
        );
        assert_eq!(
            resolve_link("https://h.example/a", "//h.example/x.zip").as_deref(),
            Some("https://h.example/x.zip")
        );
        assert_eq!(resolve_link("https://h.example/a", "javascript:x.zip"), None);
    }
}
