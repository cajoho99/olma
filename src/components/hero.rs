use dioxus::prelude::*;

const HEADER_SVG: Asset = asset!("/assets/header.svg");

#[component]
pub fn Hero() -> Element {
    rsx! {
        // We can create elements inside the rsx macro with the element name followed by a block of attributes and children.
        div {
            // Attributes should be defined in the element before any children
            id: "hero",
            // After all attributes are defined, we can define child elements and components
            h1 { "Orienteering Map Archive" }
            div { id: "links",
                // The RSX macro also supports text nodes surrounded by quotes
                a { href: "/archive", "📚 Archive" }
            }
        }
    }
}
