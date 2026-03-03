use crate::{components::Header, Route};
use dioxus::prelude::*;
use dioxus_material_icons::MaterialIconStylesheet;

#[component]
pub fn Root() -> Element {
    rsx! {
            MaterialIconStylesheet {},
            Header {}

            main {
                Outlet::<Route> {}
        }
    }
}
