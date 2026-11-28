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
                type="text"
                name="search"
                aria-label="Search"
                placeholder="What beer you looking for?"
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
                    <li>
                        <Link<Route> to={Route::Beer{
                            brewery: beer.brewery.to_lowercase().replace(' ', "_").into(),
                            year: beer.year,
                            name: beer.name.to_lowercase().replace(' ', "_").into(),
                        }} classes={classes!("path")}>{beer.to_string()}</Link<Route>>
                    </li>
                })) }
            </ul>
        </div>
    }
}
