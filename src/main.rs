use dioxus::prelude::*;

use views::{Home, MapView, Root};

mod components;
mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Root)]
        #[route("/")]
        Home {},
        #[route("/map")]
        MapView {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        Router::<Route> {}
    }
}
