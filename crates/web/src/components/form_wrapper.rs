use leptos::prelude::*;

use crate::icons::{ChevronLeftIcon, RotateCcwIcon};

#[component]
pub fn FormWrapper(
    #[prop(into)] title: String,
    #[prop(optional, into)] on_back: Option<Callback<()>>,
    #[prop(optional, into)] on_reset: Option<Callback<()>>,
    #[prop(into, default = Signal::derive(|| true))] show_back: Signal<bool>,
    #[prop(into, default = Signal::derive(|| false))] show_reset: Signal<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="card">
            <div class="card-header">
                <div class="card-header-inner">
                    {move || {
                        if show_reset.get() {
                            if let Some(reset_cb) = on_reset {
                                return view! {
                                    <button
                                        type="button"
                                        class="button-control"
                                        aria-label="Reset"
                                        on:click=move |_| reset_cb.run(())
                                    >
                                        <RotateCcwIcon />
                                    </button>
                                }
                                .into_any();
                            }
                        }
                        if show_back.get() {
                            if let Some(back_cb) = on_back {
                                return view! {
                                    <button
                                        type="button"
                                        class="button-control"
                                        aria-label="Back"
                                        on:click=move |_| back_cb.run(())
                                    >
                                        <ChevronLeftIcon />
                                    </button>
                                }
                                .into_any();
                            }
                        }
                        ().into_any()
                    }}
                    <h2 class="card-title">{title}</h2>
                </div>
            </div>
            <div class="card-content">{children()}</div>
        </div>
    }
}
