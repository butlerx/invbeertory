use super::{bindings, colours};
use implicit_clone::{
    unsync::{IArray, IString},
    ImplicitClone,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use web_sys::Element;
use yew::{html, Component, Context, Html, NodeRef, Properties};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
struct Data {
    pub datasets: IArray<Dataset>,
    pub labels: IArray<IString>,
}
impl ImplicitClone for Data {}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
struct Dataset {
    pub data: IArray<i64>,
}
impl ImplicitClone for Dataset {}

fn ordered_entries(data: &HashMap<IString, i64>) -> Vec<(IString, i64)> {
    let mut entries: Vec<_> = data
        .iter()
        .map(|(label, value)| (label.clone(), *value))
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub data: HashMap<IString, i64>,
    #[prop_or_default]
    pub title: Option<String>,
}

pub struct Pie {
    svg_ref: NodeRef,
}

impl Component for Pie {
    type Message = ();
    type Properties = Props;

    fn create(_ctx: &Context<Self>) -> Self {
        Self {
            svg_ref: NodeRef::default(),
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let entries = ordered_entries(&ctx.props().data);
        let colours = colours::generate_unique_colors(entries.len());
        html! {
            <div class="chart-container chart-pie">
                { for ctx.props().title.as_ref().map(|title| html! {
                    <h3 class="chart-title">{ title }</h3>
                }) }
                <div class="chart-svg">
                    <svg ref={self.svg_ref.clone()} />
                </div>
                <ul class="chart-legend" aria-label="Chart legend">
                    { for entries.iter().enumerate().map(|(index, (label, value))| html! {
                        <li>
                            <span
                                class="chart-legend-swatch"
                                style={format!("background-color: {}", colours.get(index).map_or_default(ToString::to_string))}
                                aria-hidden="true"
                            />
                            <span>{ format!("{label} ({value})") }</span>
                        </li>
                    }) }
                </ul>
            </div>
        }
    }

    fn rendered(&mut self, ctx: &Context<Self>, _first_render: bool) {
        let Props { data, .. } = &ctx.props();
        let chart_options = bindings::ChartOptions {
            // Drawn as HTML in `view` so cropping the svg can't clip it.
            title: None,
            x_label: None,
            y_label: None,
            data: {
                let entries = ordered_entries(data);
                Data {
                    labels: entries.iter().map(|(label, _)| label.clone()).collect(),
                    datasets: vec![Dataset {
                        data: entries.iter().map(|(_, value)| *value).collect(),
                    }]
                    .into(),
                }
            },
            options: bindings::Options {
                background_color: colours::default_background(),
                legend_position: None,
                show_legend: Some(false),
                y_tick_count: None,
                inner_radius: Some(0.4),
                data_colors: colours::generate_unique_colors(255),
            },
        };

        let svg_element = self
            .svg_ref
            .cast::<Element>()
            .expect("rendered() runs after view() attached the <svg>");
        let conf = serde_wasm_bindgen::to_value(&chart_options)
            .expect("chart options are plain strings, numbers and arrays");
        bindings::xkcd_pie(&svg_element, &conf);
    }
}
