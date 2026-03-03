use dioxus::prelude::*;

use views::{Browse, Home, MapView, Root, Upload};

mod components;

#[cfg(feature = "server")]
mod server;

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

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    #[cfg(feature = "server")]
    {
        dioxus::prelude::serve(|| async move {
            use dioxus::prelude::{dioxus_server::axum, DioxusRouterExt, ServeConfig};
            #[cfg(feature = "server")]
            {
                if let Err(e) = crate::server::db::init_db().await {
                    tracing::error!("Database initialisation failed: {e}");
                    std::process::exit(1);
                }
            }
            Ok(axum::Router::new().serve_dioxus_application(ServeConfig::new(), App))
        });
    }
    #[cfg(not(feature = "server"))]
    {
        dioxus::launch(App);
    }
}
#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        Router::<Route> {}
    }
}
