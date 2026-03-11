use dioxus::prelude::*;

use views::{Browse, Home, MapView, Root, Upload};

mod components;

mod views;

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Root)]
        #[route("/")]
        Home {},
        #[route("/browse")]
        Browse {},
        #[route("/map")]
        MapView {},
        #[route("/upload")]
        Upload {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");

fn main() {
    #[cfg(not(feature = "server"))]
    dioxus::launch(App);

    #[cfg(feature = "server")]
    dioxus::serve(|| async move {
        if let Err(e) = api::db::init_db().await {
            tracing::error!("Database initialisation failed: {e}");
            std::process::exit(1);
        }
        let router = dioxus::server::router(App);
        Ok(router)
    })
}
#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Stylesheet {
            href: asset!("/assets/tailwind.css")
        }

        Router::<Route> {}
    }
}
