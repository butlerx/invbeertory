use crate::{
    app::Route,
    components::{Deck, Layout},
    formatting::{self, brewer, style},
    storage,
};
use yew::{classes, function_component, html, Html, Properties};
use yew_router::prelude::Link;

#[derive(Properties, PartialEq)]
pub struct Props {
    pub stock: storage::Stock,
    /// Looked up by the router, which shows the 404 page when there is none.
    pub beer: storage::Beer,
}

#[function_component(Beer)]
pub fn beer(props: &Props) -> Html {
    let Props { stock, beer } = props;
    let similar = stock
        .beers
        .iter()
        .filter(|other| {
            other.style == beer.style
                && (other.name != beer.name
                    || other.brewery != beer.brewery
                    || other.year != beer.year)
        })
        .take(4)
        .collect::<Vec<_>>();
    html! {
        <Layout title={beer.name.clone()}>
            <Deck>
                <article class="beer-page">
                    <header class="beer-heading">
                        <p class="beer-eyebrow">{ format!("{} - {}", beer.brewery, beer.year) }</p>
                        <h1>{ beer.name.to_string() }</h1>
                        <p class="beer-subtitle">{ style::format(beer) }</p>
                    </header>
                    <section class="beer-stats" aria-label="Beer statistics">
                        <div class="beer-stat">
                            <span>{ "Alcohol" }</span>
                            <strong>{ format!("{}% ABV", beer.abv) }</strong>
                        </div>
                        if let Some(ibu) = beer.ibu {
                            <div class="beer-stat">
                                <span>{ "Bitterness" }</span>
                                <strong>{ format!("{ibu} IBU") }</strong>
                            </div>
                        }
                        <div
                            class="beer-stat"
                        >
                            <span>{ "Container" }</span>
                            <strong>{ format!("{} ml", beer.size) }</strong>
                        </div>
                        <div class="beer-stat">
                            <span>{ "Cellar" }</span>
                            <strong>
                                { if beer.stock > 0 { format!("{} in stock", beer.stock) } else { "Finished".to_string() } }
                            </strong>
                        </div>
                    </section>
                    <section class="beer-section">
                        <h2>{ "About this beer" }</h2>
                        <p>
                            { format!("{} is {} {} from {}.", beer.name, formatting::article(&style::format(beer)), style::format(beer), brewer::format(beer)) }
                        </p>
                        <dl class="beer-profile">
                            <dt>{ "Brewery" }</dt>
                            <dd>{ brewer::format(beer) }</dd>
                            <dt>{ "Brewed with" }</dt>
                            <dd>
                                { beer.brewed_with.as_ref().map_or_else(|| "Not listed".to_string(), ToString::to_string) }
                            </dd>
                            <dt>{ "Collaboration" }</dt>
                            <dd>
                                { beer.collaborators.as_ref().map_or_else(|| "Solo brew".to_string(), ToString::to_string) }
                            </dd>
                            <dt>{ "Barrel aging" }</dt>
                            <dd>
                                { if beer.barrel_aged {
                                                beer.barrel_type.as_ref().map_or_else(|| "Barrel aged".to_string(), |kind| format!("Aged in {kind}"))
                                            } else {
                                                "Not barrel aged".to_string()
                                            } }
                            </dd>
                            <dt>{ "Tasting" }</dt>
                            <dd>{ if beer.drunk { "Tried" } else { "Not tried yet" } }</dd>
                            <dt>{ "Purchased" }</dt>
                            <dd>{ beer.purchased }</dd>
                        </dl>
                    </section>
                    if !similar.is_empty() {
                        <section class="beer-section">
                            <h2>{ "More in this style" }</h2>
                            <ul class="related-beers">
                                { for similar.iter().map(|other| html! {
                                                <li>
                                                    <Link<Route> to={Route::beer(other)} classes={classes!("related-beer-link")}>
                                                        <strong>{ other.name.to_string() }</strong>
                                                        <span>{ format!("{} - {}", other.brewery, other.year) }</span>
                                                    </Link<Route>>
                                                </li>
                                            }) }
                            </ul>
                        </section>
                    }
                </article>
            </Deck>
        </Layout>
    }
}
