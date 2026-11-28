//! Renders every page of the site to static HTML after `trunk build`, so
//! crawlers and link previews see real content. The browser app then
//! hydrates the markup instead of rendering from scratch.
//!
//! Usage: `cargo run --release --features ssr --bin prerender -- [dist]`
//!
//! Writes, inside `dist`:
//! - `index.html`, `<page>.html` and `<brewery>/<year>/<name>.html`
//!   (Cloudflare Pages serves `/stock` from `stock.html`)
//! - `404.html`, which Pages serves with a 404 status for unknown paths
//! - `sitemap.xml` and `robots.txt`
//!
//! `SITE_URL` sets the canonical origin (default `https://pints.me`).

use invbeertory::{
    site::{self, Page},
    ServerApp, ServerAppProps,
};
use std::{
    env,
    error::Error,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};
use yew::LocalServerRenderer;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Not allowed in file names on Windows, and so rejected by GitHub's
/// artifact upload; `slug` replaces them.
const UNPORTABLE: [char; 9] = ['/', '\\', '"', ':', '<', '>', '|', '*', '?'];

const APP_ROOT: &str = r#"<div id="app"></div>"#;

fn main() -> Result<()> {
    let dist = PathBuf::from(env::args().nth(1).unwrap_or_else(|| "dist".to_owned()));
    let site_url = env::var("SITE_URL").unwrap_or_else(|_| "https://pints.me".to_owned());
    let site_url = site_url.trim_end_matches('/');

    let template = fs::read_to_string(dist.join("index.html")).map_err(|e| {
        format!(
            "{}: {e} (run `trunk build` first)",
            dist.join("index.html").display()
        )
    })?;
    if !template.contains(APP_ROOT) {
        return Err(format!("index.html has no {APP_ROOT} to render into").into());
    }
    if !template.contains("</head>") {
        return Err("index.html has no </head>".into());
    }

    let pages = site::pages()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let local = tokio::task::LocalSet::new();

    for page in &pages {
        let body = local.block_on(&runtime, render(&page.path));
        let html = fill_template(&template, page, &body, site_url);
        let file = dist.join(output_file(&page.path)?);
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&file, html)?;
    }

    fs::write(dist.join("sitemap.xml"), sitemap(&pages, site_url))?;
    fs::write(
        dist.join("robots.txt"),
        format!("User-agent: *\nAllow: /\n\nSitemap: {site_url}/sitemap.xml\n"),
    )?;

    println!(
        "Prerendered {} pages, sitemap.xml and robots.txt into {}",
        pages.len(),
        dist.display()
    );
    Ok(())
}

async fn render(path: &str) -> String {
    LocalServerRenderer::<ServerApp>::with_props(ServerAppProps {
        path: path.to_owned().into(),
    })
    .render()
    .await
}

/// Puts the rendered body into `#app` and the page's tags into `<head>`.
fn fill_template(template: &str, page: &Page, body: &str, site_url: &str) -> String {
    let title = escape(&page.title);
    let description = escape(&page.description);
    let url = escape(&format!("{site_url}{}", page.path));
    let site_name = escape(&site::site_name());

    let mut head = format!(
        r#"<meta name="description" content="{description}" />
    <meta property="og:site_name" content="{site_name}" />
    <meta property="og:title" content="{title}" />
    <meta property="og:description" content="{description}" />
    <meta name="twitter:title" content="{title}" />
    <meta name="twitter:description" content="{description}" />
"#
    );
    if page.indexable {
        let _ = write!(
            head,
            r#"    <link rel="canonical" href="{url}" />
    <meta property="og:url" content="{url}" />
"#
        );
    } else {
        head.push_str("    <meta name=\"robots\" content=\"noindex\" />\n");
    }

    let html = replace_title(template, &title)
        .replacen("</head>", &format!("{head}  </head>"), 1)
        .replacen(
            APP_ROOT,
            &format!(
                r#"<div id="app" data-path="{}">{body}</div>"#,
                escape(&page.path)
            ),
            1,
        );
    html
}

fn replace_title(template: &str, title: &str) -> String {
    match (template.find("<title>"), template.find("</title>")) {
        (Some(start), Some(end)) if start < end => {
            format!("{}<title>{title}{}", &template[..start], &template[end..])
        }
        _ => template.replacen("</head>", &format!("<title>{title}</title></head>"), 1),
    }
}

/// `/` → `index.html`, `/404` → `404.html`, `/stock` → `stock.html`,
/// `/a%20b/2020/c` → `a b/2020/c.html`.
fn output_file(path: &str) -> Result<PathBuf> {
    if path == "/" {
        return Ok(PathBuf::from("index.html"));
    }
    let mut file = PathBuf::new();
    for segment in path.trim_matches('/').split('/') {
        let segment = percent_decode(segment)?;
        if segment.is_empty()
            || segment == "."
            || segment == ".."
            || segment.contains(UNPORTABLE)
            || segment.contains(char::is_control)
        {
            return Err(format!("cannot write page for unsafe path {path:?}").into());
        }
        file.push(segment);
    }
    let name = file
        .file_name()
        .map(|name| format!("{}.html", name.to_string_lossy()))
        .ok_or_else(|| format!("empty path {path:?}"))?;
    file.set_file_name(name);
    debug_assert!(Path::new(&file).is_relative());
    Ok(file)
}

fn percent_decode(segment: &str) -> Result<String> {
    let bytes = segment.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = segment
                .get(i + 1..i + 3)
                .ok_or_else(|| format!("bad escape in {segment:?}"))?;
            out.push(u8::from_str_radix(hex, 16)?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    Ok(String::from_utf8(out)?)
}

fn sitemap(pages: &[Page], site_url: &str) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for page in pages.iter().filter(|page| page.indexable) {
        let _ = writeln!(
            xml,
            "  <url><loc>{}</loc></url>",
            escape(&format!("{site_url}{}", page.path))
        );
    }
    xml.push_str("</urlset>\n");
    xml
}

/// Escapes text for HTML/XML attributes and text.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_files() {
        assert_eq!(
            output_file("/").expect("root page"),
            PathBuf::from("index.html")
        );
        assert_eq!(
            output_file("/404").expect("404 page"),
            PathBuf::from("404.html")
        );
        assert_eq!(
            output_file("/white_hag/2019/beann%20gulban").expect("beer page"),
            PathBuf::from("white_hag/2019/beann gulban.html")
        );
        assert!(output_file("/a/%2E%2E/b").is_err());
        assert!(output_file("/a/b%2Fc/d").is_err());
        assert!(output_file("/a/2020/b%7Cc").is_err());
    }

    #[test]
    fn fills_head_and_body() {
        let template = "<html><head><title>Invbeertory</title></head><body><div id=\"app\"></div></body></html>";
        let page = Page {
            path: "/stock".to_owned(),
            title: "Stock & \"more\"".to_owned(),
            description: "d".to_owned(),
            indexable: true,
        };
        let html = fill_template(template, &page, "<main>hi</main>", "https://pints.me");
        assert!(html.contains("<title>Stock &amp; &quot;more&quot;</title>"));
        assert!(html.contains(r#"<link rel="canonical" href="https://pints.me/stock" />"#));
        assert!(html.contains(r#"<div id="app" data-path="/stock"><main>hi</main></div>"#));
    }
}
