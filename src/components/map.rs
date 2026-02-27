use dioxus::prelude::*;

const DEV_MAP: Asset = asset!("/assets/devMap.jpg");

#[component]
pub fn Map() -> Element {
    let mut scale = use_signal(|| 1.0);
    let mut translate_x = use_signal(|| 0.0);
    let mut translate_y = use_signal(|| 0.0);

    let mut is_dragging = use_signal(|| false);
    let mut last_x = use_signal(|| 0.0);
    let mut last_y = use_signal(|| 0.0);

    let onpointerdown = move |e: Event<PointerData>| {
        let coords = e.client_coordinates();
        *last_x.write() = coords.x;
        *last_y.write() = coords.y;
        *is_dragging.write() = true;
    };

    let onpointermove = move |e: Event<PointerData>| {
        if !*is_dragging.read() {
            return;
        }

        let coords = e.client_coordinates();
        let dx = coords.x - *last_x.read();
        let dy = coords.y - *last_y.read();

        *translate_x.write() += dx;
        *translate_y.write() += dy;

        *last_x.write() = coords.x;
        *last_y.write() = coords.y;
    };

    let onpointerup = move |_e: Event<PointerData>| {
        *is_dragging.write() = false;
    };

    let onwheel = move |e: Event<WheelData>| {
        e.prevent_default();

        let delta = e.delta();
        let delta_vector = delta.strip_units();
        let delta_y = delta_vector.y;

        let zoom: f64 = if delta_y > 0.0 { 0.95 } else { 1.05 };
        let current = *scale.read();
        let new_scale = (current * zoom).clamp(0.1, 10.0);

        *scale.write() = new_scale;
    };

    rsx! {
        div {
            width: "100vw",
            height: "100vh",
            overflow: "hidden",
            cursor: if *is_dragging.read() { "grabbing" } else { "grab" },

            onpointerdown,
            onpointermove,
            onpointerup,
            onwheel,

            img {
                src: DEV_MAP,
                alt: "Map",
                style: "
                    position: absolute;
                    left: 50%;
                    top: 50%;
                    transform: translate(calc(-50% + {translate_x}px), calc(-50% + {translate_y}px)) scale({scale});
                    transform-origin: center center;
                    max-width: 100vw;
                    max-height: 100vh;
                    object-fit: contain;
                    pointer-events: none;
                    user-select: none;
                ",
            }
        }
    }
}
