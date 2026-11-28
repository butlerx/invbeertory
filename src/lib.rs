//! Invbeertory: a beer inventory site.
//!
//! The browser entry point (`src/main.rs`) hydrates pages that the
//! `prerender` binary (`src/bin/prerender.rs`) rendered to static HTML at
//! build time.

mod app;
mod components;
mod formatting;
mod pages;
pub mod site;
mod storage;

pub use app::{App, ServerApp, ServerAppProps};
