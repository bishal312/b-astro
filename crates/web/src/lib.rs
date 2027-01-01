//! Web application crate for B-astro.

#![cfg(target_family = "wasm")]

use std::borrow::Cow;
use wasm_bindgen::prelude::*;

/// The browser gives GPUI no fonts, so we ship one.
const FONT: &[u8] = include_bytes!("../assets/IBMPlexSans-Regular.ttf");

#[wasm_bindgen(start)]
pub fn run() {
    gpui_kit::platform::web_init();
    let app = gpui_kit::platform::single_threaded_web().run_embedded(|cx| {
        cx.text_system()
            .add_fonts(vec![Cow::Borrowed(FONT)])
            .expect("font should load");
        b_astro_ui::start(cx);
    });
    // Keep the app alive while the page is open.
    std::mem::forget(app);
}
