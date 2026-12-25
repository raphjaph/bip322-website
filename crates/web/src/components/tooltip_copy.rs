use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen_futures::JsFuture;

#[component]
pub fn TooltipCopy(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] enabled: Signal<bool>,
    #[prop(into)] label: String,
    children: Children,
) -> impl IntoView {
    let (copied, set_copied) = signal(false);

    let on_click = move |_| {
        if !enabled.get_untracked() {
            return;
        }
        let text = value.get_untracked();
        if text.is_empty() {
            return;
        }
        let Some(win) = web_sys::window() else {
            return;
        };
        let clipboard = win.navigator().clipboard();
        let promise = clipboard.write_text(&text);
        spawn_local(async move {
            if JsFuture::from(promise).await.is_ok() {
                set_copied.set(true);
                set_timeout(
                    move || {
                        set_copied.set(false);
                    },
                    Duration::from_secs(2),
                );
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
            on:click=on_click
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
