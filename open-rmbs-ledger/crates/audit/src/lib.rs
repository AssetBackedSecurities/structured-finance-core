use sha2::{Digest, Sha256};

pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_hash_is_deterministic() {
        let report = r#"{"deal_id":"DEAL-1","period_id":"2026-01"}"#;

        assert_eq!(sha256_hex(report), sha256_hex(report));
        assert_eq!(sha256_hex(report).len(), 64);
    }

    #[test]
    fn audit_hash_matches_known_sha256_vector() {
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
