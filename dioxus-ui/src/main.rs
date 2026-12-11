#![allow(non_snake_case)]

use dioxus::prelude::*;
use wasm_bindgen::JsCast;

mod legacy;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_effect(move || {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        if document
            .get_element_by_id("bunt-legacy-controller")
            .is_some()
        {
            return;
        }

        let Ok(script) = document.create_element("script") else {
            return;
        };
        let Ok(script) = script.dyn_into::<web_sys::HtmlScriptElement>() else {
            return;
        };
        script.set_id("bunt-legacy-controller");
        script.set_src("/legacy/app.js");
        script.set_async(false);
        if let Some(body) = document.body() {
            let _ = body.append_child(&script);
        }
    });

    rsx! {
        {legacy::app_markup()}
    }
}
