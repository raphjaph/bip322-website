use std::str::FromStr;

use bip322::{Variant, Verification, VerifyReport};
use bitcoin::Address;

pub use bip322::compat::DetectedVariant;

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
    pub format: Option<DetectedVariant>,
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

fn valid_detail(variant: DetectedVariant, claimed_utxos: usize) -> Option<String> {
    match variant {
        DetectedVariant::Standard(Variant::ProofOfFunds) => {
            let noun = if claimed_utxos == 1 { "UTXO" } else { "UTXOs" };
            Some(format!(
                "Cryptographically valid proof of funds ({claimed_utxos} claimed {noun}); claimed UTXOs were not checked on-chain."
            ))
        }
        DetectedVariant::Standard(_) => None,
        DetectedVariant::P2shSimple => Some(
            "Verified using non-standard P2SH-P2WPKH witness compatibility (not strict BIP-322; e.g. Xverse)."
                .to_string(),
        ),
        DetectedVariant::Bip137P2shP2wpkh | DetectedVariant::Bip137P2wpkh => Some(
            "Verified using non-standard BIP-137 SegWit compatibility (not strict BIP-322; e.g. Sparrow, Trezor, Xverse)."
                .to_string(),
        ),
        _ => Some(
            "Verified using non-standard wallet compatibility (not strict BIP-322).".to_string(),
        ),
    }
}

fn map_report(report: VerifyReport<DetectedVariant>) -> VerificationResult {
    let variant = report.variant;
    match report.verification {
        Verification::Valid { .. } => VerificationResult {
            status: VerificationStatus::Valid,
            format: Some(variant),
            detail: valid_detail(variant, report.claimed_utxos.len()),
        },
        Verification::Inconclusive => VerificationResult {
            status: VerificationStatus::Inconclusive,
            format: Some(variant),
            detail: Some(
                "Validator could not establish full consensus validity; proof is neither accepted nor rejected."
                    .to_string(),
            ),
        },
        Verification::Invalid(err) => VerificationResult {
            status: VerificationStatus::Invalid,
            format: Some(variant),
            detail: Some(format_error(&err)),
        },
    }
}

/// Auto-detects the signature variant (`simple`, `full`, `pof`, `legacy`, or a
/// wallet compatibility format) and verifies it, attaching a detail note when a
/// non-strict compatibility path matched or when a proof of funds requires
/// on-chain UTXO verification.
pub fn verify(address: &str, message: &str, signature: &str) -> VerificationResult {
    let parsed_addr = match Address::from_str(address) {
        Ok(addr) => addr.assume_checked(),
        Err(err) => {
            return VerificationResult {
                status: VerificationStatus::Invalid,
                format: None,
                detail: Some(format!("Failed to parse address: {}", format_error(&err))),
            };
        }
    };

    map_report(bip322::compat::verify_detailed(
        &parsed_addr,
        message,
        signature,
    ))
}

/// Upgrades a non-standard P2SH-P2WPKH BIP-322 simple witness (such as emitted by Xverse)
/// into a spec-compliant BIP-322 Full `to_sign` transaction (Base64-encoded).
///
/// Returns `Some(full_base64)` only if `address` is P2SH, `signature` decodes as an
/// unprefixed 2-item witness `[ecdsa_sig, compressed_pubkey]` matching `address`, and
/// the reconstructed Full proof passes strict BIP-322 verification. Otherwise returns `None`.
pub fn upgrade_p2sh_simple_to_full(
    address: &str,
    message: &str,
    signature: &str,
) -> Option<String> {
    let parsed_addr = Address::from_str(address).ok()?.assume_checked();
    bip322::compat::upgrade_p2sh_simple_to_full(&parsed_addr, message, signature)
        .ok()
        .map(|proof| proof.to_unprefixed_base64())
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::{Network, PrivateKey};

    #[test]
    fn verifies_standard_simple_and_prefixed_vectors() {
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
                "bc1pcquvhrqv0q68t4m0hfq6tpn006qrskyc7yrqnp2uyrf2emg3wynsdjyk38",
                "PURVOQ544B6HUATVBJZN5EZJUU",
                "smpAUB6B2Rbupzua8LTQIF06516wzl+cwKy1be8RgoiW0riyXdKwe6GTz/5Hnb37m67pJwIKCh+D5jDueG6KpvYpmu8",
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
            assert_eq!(
                result.format,
                Some(DetectedVariant::Standard(Variant::Simple))
            );
            assert_eq!(result.detail, None);
        }
    }

    #[test]
    fn xverse_p2sh_compat_and_upgrade_to_strict_full() {
        let address = "3L1h99dovCEBpWR5WxYnnpjQbA2gqTmMdY";
        let message = "hello";
        let xverse_witness = "AkcwRAIgftxN+awUPJMnz+eYHTWjWbAU1f2wiEuKDUp3a3RfyXoCIFEq/kYZ4zHMzxZQ66Tpm2MCAQ6ium54Hu53LeaW/QNlASED40LL6vwbWvyDmQPWBXlvPfrioNoA9teQlW54HJ2IJrc=";

        // Unprefixed Xverse witness verifies via compat with a non-strict note.
        let direct = verify(address, message, xverse_witness);
        assert_eq!(direct.status, VerificationStatus::Valid);
        assert_eq!(direct.format, Some(DetectedVariant::P2shSimple));
        assert!(direct.detail.unwrap().contains("not strict BIP-322"));

        // Explicit `smp` prefix stays strict and rejects P2SH.
        let prefixed = format!("{}{xverse_witness}", bip322::SIMPLE_SIGNATURE_PREFIX);
        let strict_fail = verify(address, message, &prefixed);
        assert_eq!(strict_fail.status, VerificationStatus::Invalid);
        assert_eq!(
            strict_fail.format,
            Some(DetectedVariant::Standard(Variant::Simple))
        );

        // Upgrading yields a strict spec-compliant Full proof (both raw and `ful`-prefixed).
        let full = upgrade_p2sh_simple_to_full(address, message, xverse_witness)
            .expect("expected valid BIP-322 Full upgrade");
        for sig in [
            full.as_str(),
            &format!("{}{full}", bip322::FULL_SIGNATURE_PREFIX),
        ] {
            let res = verify(address, message, sig);
            assert_eq!(res.status, VerificationStatus::Valid);
            assert_eq!(res.format, Some(DetectedVariant::Standard(Variant::Full)));
            assert_eq!(res.detail, None);
        }

        // Already-full, wrong-message, and native-segwit inputs are not upgraded.
        assert_eq!(upgrade_p2sh_simple_to_full(address, message, &full), None);
        assert_eq!(
            upgrade_p2sh_simple_to_full(address, "wrong", xverse_witness),
            None
        );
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
    fn verifies_legacy_p2pkh() {
        let key =
            PrivateKey::from_wif("L3VFeEujGtevx9w18HD1fhRbCH67Az2dpCymeRE1SoPK6XQtaN2k").unwrap();
        let addr = Address::from_str("14vV3aCHBeStb5bkenkNHbe2YAFinYdXgc")
            .unwrap()
            .require_network(Network::Bitcoin)
            .unwrap();
        let sig = bip322::sign_legacy(&addr, "Hello World", &key)
            .unwrap()
            .to_string();

        let valid = verify(&addr.to_string(), "Hello World", &sig);
        assert_eq!(valid.status, VerificationStatus::Valid);
        assert_eq!(
            valid.format,
            Some(DetectedVariant::Standard(Variant::Legacy))
        );
        assert_eq!(valid.detail, None);

        let wrong_msg = verify(&addr.to_string(), "wrong", &sig);
        assert_eq!(wrong_msg.status, VerificationStatus::Invalid);
        assert_eq!(
            wrong_msg.format,
            Some(DetectedVariant::Standard(Variant::Legacy))
        );
    }

    #[test]
    fn valid_detail_notes_match_variant() {
        assert_eq!(
            valid_detail(DetectedVariant::Standard(Variant::Simple), 0),
            None
        );
        assert_eq!(
            valid_detail(DetectedVariant::Standard(Variant::Full), 0),
            None
        );
        assert_eq!(
            valid_detail(DetectedVariant::Standard(Variant::Legacy), 0),
            None
        );

        let pof_one = valid_detail(DetectedVariant::Standard(Variant::ProofOfFunds), 1).unwrap();
        assert!(pof_one.contains("1 claimed UTXO)") && pof_one.contains("not checked on-chain"));

        let pof_two = valid_detail(DetectedVariant::Standard(Variant::ProofOfFunds), 2).unwrap();
        assert!(pof_two.contains("2 claimed UTXOs)"));

        for compat in [
            DetectedVariant::P2shSimple,
            DetectedVariant::Bip137P2shP2wpkh,
            DetectedVariant::Bip137P2wpkh,
        ] {
            let note = valid_detail(compat, 0).unwrap();
            assert!(note.contains("not strict BIP-322"), "got: {note}");
        }
    }

    #[test]
    fn inconclusive_unknown_segwit_version() {
        let result = verify("bc1zw508d6qejxtdg4y5r3zarvaryvaxxpcs", "hello", "AQEA");
        assert_eq!(result.status, VerificationStatus::Inconclusive);
        assert_eq!(
            result.format,
            Some(DetectedVariant::Standard(Variant::Simple))
        );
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
        assert!(wrong_msg.detail.unwrap().contains("Invalid signature"));

        let bad_addr = verify("not-an-address", "hello", "AAAA");
        assert_eq!(bad_addr.status, VerificationStatus::Invalid);
        assert_eq!(bad_addr.format, None);
        let msg = bad_addr.detail.unwrap();
        assert!(msg.contains("Failed to parse address") && msg.contains("base58"));

        let bad_b64 = verify("bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v", "hello", "!!!");
        assert_eq!(bad_b64.status, VerificationStatus::Invalid);
        assert!(bad_b64
            .detail
            .unwrap()
            .contains("Decode error for signature"));

        let empty_inputs = verify("", "", "");
        assert_eq!(empty_inputs.status, VerificationStatus::Invalid);
        assert_eq!(empty_inputs.format, None);

        // Whitespace in the message is cryptographically significant and must not be trimmed.
        let trailing_space = verify(
            "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
            "2V6TUTMSH4VQ3Z7WZWKYD7DFNH ",
            "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
        );
        assert_eq!(trailing_space.status, VerificationStatus::Invalid);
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
