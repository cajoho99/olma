use dioxus::prelude::*;

#[component]
pub fn Upload() -> Element {
    rsx! {
        div {
            class: "max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 py-6 sm:py-12",
            div {
                class: "bg-white rounded-lg shadow-sm border border-gray-200",
                "Hello darkness"
            }
        }
    }
}
