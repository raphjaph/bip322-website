use bip322_core::{VerificationResult, VerificationStatus};
use leptos::ev::SubmitEvent;
use leptos::prelude::*;

use crate::app::VerifyRequest;
use crate::components::form_wrapper::FormWrapper;

#[component]
pub fn VerifyForm(#[prop(into)] prefill: Signal<Option<VerifyRequest>>) -> impl IntoView {
    let (is_visible, set_is_visible) = signal(false);
    let (address, set_address) = signal(String::new());
    let (message, set_message) = signal(String::new());
    let (signature, set_signature) = signal(String::new());
    let (result, set_result) = signal(Option::<VerificationResult>::None);

    Effect::new(move |_| {
        if let Some(req) = prefill.get() {
            let outcome =
                bip322_core::verify(req.address.trim(), &req.message, req.signature.trim());
            set_is_visible.set(true);
            set_address.set(req.address);
            set_message.set(req.message);
            set_signature.set(req.signature);
            set_result.set(Some(outcome));
        }
    });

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
        let outcome = bip322_core::verify(addr.trim(), &msg, sig.trim());
        set_result.set(Some(outcome));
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
                                            let is_non_strict = outcome
                                                .format
                                                .is_some_and(|fmt| !fmt.is_strict());
                                            let status_class = match outcome.status {
                                                VerificationStatus::Valid if is_non_strict => {
                                                    "common-component verification-input verification-input-inconclusive"
                                                }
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
                                            let detail_class = match outcome.status {
                                                VerificationStatus::Invalid => {
                                                    "common-component verification-detail verification-detail-error"
                                                }
                                                VerificationStatus::Inconclusive
                                                | VerificationStatus::Valid => {
                                                    "common-component verification-detail verification-detail-inconclusive"
                                                }
                                            };
                                            let status_text = match (outcome.status, outcome.format)
                                            {
                                                (VerificationStatus::Valid, Some(fmt)) => {
                                                    format!("valid ({})", fmt.as_str())
                                                }
                                                (status, _) => status.as_str().to_string(),
                                            };
                                            view! {
                                                <div class="result-stack">
                                                    <div
                                                        id="verification-result"
                                                        role="status"
                                                        aria-label="Verification result"
                                                        class=status_class
                                                    >
                                                        {status_text}
                                                    </div>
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
