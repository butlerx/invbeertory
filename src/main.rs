use invbeertory::App;
use web_sys::Element;

fn main() {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .expect("no document");
    let root = document
        .get_element_by_id("app")
        .expect("index.html needs a <div id=\"app\">");
    let renderer = yew::Renderer::<App>::with_root(root.clone());

    #[cfg(feature = "hydration")]
    if prerendered_for_this_page(&root) {
        renderer.hydrate();
        return;
    }

    // Dev server, or a URL the prerenderer never saw (e.g. a 404 page served
    // for an unknown path): render from scratch.
    root.set_inner_html("");
    renderer.render();
}

/// The prerenderer stamps `data-path` on the root. Only hydrate when it
/// matches the current URL, otherwise Yew would try to adopt markup for a
/// different route.
#[cfg_attr(not(feature = "hydration"), allow(dead_code))]
fn prerendered_for_this_page(root: &Element) -> bool {
    let Some(rendered) = root.get_attribute("data-path") else {
        return false;
    };
    let Some(current) = web_sys::window().and_then(|window| window.location().pathname().ok())
    else {
        return false;
    };
    let decode = |path: &str| {
        js_sys::decode_uri_component(path)
            .ok()
            .and_then(|path| path.as_string())
    };
    decode(&rendered).is_some() && decode(&rendered) == decode(&current)
}
