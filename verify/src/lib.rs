use bip322::Verification;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerificationStatus {
    Valid,
    Inconclusive,
    Invalid,
}

#[wasm_bindgen]
pub struct VerificationResult {
    pub status: VerificationStatus,
    #[wasm_bindgen(getter_with_clone)]
    pub error: Option<String>,
}

fn format_error(err: &dyn std::error::Error) -> String {
    let mut msg = err.to_string();
    let mut source = err.source();
    while let Some(cause) = source {
        let cause_str = cause.to_string();
        if !msg.contains(&cause_str) {
            msg.push_str(": ");
            msg.push_str(&cause_str);
        }
        source = cause.source();
    }
    msg
}

#[wasm_bindgen]
pub fn verify(address: &str, message: &str, signature: &str) -> VerificationResult {
    match bip322::verify_simple_encoded(address, message, signature) {
        Verification::Valid { .. } => VerificationResult {
            status: VerificationStatus::Valid,
            error: None,
        },
        Verification::Inconclusive => VerificationResult {
            status: VerificationStatus::Inconclusive,
            error: None,
        },
        Verification::Invalid(err) => VerificationResult {
            status: VerificationStatus::Invalid,
            error: Some(format_error(&err)),
        },
    }
}
