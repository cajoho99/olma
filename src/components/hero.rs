use dioxus::prelude::*;

#[component]
pub fn Hero() -> Element {
    rsx! {
        div {
            id: "hero",
            h1 { "Orienteering Map Archive" }
            div { id: "links",
                a { href: "/map", "📚 Map View" }
            }
        }
    }
}
