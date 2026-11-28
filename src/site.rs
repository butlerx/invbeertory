//! Page titles and descriptions, shared by the browser (document title) and
//! the prerenderer (`<head>` tags, sitemap).

use crate::{
    app::Route,
    formatting::{self, brewer, style},
    storage::Stock,
};
use std::collections::HashSet;
use yew_router::Routable;

const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");

/// Site name as shown in titles, e.g. "Invbeertory".
#[must_use]
pub fn site_name() -> String {
    formatting::capitalise(env!("CARGO_PKG_NAME")).to_string()
}

/// `<title>` for a page: "Page | Invbeertory", or just the site name.
#[must_use]
pub fn document_title(page: Option<&str>) -> String {
    match page {
        Some(page) => format!("{page} | {}", site_name()),
        None => site_name(),
    }
}

/// One prerenderable page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// URL path, percent-encoded as in links (`Route::to_path`).
    pub path: String,
    /// Full `<title>`.
    pub title: String,
    pub description: String,
    /// Listed in the sitemap and canonical (false for the 404 page).
    pub indexable: bool,
}

/// Every page of the site, built from the embedded inventory.
///
/// # Errors
///
/// Returns an error if the embedded inventory CSV cannot be parsed.
pub fn pages() -> Result<Vec<Page>, String> {
    let stock = Stock::load().map_err(|error| error.to_string())?;
    let breweries = stock
        .beers
        .iter()
        .map(|beer| beer.brewery.to_lowercase())
        .collect::<HashSet<_>>()
        .len();
    let in_stock = stock.current_stock().len();

    let page = |route: &Route, title: Option<&str>, description: String| Page {
        path: route.to_path(),
        title: document_title(title),
        description,
        indexable: *route != Route::NotFound,
    };

    let mut pages = vec![
        page(
            &Route::Home,
            None,
            format!(
                "{DESCRIPTION}: {} beers from {breweries} breweries, searchable by name, brewery, style and ingredient.",
                stock.beers.len()
            ),
        ),
        page(
            &Route::Stock,
            Some("Current Stock"),
            format!("The {in_stock} beers currently in the cellar, with style, ABV and size."),
        ),
        page(
            &Route::History,
            Some("History"),
            format!("Every beer bought so far: {} beers from {breweries} breweries.", stock.beers.len()),
        ),
        page(
            &Route::Graphs,
            Some("Brewery Stats"),
            "Charts of beers bought by brewery and style, and the ABV of what is in stock.".to_owned(),
        ),
        page(
            &Route::NotFound,
            Some("404: Not found"),
            "This page could not be found.".to_owned(),
        ),
    ];

    // Duplicate rows (same beer bought in separate batches) share a page.
    let mut seen = HashSet::new();
    for beer in stock.beers.iter() {
        let route = Route::beer(beer);
        if !seen.insert(route.to_path()) {
            continue;
        }
        let description = format!(
            "{} is {} {} from {} ({}), {}% ABV.",
            beer.name,
            formatting::article(&style::format(beer)),
            style::format(beer),
            brewer::format(beer),
            beer.year,
            beer.abv
        );
        pages.push(page(&route, Some(&beer.name), description));
    }
    Ok(pages)
}
