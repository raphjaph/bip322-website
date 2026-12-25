use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

#[component]
pub fn TooltipCopy(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] enabled: Signal<bool>,
    #[prop(into)] label: String,
    children: Children,
) -> impl IntoView {
    let (copied, set_copied) = signal(false);
    let timer = StoredValue::new_local(Option::<TimeoutHandle>::None);

    on_cleanup(move || {
        timer.update_value(|slot| {
            if let Some(handle) = slot.take() {
                handle.clear();
            }
        });
    });

    let trigger_copy = move || {
        if !enabled.try_get_untracked().unwrap_or(false) {
            return;
        }
        let text = value.try_get_untracked().unwrap_or_default();
        if text.is_empty() {
            return;
        }
        let Some(win) = web_sys::window() else {
            return;
        };
        let clipboard = win.navigator().clipboard();
        let clipboard_js = JsValue::from(&clipboard);
        if clipboard_js.is_undefined() || clipboard_js.is_null() {
            return;
        }
        let promise = clipboard.write_text(&text);
        spawn_local(async move {
            if JsFuture::from(promise).await.is_ok() && !set_copied.is_disposed() {
                set_copied.set(true);
                timer.update_value(|slot| {
                    if let Some(prev) = slot.take() {
                        prev.clear();
                    }
                    if let Ok(handle) = set_timeout_with_handle(
                        move || {
                            let _ = set_copied.try_set(false);
                        },
                        Duration::from_secs(2),
                    ) {
                        *slot = Some(handle);
                    }
                });
            }
        });
    };

    let tooltip_text = Signal::derive(move || {
        if copied.get() {
            if label.is_empty() {
                "copied!".to_string()
            } else {
                format!("{label} copied!")
            }
        } else if label.is_empty() {
            "click to copy".to_string()
        } else {
            format!("copy {label}")
        }
    });

    view! {
        <div
            class="tooltip-wrapper"
            class:copy-clickable=move || enabled.get()
            class:tooltip-open=move || copied.get()
            role=move || enabled.get().then_some("button")
            tabindex=move || enabled.get().then_some(0)
            aria-label=move || enabled.get().then(|| tooltip_text.get())
            on:click=move |_| trigger_copy()
            on:keydown=move |ev: web_sys::KeyboardEvent| {
                if enabled.get_untracked() && (ev.key() == "Enter" || ev.key() == " ") {
                    ev.prevent_default();
                    trigger_copy();
                }
            }
        >
            <div class="tooltip-wrapper-inner" class:copy-enabled=move || enabled.get()>
                {children()}
            </div>
            <Show when=move || enabled.get()>
                <div class="tooltip-bubble" role="tooltip">
                    {tooltip_text}
                </div>
            </Show>
        </div>
    }
}
