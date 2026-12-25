//! Small browser helpers (cookies, downloads, file reading, clocks). Everything that
//! touches a browser API is gated on `wasm32`; natively the functions are inert.

/// Value of cookie `name` in a `document.cookie` string.
pub(crate) fn parse_cookie(cookies: &str, name: &str) -> Option<String> {
    cookies.split(';').find_map(|c| {
        let (k, v) = c.trim().split_once('=')?;
        (k == name && !v.is_empty()).then(|| v.to_owned())
    })
}

/// A cookie readable by scripts (not `HttpOnly`).
pub(crate) fn cookie(name: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let doc = web_sys::window()?
            .document()?
            .dyn_into::<web_sys::HtmlDocument>()
            .ok()?;
        parse_cookie(&doc.cookie().ok()?, name)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = name;
        None
    }
}

/// Milliseconds from a monotonic-enough clock (`Date.now()`).
pub(crate) fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}

/// Offers `text` as a file download.
pub(crate) fn download_text(filename: &str, mime: &str, text: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, JsValue};
        let run = || -> Result<(), JsValue> {
            let parts = js_sys::Array::of1(&JsValue::from_str(text));
            let opts = web_sys::BlobPropertyBag::new();
            opts.set_type(mime);
            let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts)?;
            let url = web_sys::Url::create_object_url_with_blob(&blob)?;
            let doc = web_sys::window()
                .and_then(|w| w.document())
                .ok_or_else(|| JsValue::from_str("no document"))?;
            let a: web_sys::HtmlAnchorElement = doc.create_element("a")?.dyn_into()?;
            a.set_href(&url);
            a.set_download(filename);
            a.click();
            web_sys::Url::revoke_object_url(&url)
        };
        let _ = run();
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (filename, mime, text);
}

/// Text of the first file chosen in an `<input type="file">`.
#[cfg(target_arch = "wasm32")]
pub(crate) async fn read_first_file(input: &web_sys::HtmlInputElement) -> Option<(String, String)> {
    let file = input.files()?.get(0)?;
    let text = wasm_bindgen_futures::JsFuture::from(file.text())
        .await
        .ok()?
        .as_string()?;
    Some((file.name(), text))
}

/// Moves keyboard focus to the element with `id` (dialogs, skip link).
pub(crate) fn focus_id(id: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        if let Some(el) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id(id))
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = el.focus();
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
}

/// Keeps Tab inside the dialog `id`: wraps from the last control to the first and
/// back. Returns whether it moved the focus (the caller then prevents the default).
pub(crate) fn wrap_tab(id: &str, backwards: bool) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        const CONTROLS: &str = "a[href], button:not(:disabled), input:not(:disabled), \
            select:not(:disabled), textarea:not(:disabled), summary, [tabindex='0']";
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return false;
        };
        let Some(panel) = doc.get_element_by_id(id) else {
            return false;
        };
        let Ok(list) = panel.query_selector_all(CONTROLS) else {
            return false;
        };
        let controls: Vec<web_sys::HtmlElement> = (0..list.length())
            .filter_map(|i| list.item(i)?.dyn_into().ok())
            .filter(|e: &web_sys::HtmlElement| e.offset_width() > 0)
            .collect();
        let (Some(first), Some(last)) = (controls.first(), controls.last()) else {
            return true;
        };
        let active = doc.active_element();
        let on = |e: &web_sys::Element| active.as_ref() == Some(e);
        let target = if backwards && (on(first) || on(&panel)) {
            last
        } else if !backwards && on(last) {
            first
        } else {
            return false;
        };
        let _ = target.focus();
        true
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, backwards);
        false
    }
}

/// Gives the focus back to the control that had it when the current reactive owner
/// (a dialog) goes away, unless something else took the focus meanwhile.
pub(crate) fn return_focus_on_cleanup() {
    #[cfg(target_arch = "wasm32")]
    {
        use leptos::prelude::*;
        use wasm_bindgen::JsCast;
        let active = || web_sys::window()?.document()?.active_element();
        let opener = StoredValue::new_local(
            active().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()),
        );
        on_cleanup(move || {
            let Some(opener) = opener.try_get_value().flatten() else {
                return;
            };
            request_animation_frame(move || {
                if active().is_none_or(|e| e.tag_name() == "BODY") {
                    let _ = opener.focus();
                }
            });
        });
    }
}

/// Copies `text` to the clipboard (the async Clipboard API, or a hidden text
/// area on plain HTTP where that API does not exist).
pub(crate) fn copy_text(text: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::{JsCast, JsValue};
        let Some(window) = web_sys::window() else {
            return;
        };
        let clipboard = js_sys::Reflect::get(&window.navigator(), &"clipboard".into())
            .ok()
            .filter(|c| !c.is_undefined() && !c.is_null());
        if let Some(c) = clipboard {
            if let Ok(f) = js_sys::Reflect::get(&c, &"writeText".into()) {
                if let Ok(f) = f.dyn_into::<js_sys::Function>() {
                    let _ = f.call1(&c, &JsValue::from_str(text));
                    return;
                }
            }
        }
        let Some(doc) = window.document() else {
            return;
        };
        let Some(ta) = doc
            .create_element("textarea")
            .ok()
            .and_then(|e| e.dyn_into::<web_sys::HtmlTextAreaElement>().ok())
        else {
            return;
        };
        ta.set_value(text);
        let _ = ta.set_attribute("style", "position:fixed;left:-9999px;top:0");
        if let Some(body) = doc.body() {
            let _ = body.append_child(&ta);
            ta.select();
            if let Ok(hd) = doc.clone().dyn_into::<web_sys::HtmlDocument>() {
                let _ = hd.exec_command("copy");
            }
            ta.remove();
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = text;
}

/// `ws://` / `wss://` URL of `path` on the current origin.
pub(crate) fn ws_url(path: &str) -> String {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(loc) = web_sys::window().map(|w| w.location()) {
            let proto = if loc.protocol().ok().as_deref() == Some("https:") {
                "wss"
            } else {
                "ws"
            };
            if let Ok(host) = loc.host() {
                return format!("{proto}://{host}{path}");
            }
        }
    }
    format!("ws://127.0.0.1:8080{path}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cookies() {
        let c = "theme=dark; wpg_csrf=abc123; other=1";
        assert_eq!(parse_cookie(c, "wpg_csrf").as_deref(), Some("abc123"));
        assert_eq!(parse_cookie(c, "missing"), None);
        assert_eq!(parse_cookie("wpg_csrf=", "wpg_csrf"), None);
        assert_eq!(parse_cookie("", "x"), None);
        assert_eq!(ws_url("/api/ws"), "ws://127.0.0.1:8080/api/ws");
    }
}
