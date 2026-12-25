use bip322::Verification;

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

pub fn verify(address: &str, message: &str, signature: &str) -> VerificationResult {
    match bip322::verify_simple_encoded(address, message, signature) {
        Verification::Valid { .. } => VerificationResult {
            status: VerificationStatus::Valid,
            detail: None,
        },
        Verification::Inconclusive => VerificationResult {
            status: VerificationStatus::Inconclusive,
            detail: Some(
                "Validator could not establish full consensus validity; proof is neither accepted nor rejected."
                    .to_string(),
            ),
        },
        Verification::Invalid(err) => VerificationResult {
            status: VerificationStatus::Invalid,
            detail: Some(format_error(&err)),
        },
    }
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
            assert_eq!(result.detail, None);
        }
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
