use leptos::ev;
use leptos::prelude::*;

use crate::icons::ChevronLeftIcon;

#[component]
pub fn Modal(
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] on_close: Callback<()>,
    #[prop(into)] title: String,
    children: ChildrenFn,
) -> impl IntoView {
    let handle = window_event_listener(ev::keydown, move |ev: web_sys::KeyboardEvent| {
        if ev.key() == "Escape" && is_open.get() {
            on_close.run(());
        }
    });
    on_cleanup(move || handle.remove());

    view! {
        <Show when=move || is_open.get()>
            <div class="modal-overlay" role="dialog" aria-modal="true">
                <div class="modal-backdrop" on:click=move |_| on_close.run(())></div>
                <div class="modal-dialog">
                    <div class="card">
                        <div class="card-header">
                            <div class="card-header-inner">
                                <button
                                    type="button"
                                    class="button-control"
                                    aria-label="Close"
                                    on:click=move |_| on_close.run(())
                                >
                                    <ChevronLeftIcon />
                                </button>
                                <h2 class="card-title">{title.clone()}</h2>
                            </div>
                        </div>
                        <div class="card-content">
                            <div class="modal-text">{children()}</div>
                        </div>
                    </div>
                </div>
            </div>
        </Show>
    }
}
