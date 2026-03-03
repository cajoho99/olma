use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Home() -> Element {
    rsx! {
        div {
            Link {
                to: Route::Browse {  },
                "Browse"
            }
            Link {
                to: Route::MapView {  },
                "Map Details"
            }
        }
    }
}
