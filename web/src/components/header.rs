use dioxus::prelude::*;
use dioxus_material_icons::MaterialIcon;

#[component]
pub fn Header() -> Element {
    rsx! {
        header { class: "bg-white shadow-sm border-b border-gray-200",
            div { class: "max-w-7xl mx-auto px-4 sm:px-6 lg:px-8",
                div { class: "flex justify-between items-center h-16",
                    title_header {}
                    // Should add a button to toggle grid or map view
                    // Should add a button to toggle admin or not admin
                }
            }
        }
    }
}

fn title_header() -> Element {
    rsx! {
      div { class: "flex items-center gap-2 sm:gap-3",
          div {
              class: "text-orange-600 flex justify-center",
              MaterialIcon{
                  name: "directions_run",
                  size: 32,
              }
          }
          h1 {
              class: "text-base sm:text-xl fond-semibold text-gray-900",
              span {
                  class: "hidden sm:inline",
                  "Orienteering Map Archive"
              }
              span {
                  class: "sm:hidden",
                  "OLMA"
              }
          }
      }
    }
}
