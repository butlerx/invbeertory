use crate::{app::Route, storage::Stock};
use implicit_clone::unsync::IString;
use web_sys::HtmlInputElement;
use yew::{
    classes, function_component, html, use_state, Callback, Html, InputEvent, Properties,
    TargetCast,
};
use yew_router::prelude::Link;

const MAX_SEARCH_RESULTS: usize = 25;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub stock: Stock,
}

#[function_component(Search)]
pub fn search(props: &Props) -> Html {
    let Props { stock } = props;
    let query = use_state(IString::default);
    let beers = use_state(Vec::<usize>::new);
    let total_results = use_state(|| 0_usize);
    let oninput = {
        let query = query.clone();
        let results = beers.clone();
        let total_results = total_results.clone();
        let stock = stock.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            let query_value = input.value();
            query.set(IString::from(query_value.clone()));
            let (search_results, total) = stock.search(&query_value, MAX_SEARCH_RESULTS);
            results.set(search_results);
            total_results.set(total);
        })
    };

    html! {
        <div>
            <input
                type="search"
                name="search"
                aria-label="Search beers"
                placeholder="Search beers, breweries, styles, or ingredients"
                class="search-box"
                oninput={oninput}
            />
            if !query.is_empty() {
                <p role="status" aria-live="polite">
                    { if *total_results > beers.len() {
                        format!("Showing the first {} of {} results", beers.len(), *total_results)
                    } else {
                        format!("{} results", *total_results)
                    } }
                </p>
            }
            <ul
                class="search-results"
            >
                { for beers.iter().filter_map(|index| stock.beers.get(*index).map(|beer| html! {
                    <li class="search-result">
                        <Link<Route> to={Route::Beer{
                            brewery: beer.brewery.to_lowercase().replace(' ', "_").into(),
                            year: beer.year,
                            name: beer.name.to_lowercase().replace(' ', "_").into(),
                        }} classes={classes!("search-result-link")}>
                            <span class="search-result-name">{ beer.name.to_string() }</span>
                            <span class="search-result-brewery">{ format!("{} - {}", beer.brewery, beer.year) }</span>
                            <span class="search-result-facts">
                                <span>{ beer.style.to_string() }</span>
                                <span>{ format!("{}% ABV", beer.abv) }</span>
                                if let Some(ibu) = beer.ibu {
                                    <span>{ format!("{ibu} IBU") }</span>
                                }
                                <span>{ if beer.stock > 0 { "In stock" } else { "Finished" } }</span>
                            </span>
                        </Link<Route>>
                    </li>
                })) }
            </ul>
        </div>
    }
}
