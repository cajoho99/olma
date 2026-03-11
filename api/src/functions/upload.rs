#[cfg(feature = "server")]
use dioxus::prelude::*;

#[cfg(feature = "server")]
#[post("/api/upload_map")]
pub async fn upload_map(image: String) -> Result<(), ServerFnError> {
    use std::io::Write;

    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .append(true)
        .create(true)
        .open("maps.txt")
        .unwrap();

    let _ = file.write_fmt(format_args!("{image}\n"));

    Ok(())
}
