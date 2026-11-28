use crate::{components::header::Header, site};
use chrono::Datelike;
use implicit_clone::unsync::IString;
use web_sys::window;
use yew::{classes, function_component, html, use_effect_with, Children, Html, Properties};

const AUTHORS: &str = env!("CARGO_PKG_AUTHORS");

fn get_month(month_index: u32) -> &'static str {
    match month_index {
        0 => "January",
        1 => "February",
        2 => "March",
        3 => "April",
        4 => "May",
        5 => "June",
        6 => "July",
        7 => "August",
        8 => "September",
        9 => "October",
        10 => "November",
        11 => "December",
        _ => "Unknown",
    }
}

/// Keeps the tab title and social titles in step with client-side
/// navigation. The prerendered `<head>` already has them for the first load.
fn update_head(title: Option<&IString>) {
    let Some(document) = window().and_then(|window| window.document()) else {
        return;
    };
    let title = site::document_title(title.map(IString::as_str));
    document.set_title(&title);
    for selector in [
        "meta[property=\"og:title\"]",
        "meta[name=\"twitter:title\"]",
    ] {
        if let Ok(Some(meta)) = document.query_selector(selector) {
            let _ = meta.set_attribute("content", &title);
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub children: Children,
    #[prop_or_default]
    pub title: Option<IString>,
}

#[function_component(Layout)]
pub fn layout(props: &Props) -> Html {
    let current_date = chrono::Utc::now();
    let Props { title, children } = props;
    use_effect_with(title.clone(), |title| update_head(title.as_ref()));
    html! {
        <>
            <Header />
            <main class={classes!("container")}>{ children.clone() }</main>
            <footer>
                <div class={classes!("container")}>
                    <span>
                        { format!( "© {}, {} {} - ", get_month(current_date.month0()), current_date.year(), AUTHORS) }
                        <a rel="license" href="http://creativecommons.org/licenses/by/4.0/">
                            { " CC BY 4.0" }
                        </a>
                    </span>
                </div>
            </footer>
        </>
    }
}
