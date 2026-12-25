use leptos::ev;
use leptos::prelude::*;

use crate::components::form_wrapper::FormWrapper;

#[component]
pub fn Modal(
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] on_close: Callback<()>,
    #[prop(into)] title: String,
    children: ChildrenFn,
) -> impl IntoView {
    let title_id = format!("modal-title-{}", title.replace(' ', "-"));
    let handle = window_event_listener(ev::keydown, move |ev: web_sys::KeyboardEvent| {
        if ev.key() == "Escape" && is_open.try_get_untracked().unwrap_or(false) {
            on_close.run(());
        }
    });
    on_cleanup(move || handle.remove());

    view! {
        <Show when=move || is_open.get()>
            {
                let content = children();
                view! {
                    <div
                        class="modal-overlay"
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby=title_id.clone()
                    >
                        <div class="modal-backdrop" on:click=move |_| on_close.run(())></div>
                        <div class="modal-dialog">
                            <FormWrapper
                                title=title.clone()
                                title_id=title_id.clone()
                                on_back=on_close
                                back_label="Close"
                            >
                                <div class="modal-text">{content}</div>
                            </FormWrapper>
                        </div>
                    </div>
                }
            }
        </Show>
    }
}
