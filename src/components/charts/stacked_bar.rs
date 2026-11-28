use super::{bindings, colours};
use implicit_clone::{
    unsync::{IArray, IString},
    ImplicitClone,
};
use serde::{Deserialize, Serialize};
use web_sys::Element;
use yew::{html, Component, Context, Html, NodeRef, Properties};

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Data {
    pub labels: IArray<IString>,
    pub datasets: IArray<Dataset>,
}
impl ImplicitClone for Data {}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Dataset {
    pub data: IArray<i64>,
    pub label: IString,
}
impl ImplicitClone for Dataset {}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub data: Data,
    #[prop_or_default]
    pub x_label: Option<IString>,
    #[prop_or_default]
    pub y_label: Option<IString>,
    #[prop_or_default]
    pub title: Option<String>,
}

pub struct StackedBar {
    svg_ref: NodeRef,
}

impl Component for StackedBar {
    type Message = ();
    type Properties = Props;

    fn create(_ctx: &Context<Self>) -> Self {
        Self {
            svg_ref: NodeRef::default(),
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let data = &ctx.props().data;
        let colours = colours::generate_unique_colors(data.datasets.len());
        html! {
            <div class="chart-container chart-stacked-bar">
                <div class="chart-svg">
                    <svg ref={self.svg_ref.clone()} />
                </div>
                <ul class="chart-legend" aria-label="Chart legend">
                    { for data.datasets.iter().enumerate().map(|(index, dataset)| html! {
                        <li>
                            <span
                                class="chart-legend-swatch"
                                style={format!("background-color: {}", colours.get(index).map_or_default(ToString::to_string))}
                                aria-hidden="true"
                            />
                            <span>{ dataset.label.to_string() }</span>
                        </li>
                    }) }
                </ul>
            </div>
        }
    }

    fn rendered(&mut self, ctx: &Context<Self>, _first_render: bool) {
        let Props {
            title,
            x_label,
            y_label,
            data,
        } = &ctx.props();
        let chart_options = bindings::ChartOptions {
            title: title.clone(),
            x_label: x_label.clone(),
            y_label: y_label.clone(),
            data: data.clone(),
            options: bindings::Options {
                background_color: colours::default_background(),
                legend_position: None,
                show_legend: Some(false),
                y_tick_count: Some(10),
                inner_radius: None,
                data_colors: colours::generate_unique_colors(255),
            },
        };

        let svg_element = self
            .svg_ref
            .cast::<Element>()
            .expect("rendered() runs after view() attached the <svg>");
        let conf = serde_wasm_bindgen::to_value(&chart_options)
            .expect("chart options are plain strings, numbers and arrays");
        bindings::xkcd_stacked_bar(&svg_element, &conf);
    }
}
