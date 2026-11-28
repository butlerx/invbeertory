use crate::{
    pages::{Beer, Graphs, History, Home, NotFound, Stock},
    storage,
};
use implicit_clone::unsync::IString;
use std::cell::RefCell;
use yew::prelude::*;
use yew_router::prelude::*;

thread_local! {
    static INVENTORY: RefCell<Option<Result<storage::Stock, String>>> = const { RefCell::new(None) };
}

#[derive(Clone, Routable, PartialEq)]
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

fn switch(routes: Route, stock: &storage::Stock) -> Html {
    match routes {
        Route::Home => html! { <Home stock={stock.clone()} /> },
        Route::Stock => html! { <Stock stock={stock.clone()} /> },
        Route::History => html! { <History stock={stock.clone()} /> },
        Route::Graphs => html! { <Graphs stock={stock.clone()} /> },
        Route::Beer {
            brewery,
            year,
            name,
        } => html! { <Beer stock={stock.clone()} brewery={brewery} year={year} name={name} /> },
        Route::NotFound => html! { <NotFound /> },
    }
}

#[function_component(App)]
pub fn app() -> Html {
    let inventory = INVENTORY.with(|inventory| {
        let mut inventory = inventory.borrow_mut();
        inventory
            .get_or_insert_with(|| storage::Stock::load().map_err(|error| error.to_string()))
            .clone()
    });

    match inventory {
        Ok(stock) => html! {
            <BrowserRouter>
                <Switch<Route> render={Callback::from(move |route| switch(route, &stock))} />
            </BrowserRouter>
        },
        Err(error) => html! {
            <main role="alert">
                <h1>{ "Inventory unavailable" }</h1>
                <p>{ format!("The inventory data could not be loaded: {error}") }</p>
            </main>
        },
    }
}
