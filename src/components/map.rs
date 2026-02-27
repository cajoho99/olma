use dioxus::prelude::*;

const DEV_MAP: Asset = asset!("/assets/devMap.jpg");

#[component]
pub fn Map() -> Element {
    rsx! {
        // We can create elements inside the rsx macro with the element name followed by a block of attributes and children.
        div {
            img {
                src: DEV_MAP,
                alt: "Map image"
            }
        }
    }
}
