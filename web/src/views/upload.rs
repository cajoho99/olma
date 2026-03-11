use dioxus::prelude::*;

#[cfg(feature = "server")]
use api::functions::upload::upload_map;

#[component]
pub fn Upload() -> Element {
    let mut message = use_signal(|| String::new());

    rsx! {
        div {
            class: "max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 py-6 sm:py-12",
            div {
                class: "bg-white rounded-lg shadow-sm border border-gray-200 p-6",
                h2 { class: "text-lg font-semibold mb-4", "Fullstack Test" }

                button {
                    class: "bg-blue-500 text-white px-4 py-2 rounded hover:bg-blue-600",
                    onclick: move |_| {
                        #[cfg(feature = "server")]
                        spawn(async move {
                            let result = upload_map("test_image".to_string()).await;
                            match result {
                                Ok(_) => *message.write() = "Success! Server function worked!".to_string(),
                                Err(e) => *message.write() = format!("Error: {e}"),
                            }
                        });
                        #[cfg(not(feature = "server"))]
                        {
                            *message.write() = "Server feature not enabled".to_string();
                        }
                    },
                    "Test Server Function"
                }

                if !message().is_empty() {
                    p { class: "mt-4 text-green-600", "{message}" }
                }
            }
        }
    }
}
