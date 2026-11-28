use crate::{
    formatting,
    pages::{Beer, Graphs, History, Home, NotFound, Stock},
    storage,
};
use implicit_clone::unsync::IString;
use std::cell::RefCell;
use yew::prelude::*;
use yew_router::{
    history::{AnyHistory, History as _, MemoryHistory},
    prelude::*,
};

thread_local! {
    static INVENTORY: RefCell<Option<Result<storage::Stock, String>>> = const { RefCell::new(None) };
}

#[derive(Clone, Debug, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Home,
    #[at("/stock")]
    Stock,
    #[at("/history")]
    History,
    #[at("/graphs")]
    Graphs,
    #[at("/:brewery/:year/:name")]
    Beer {
        brewery: IString,
        year: i16,
        name: IString,
    },
    #[not_found]
    #[at("/404")]
    NotFound,
}

impl Route {
    /// The page for one beer: lowercased, spaces as underscores.
    pub fn beer(beer: &storage::Beer) -> Self {
        Self::Beer {
            brewery: formatting::slug(&beer.brewery).into(),
            year: beer.year,
            name: formatting::slug(&beer.name).into(),
        }
    }
}

fn switch(routes: Route, stock: &storage::Stock) -> Html {
    match routes {
        Route::Home => html! { <Home stock={stock.clone()} /> },
        Route::Stock => html! { <Stock stock={stock.clone()} /> },
        Route::History => html! { <History stock={stock.clone()} /> },
        Route::Graphs => html! { <Graphs stock={stock.clone()} /> },
        // The router only knows the URL is beer-shaped; a URL that names no
        // beer gets the same 404 page as any other unknown path.
        Route::Beer {
            brewery,
            year,
            name,
        } => match stock.clone().find_beer(&brewery, year, &name) {
            Some(beer) => html! { <Beer stock={stock.clone()} beer={beer} /> },
            None => html! { <NotFound /> },
        },
        Route::NotFound => html! { <NotFound /> },
    }
}

#[function_component(Pages)]
fn pages() -> Html {
    let inventory = INVENTORY.with(|inventory| {
        let mut inventory = inventory.borrow_mut();
        inventory
            .get_or_insert_with(|| storage::Stock::load().map_err(|error| error.to_string()))
            .clone()
    });

    match inventory {
        Ok(stock) => html! {
            <Switch<Route> render={Callback::from(move |route| switch(route, &stock))} />
        },
        Err(error) => html! {
            <main role="alert">
                <h1>{ "Inventory unavailable" }</h1>
                <p>{ format!("The inventory data could not be loaded: {error}") }</p>
            </main>
        },
    }
}

/// The site in the browser, routed by the address bar.
#[function_component(App)]
pub fn app() -> Html {
    html! {
        <BrowserRouter>
            <Pages />
        </BrowserRouter>
    }
}

#[derive(Properties, PartialEq, Eq)]
pub struct ServerAppProps {
    /// URL path to render, as produced by `Route::to_path`.
    pub path: AttrValue,
}

/// The site rendered for one path, for prerendering at build time.
#[function_component(ServerApp)]
pub fn server_app(props: &ServerAppProps) -> Html {
    let history = AnyHistory::from(MemoryHistory::new());
    history.push(props.path.as_str());
    html! {
        <Router history={history}>
            <Pages />
        </Router>
    }
}
