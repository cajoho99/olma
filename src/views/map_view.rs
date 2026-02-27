use dioxus::prelude::*;

use crate::components::Map;

#[component]
pub fn MapView() -> Element {
    rsx! {
        Map {  }
    }
}
