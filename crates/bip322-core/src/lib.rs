use std::str::FromStr;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use bip322::{LockParams, Verification};
use bitcoin::consensus;
use bitcoin::script::{Builder, PushBytes};
use bitcoin::{Address, PublicKey, ScriptBuf, Transaction, Witness};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyFormat {
    Simple,
    Full,
    Legacy,
}

impl VerifyFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Simple => "simple",
            Self::Full => "full",
            Self::Legacy => "legacy",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerificationStatus {
    Valid,
    Inconclusive,
    Invalid,
}

impl VerificationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Inconclusive => "inconclusive",
            Self::Invalid => "invalid",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationResult {
    pub status: VerificationStatus,
    pub format: Option<VerifyFormat>,
    pub detail: Option<String>,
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

fn map_verification(format: VerifyFormat, v: Verification) -> VerificationResult {
    match v {
        Verification::Valid { .. } => VerificationResult {
            status: VerificationStatus::Valid,
            format: Some(format),
            detail: None,
        },
        Verification::Inconclusive => VerificationResult {
            status: VerificationStatus::Inconclusive,
            format: Some(format),
            detail: Some(
                "Validator could not establish full consensus validity; proof is neither accepted nor rejected."
                    .to_string(),
            ),
        },
        Verification::Invalid(err) => VerificationResult {
            status: VerificationStatus::Invalid,
            format: Some(format),
            detail: Some(format_error(&err)),
        },
    }
}

/// Pre-decode Base64 size cap for format auto-detection (comfortably above a
/// max-weight 400 KB BIP-322 Full transaction encoded in Base64).
const MAX_DETECT_ENCODED_LEN: usize = 600_000;

/// Pre-decode Base64 size cap for a 2-item P2SH-P2WPKH witness (~107 raw bytes / ~144 Base64 chars).
const MAX_P2SH_SIMPLE_ENCODED_LEN: usize = 256;

fn is_native_segwit_address(address: &str) -> bool {
    Address::from_str(address)
        .map(|a| a.assume_checked().script_pubkey().is_witness_program())
        .unwrap_or(false)
}

/// Detects the BIP-322 format (`simple`, `full`, or `legacy`) from the address and encoded signature.
pub fn detect_format(address: &str, signature: &str) -> VerifyFormat {
    if signature.starts_with(bip322::SIMPLE_SIGNATURE_PREFIX) {
        return VerifyFormat::Simple;
    }
    if signature.starts_with(bip322::FULL_SIGNATURE_PREFIX) {
        return VerifyFormat::Full;
    }

    if signature.len() <= MAX_DETECT_ENCODED_LEN {
        if let Ok(raw) = STANDARD.decode(signature) {
            if raw.len() == 65 {
                if is_native_segwit_address(address)
                    && consensus::deserialize::<Witness>(&raw).is_ok()
                {
                    return VerifyFormat::Simple;
                }
                return VerifyFormat::Legacy;
            }
            if consensus::deserialize::<Transaction>(&raw).is_ok() {
                return VerifyFormat::Full;
            }
        }
    }

    VerifyFormat::Simple
}

/// Auto-detects the BIP-322 format (`simple`, `full`, or `legacy`) and verifies the proof.
pub fn verify(address: &str, message: &str, signature: &str) -> VerificationResult {
    let format = detect_format(address, signature);
    verify_with_format(format, address, message, signature)
}

pub fn verify_with_format(
    format: VerifyFormat,
    address: &str,
    message: &str,
    signature: &str,
) -> VerificationResult {
    match format {
        VerifyFormat::Simple => map_verification(
            VerifyFormat::Simple,
            bip322::verify_simple_encoded(address, message, signature),
        ),
        VerifyFormat::Full => map_verification(
            VerifyFormat::Full,
            bip322::verify_full_encoded(address, message, signature),
        ),
        VerifyFormat::Legacy => match bip322::verify_legacy_encoded(address, message, signature) {
            Ok(()) => VerificationResult {
                status: VerificationStatus::Valid,
                format: Some(VerifyFormat::Legacy),
                detail: None,
            },
            Err(err) => VerificationResult {
                status: VerificationStatus::Invalid,
                format: Some(VerifyFormat::Legacy),
                detail: Some(format_error(&err)),
            },
        },
    }
}

/// Upgrades a non-standard P2SH-P2WPKH BIP-322 simple witness (such as emitted by Xverse)
/// into a spec-compliant BIP-322 Full `to_sign` transaction (Base64-encoded).
///
/// Returns `Some(full_base64)` only if `address` is P2SH, `signature` decodes as a 2-item
/// witness `[ecdsa_sig, compressed_pubkey]` matching `address`, and the reconstructed Full
/// transaction passes `bip322::verify_full`. Otherwise returns `None`.
pub fn upgrade_p2sh_simple_to_full(
    address: &str,
    message: &str,
    signature: &str,
) -> Option<String> {
    if signature.len() > MAX_P2SH_SIMPLE_ENCODED_LEN {
        return None;
    }

    let parsed_addr = Address::from_str(address).ok()?.assume_checked();
    if !parsed_addr.script_pubkey().is_p2sh() {
        return None;
    }

    // Already a valid BIP-322 Full signature; leave untouched.
    if matches!(
        bip322::verify_full_encoded(address, message, signature),
        Verification::Valid { .. }
    ) {
        return None;
    }

    let raw = STANDARD.decode(signature).ok()?;
    let witness: Witness = consensus::deserialize(&raw).ok()?;
    if witness.len() != 2 {
        return None;
    }

    let pubkey = PublicKey::from_slice(&witness[1]).ok()?;
    let wpk_hash = pubkey.wpubkey_hash().ok()?;
    let redeem_script = ScriptBuf::new_p2wpkh(&wpk_hash);
    if parsed_addr.script_pubkey() != ScriptBuf::new_p2sh(&redeem_script.script_hash()) {
        return None;
    }

    let to_spend = bip322::create_to_spend(&parsed_addr, message);
    let mut to_sign = bip322::create_to_sign(&to_spend, Some(witness), LockParams::default())
        .ok()?
        .extract_tx()
        .ok()?;
    let redeem_bytes: &PushBytes = redeem_script.as_bytes().try_into().ok()?;
    to_sign.input[0].script_sig = Builder::new().push_slice(redeem_bytes).into_script();

    if !matches!(
        bip322::verify_full(&parsed_addr, message, to_sign.clone()),
        Verification::Valid { .. }
    ) {
        return None;
    }

    Some(STANDARD.encode(consensus::serialize(&to_sign)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_simple_vectors() {
        let cases = [
            (
                "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
                "2V6TUTMSH4VQ3Z7WZWKYD7DFNH",
                "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
            ),
            (
                "bc1pcquvhrqv0q68t4m0hfq6tpn006qrskyc7yrqnp2uyrf2emg3wynsdjyk38",
                "PURVOQ544B6HUATVBJZN5EZJUU",
                "AUB6B2Rbupzua8LTQIF06516wzl+cwKy1be8RgoiW0riyXdKwe6GTz/5Hnb37m67pJwIKCh+D5jDueG6KpvYpmu8",
            ),
            (
                "bc1qw6g0rgrpuxvj4edkwtvzpmt3c5m08mhp8nuk3mrk4erufvlczp5ssdscjd",
                "G7ZTXXOVJFHGDD6XYJAGBAMT5A",
                "BABIMEUCIQCKl1f9Cj26k0fFWE48+O4ibhYJYPytbDZWJRaaG9BybwIgCbk+3BViWkpuu2RI+41dwtlQ/m/01G860pTFCzDFfokBSDBFAiEA0O77DJsaM7IO+Ht06sp3umzXB64CNNOwf2isZuPfdmwCIGlggOwRSkXsqlPhE1gMdd5hf7ycL33Orfrr4v/XnMGSAUdSIQNsu/OwZurHvJMoiJoSAmmCHLoqIc5Wblh+rek+7rhASCECgYVkUspeAxwRfM6v4GRBhN/gGxTfpPqZuOlBIYZxTJZSrg==",
            ),
        ];

        for (address, message, signature) in cases {
            let result = verify(address, message, signature);
            assert_eq!(result.status, VerificationStatus::Valid);
            assert_eq!(result.format, Some(VerifyFormat::Simple));
            assert_eq!(result.detail, None);
        }
    }

    #[test]
    fn upgrades_xverse_p2sh_witness_and_auto_detects_full() {
        let address = "3L1h99dovCEBpWR5WxYnnpjQbA2gqTmMdY";
        let message = "hello";
        let xverse_witness = "AkcwRAIgftxN+awUPJMnz+eYHTWjWbAU1f2wiEuKDUp3a3RfyXoCIFEq/kYZ4zHMzxZQ66Tpm2MCAQ6ium54Hu53LeaW/QNlASED40LL6vwbWvyDmQPWBXlvPfrioNoA9teQlW54HJ2IJrc=";

        let full = upgrade_p2sh_simple_to_full(address, message, xverse_witness)
            .expect("expected valid BIP-322 Full upgrade");

        let res = verify(address, message, &full);
        assert_eq!(res.status, VerificationStatus::Valid);
        assert_eq!(res.format, Some(VerifyFormat::Full));
        assert_eq!(res.detail, None);

        // Already-full signature returns None (not double-wrapped)
        assert_eq!(upgrade_p2sh_simple_to_full(address, message, &full), None);

        // Wrong message fails verification and returns None
        assert_eq!(
            upgrade_p2sh_simple_to_full(address, "wrong", xverse_witness),
            None
        );

        // Native segwit addresses are never upgraded
        assert_eq!(
            upgrade_p2sh_simple_to_full(
                "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
                "2V6TUTMSH4VQ3Z7WZWKYD7DFNH",
                "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
            ),
            None
        );
    }

    #[test]
    fn auto_detects_legacy_p2pkh_and_rejects_p2sh_legacy() {
        let wif = "L3VFeEujGtevx9w18HD1fhRbCH67Az2dpCymeRE1SoPK6XQtaN2k";
        let address = "14vV3aCHBeStb5bkenkNHbe2YAFinYdXgc";
        let message = "Hello World";
        let sig = bip322::sign_legacy_encoded(address, message, wif).unwrap();

        let valid = verify(address, message, &sig);
        assert_eq!(valid.status, VerificationStatus::Valid);
        assert_eq!(valid.format, Some(VerifyFormat::Legacy));
        assert_eq!(valid.detail, None);

        let wrong_msg = verify(address, "wrong", &sig);
        assert_eq!(wrong_msg.status, VerificationStatus::Invalid);
        assert_eq!(wrong_msg.format, Some(VerifyFormat::Legacy));
        assert!(wrong_msg.detail.is_some());

        let mut p2sh_bip137 = [0_u8; 65];
        p2sh_bip137[0] = 35;
        let p2sh = verify(
            "3L1h99dovCEBpWR5WxYnnpjQbA2gqTmMdY",
            "hello",
            &STANDARD.encode(p2sh_bip137),
        );
        assert_eq!(p2sh.status, VerificationStatus::Invalid);
        assert_eq!(p2sh.format, Some(VerifyFormat::Legacy));
        assert!(p2sh.detail.unwrap().contains("35"));
    }

    #[test]
    fn detects_prefixed_simple_and_full_signatures() {
        let simple_prefixed = format!(
            "{}AUB6B2Rbupzua8LTQIF06516wzl+cwKy1be8RgoiW0riyXdKwe6GTz/5Hnb37m67pJwIKCh+D5jDueG6KpvYpmu8",
            bip322::SIMPLE_SIGNATURE_PREFIX
        );
        let simple_res = verify(
            "bc1pcquvhrqv0q68t4m0hfq6tpn006qrskyc7yrqnp2uyrf2emg3wynsdjyk38",
            "PURVOQ544B6HUATVBJZN5EZJUU",
            &simple_prefixed,
        );
        assert_eq!(simple_res.status, VerificationStatus::Valid);
        assert_eq!(simple_res.format, Some(VerifyFormat::Simple));

        let full = upgrade_p2sh_simple_to_full(
            "3L1h99dovCEBpWR5WxYnnpjQbA2gqTmMdY",
            "hello",
            "AkcwRAIgftxN+awUPJMnz+eYHTWjWbAU1f2wiEuKDUp3a3RfyXoCIFEq/kYZ4zHMzxZQ66Tpm2MCAQ6ium54Hu53LeaW/QNlASED40LL6vwbWvyDmQPWBXlvPfrioNoA9teQlW54HJ2IJrc=",
        )
        .unwrap();
        let full_prefixed = format!("{}{}", bip322::FULL_SIGNATURE_PREFIX, full);
        let full_res = verify(
            "3L1h99dovCEBpWR5WxYnnpjQbA2gqTmMdY",
            "hello",
            &full_prefixed,
        );
        assert_eq!(full_res.status, VerificationStatus::Valid);
        assert_eq!(full_res.format, Some(VerifyFormat::Full));
    }

    #[test]
    fn sixty_five_byte_segwit_witness_is_not_misclassified_as_legacy() {
        // 1 witness item of 63 bytes => 1 + 1 + 63 = 65 bytes total.
        let mut witness = Witness::new();
        witness.push([0xab_u8; 63]);
        let encoded = STANDARD.encode(consensus::serialize(&witness));
        assert_eq!(STANDARD.decode(&encoded).unwrap().len(), 65);

        let res = verify("bc1zw508d6qejxtdg4y5r3zarvaryvaxxpcs", "hello", &encoded);
        assert_eq!(res.format, Some(VerifyFormat::Simple));
        assert_eq!(res.status, VerificationStatus::Inconclusive);
    }

    #[test]
    fn inconclusive_unknown_segwit_version() {
        let result = verify("bc1zw508d6qejxtdg4y5r3zarvaryvaxxpcs", "hello", "AQEA");
        assert_eq!(result.status, VerificationStatus::Inconclusive);
        assert!(result.detail.is_some());
    }

    #[test]
    fn invalid_reports_specific_errors() {
        let wrong_msg = verify(
            "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
            "wrong message",
            "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
        );
        assert_eq!(wrong_msg.status, VerificationStatus::Invalid);
        let msg = wrong_msg.detail.unwrap();
        assert!(msg.contains("Invalid signature"), "got: {msg}");

        let wrong_signer = verify(
            "bc1qgg6lpr05az2l5kz402ddz5ez7fdu25kgmd40lf",
            "2V6TUTMSH4VQ3Z7WZWKYD7DFNH",
            "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
        );
        assert_eq!(wrong_signer.status, VerificationStatus::Invalid);
        assert_eq!(
            wrong_signer.detail.as_deref(),
            Some("Public key does not match")
        );

        let p2pkh = verify("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", "hello", "AAAA");
        assert_eq!(p2pkh.status, VerificationStatus::Invalid);
        let msg = p2pkh.detail.unwrap();
        assert!(msg.contains("native segwit"), "got: {msg}");

        let bad_addr = verify("not-an-address", "hello", "AAAA");
        assert_eq!(bad_addr.status, VerificationStatus::Invalid);
        let msg = bad_addr.detail.unwrap();
        assert!(msg.contains("Failed to parse address"), "got: {msg}");
        assert!(msg.contains("base58"), "expected source cause, got: {msg}");

        let bad_b64 = verify("bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v", "hello", "!!!");
        assert_eq!(bad_b64.status, VerificationStatus::Invalid);
        let msg = bad_b64.detail.unwrap();
        assert!(msg.contains("Decode error for signature"), "got: {msg}");

        let empty_witness = verify(
            "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
            "hello",
            "AA==",
        );
        assert_eq!(empty_witness.status, VerificationStatus::Invalid);
        assert_eq!(empty_witness.detail.as_deref(), Some("Witness empty"));

        let empty_inputs = verify("", "", "");
        assert_eq!(empty_inputs.status, VerificationStatus::Invalid);
        assert!(empty_inputs.detail.is_some());

        // Whitespace in the message is cryptographically significant and must not be trimmed.
        let trailing_space_msg = verify(
            "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
            "2V6TUTMSH4VQ3Z7WZWKYD7DFNH ",
            "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
        );
        assert_eq!(trailing_space_msg.status, VerificationStatus::Invalid);
    }

    #[test]
    fn format_error_deduplicates_embedded_source() {
        #[derive(Debug)]
        struct Inner;
        impl std::fmt::Display for Inner {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("root cause")
            }
        }
        impl std::error::Error for Inner {}

        #[derive(Debug)]
        struct OuterEmbedded(Inner);
        impl std::fmt::Display for OuterEmbedded {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "outer failed: {}", self.0)
            }
        }
        impl std::error::Error for OuterEmbedded {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                Some(&self.0)
            }
        }

        assert_eq!(
            format_error(&OuterEmbedded(Inner)),
            "outer failed: root cause"
        );
    }
}
