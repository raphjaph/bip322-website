use bip322_core::{VerificationResult, VerificationStatus, VerifyFormat};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;

use crate::components::form_wrapper::FormWrapper;

#[component]
pub fn VerifyForm() -> impl IntoView {
    let (is_visible, set_is_visible) = signal(false);
    let (format, set_format) = signal(VerifyFormat::Simple);
    let (address, set_address) = signal(String::new());
    let (message, set_message) = signal(String::new());
    let (signature, set_signature) = signal(String::new());
    let (result, set_result) = signal(Option::<VerificationResult>::None);

    let reset = move || {
        set_address.set(String::new());
        set_message.set(String::new());
        set_signature.set(String::new());
        set_result.set(None);
    };

    let handle_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        // Trim accidental copy-paste whitespace on address & signature only;
        // message bytes are cryptographically significant and must never be trimmed.
        let addr = address.get_untracked();
        let msg = message.get_untracked();
        let sig = signature.get_untracked();
        let outcome =
            bip322_core::verify_with_format(format.get_untracked(), addr.trim(), &msg, sig.trim());
        set_result.set(Some(outcome));
    };

    let select_format = move |next: VerifyFormat| {
        set_format.set(next);
        set_result.set(None);
    };

    let has_result = Signal::derive(move || result.get().is_some());
    let show_back = Signal::derive(move || result.get().is_none());

    view! {
        {move || {
            if !is_visible.get() {
                view! {
                    <button
                        type="button"
                        class="button-large"
                        on:click=move |_| set_is_visible.set(true)
                    >
                        "verify"
                    </button>
                }
                .into_any()
            } else {
                view! {
                    <div class="panel-wrapper">
                        <div class="panel-surface">
                            <FormWrapper
                                title="verify message"
                                on_back=move |_| set_is_visible.set(false)
                                on_reset=move |_| reset()
                                show_back=show_back
                                show_reset=has_result
                            >
                                <form on:submit=handle_submit class="form-stack">
                                    <input
                                        type="text"
                                        id="address"
                                        class="common-component common-input"
                                        placeholder="address"
                                        aria-label="Bitcoin address"
                                        required=true
                                        prop:value=address
                                        on:input=move |ev| {
                                            set_address.set(event_target_value(&ev));
                                            set_result.set(None);
                                        }
                                    />

                                    <textarea
                                        id="message"
                                        class="common-component common-textarea two-lines"
                                        placeholder="message"
                                        aria-label="Message"
                                        required=true
                                        prop:value=message
                                        on:input=move |ev| {
                                            set_message.set(event_target_value(&ev));
                                            set_result.set(None);
                                        }
                                    ></textarea>

                                    <input
                                        type="text"
                                        id="signature"
                                        class="common-component common-input"
                                        placeholder="signature"
                                        aria-label="Signature"
                                        required=true
                                        prop:value=signature
                                        on:input=move |ev| {
                                            set_signature.set(event_target_value(&ev));
                                            set_result.set(None);
                                        }
                                    />

                                    <div
                                        class="format-toggle"
                                        role="radiogroup"
                                        aria-label="Verification format"
                                    >
                                        <button
                                            type="button"
                                            role="radio"
                                            aria-checked=move || {
                                                (format.get() == VerifyFormat::Simple).to_string()
                                            }
                                            class="common-component protocol-option"
                                            class:protocol-option-active=move || {
                                                format.get() == VerifyFormat::Simple
                                            }
                                            on:click=move |_| select_format(VerifyFormat::Simple)
                                        >
                                            "simple"
                                        </button>
                                        <button
                                            type="button"
                                            role="radio"
                                            aria-checked=move || {
                                                (format.get() == VerifyFormat::Full).to_string()
                                            }
                                            class="common-component protocol-option"
                                            class:protocol-option-active=move || {
                                                format.get() == VerifyFormat::Full
                                            }
                                            on:click=move |_| select_format(VerifyFormat::Full)
                                        >
                                            "full"
                                        </button>
                                        <button
                                            type="button"
                                            role="radio"
                                            aria-checked=move || {
                                                (format.get() == VerifyFormat::Legacy).to_string()
                                            }
                                            class="common-component protocol-option"
                                            class:protocol-option-active=move || {
                                                format.get() == VerifyFormat::Legacy
                                            }
                                            on:click=move |_| select_format(VerifyFormat::Legacy)
                                        >
                                            "legacy"
                                        </button>
                                    </div>

                                    {move || match result.get() {
                                        None => view! {
                                            <button
                                                type="submit"
                                                class="common-component button-default"
                                            >
                                                "verify"
                                            </button>
                                        }
                                        .into_any(),
                                        Some(outcome) => {
                                            let status_class = match outcome.status {
                                                VerificationStatus::Valid => {
                                                    "common-component verification-input verification-input-success"
                                                }
                                                VerificationStatus::Inconclusive => {
                                                    "common-component verification-input verification-input-inconclusive"
                                                }
                                                VerificationStatus::Invalid => {
                                                    "common-component verification-input verification-input-error"
                                                }
                                            };
                                            let detail_class =
                                                if outcome.status == VerificationStatus::Inconclusive
                                                {
                                                    "common-component verification-detail verification-detail-inconclusive"
                                                } else {
                                                    "common-component verification-detail verification-detail-error"
                                                };
                                            view! {
                                                <div class="result-stack">
                                                    <input
                                                        type="text"
                                                        id="verification-result"
                                                        aria-label="Verification result"
                                                        class=status_class
                                                        prop:value=outcome.status.as_str()
                                                        readonly=true
                                                    />
                                                    {outcome.detail.map(|detail| {
                                                        view! {
                                                            <div
                                                                id="verification-detail"
                                                                role="status"
                                                                class=detail_class
                                                            >
                                                                {detail}
                                                            </div>
                                                        }
                                                    })}
                                                </div>
                                            }
                                            .into_any()
                                        }
                                    }}
                                </form>
                            </FormWrapper>
                        </div>
                    </div>
                }
                .into_any()
            }
        }}
    }
}
