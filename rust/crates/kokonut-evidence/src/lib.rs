//! Evidence blob storage manifests, retention, legal holds, and provider
//! allowlists. **No live provider, no credentials, no arbitrary URL, no
//! plaintext, no private data in public projections, no automatic pruning.**
//!
//! Ciphertext is supplied by the reviewed client encryption layer. This crate
//! binds ciphertext + plaintext digest + chunk hashes + encryption metadata +
//! retention/legal hold to a content-addressed manifest. No hand-rolled crypto,
//! no provider network, no production claim.

use candid::CandidType;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const MAX_CHUNKS: usize = 10_000;
pub const MAX_PROVIDERS: usize = 32;
pub const MAX_BLOB_BYTES: u64 = 1024 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum EncryptionAlgorithm {
    Aes256Gcm,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct EncryptionMetadata {
    pub algorithm: EncryptionAlgorithm,
    pub key_ref: String,
    pub nonce: String,
    pub aad_digest: String,
}
impl EncryptionMetadata {
    pub fn checked(mut self) -> Result<Self, EvidenceError> {
        self.key_ref = id(&self.key_ref, "key_ref")?;
        self.nonce = id(&self.nonce, "nonce")?;
        self.aad_digest = digest(&self.aad_digest, "aad_digest")?;
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct RetentionPolicy {
    pub retain_until_ns: Option<u64>,
    pub jurisdiction: Option<String>,
    pub legal_hold: bool,
    pub reason: String,
}
impl RetentionPolicy {
    pub fn checked(mut self) -> Result<Self, EvidenceError> {
        self.jurisdiction = match self.jurisdiction {
            Some(v) => Some(id(&v, "jurisdiction")?),
            None => None,
        };
        self.reason = text(&self.reason, "reason", 1024)?;
        Ok(self)
    }
    pub fn prune_decision(&self, now_ns: u64) -> PruneDecision {
        if self.legal_hold {
            return PruneDecision::BlockedLegalHold;
        }
        match self.retain_until_ns {
            None => PruneDecision::BlockedRetention,
            Some(until) if now_ns < until => PruneDecision::BlockedRetention,
            Some(_) => PruneDecision::Eligible,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum PruneDecision {
    BlockedLegalHold,
    BlockedRetention,
    Eligible,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct BlobTombstone {
    pub blob_id: String,
    pub reason: String,
    pub approved_by: String,
    pub deleted_at_ns: u64,
}
impl BlobTombstone {
    pub fn checked(mut self) -> Result<Self, EvidenceError> {
        self.blob_id = id(&self.blob_id, "blob_id")?;
        self.reason = text(&self.reason, "reason", 4096)?;
        self.approved_by = id(&self.approved_by, "approved_by")?;
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct BlobManifest {
    pub blob_id: String,
    pub plaintext_digest: String,
    pub ciphertext_digest: String,
    pub manifest_root: String,
    pub chunk_size: u32,
    pub chunk_count: u32,
    pub total_bytes: u64,
    pub chunk_digests: Vec<String>,
    pub encryption: EncryptionMetadata,
    pub created_at_ns: u64,
}
impl BlobManifest {
    pub fn new(
        blob_id: String,
        plaintext_digest: String,
        chunk_size: u32,
        chunks: Vec<Vec<u8>>,
        encryption: EncryptionMetadata,
        created_at_ns: u64,
    ) -> Result<Self, EvidenceError> {
        let blob_id = id(&blob_id, "blob_id")?;
        let plaintext_digest = digest(&plaintext_digest, "plaintext_digest")?;
        if chunk_size == 0 {
            return Err(EvidenceError::InvalidInput(
                "chunk_size must be at least 1".to_owned(),
            ));
        }
        if chunks.is_empty() || chunks.len() > MAX_CHUNKS {
            return Err(EvidenceError::InvalidInput(
                "chunk count out of bounds".to_owned(),
            ));
        }
        let encryption = encryption.checked()?;
        let total_bytes = chunks
            .iter()
            .try_fold(0u64, |total, chunk| total.checked_add(chunk.len() as u64))
            .ok_or(EvidenceError::InvalidInput("blob too large".to_owned()))?;
        if total_bytes == 0 || total_bytes > MAX_BLOB_BYTES {
            return Err(EvidenceError::InvalidInput(
                "blob size out of bounds".to_owned(),
            ));
        }
        let mut chunk_digests = Vec::with_capacity(chunks.len());
        for chunk in &chunks {
            chunk_digests.push(hex(&Sha256::digest(chunk)));
        }
        let manifest_root = merkle_root(&chunk_digests);
        let mut hasher = Sha256::new();
        for chunk in &chunks {
            hasher.update(chunk);
        }
        let ciphertext_digest = hex(&hasher.finalize());
        Ok(Self {
            blob_id,
            plaintext_digest,
            ciphertext_digest,
            manifest_root,
            chunk_size,
            chunk_count: chunks.len() as u32,
            total_bytes,
            chunk_digests,
            encryption,
            created_at_ns,
        })
    }
    pub fn verify_chunks(&self, chunks: &[Vec<u8>]) -> Result<(), EvidenceError> {
        if chunks.len() as u32 != self.chunk_count {
            return Err(EvidenceError::InvalidInput(
                "chunk count mismatch".to_owned(),
            ));
        }
        let expected = Self::new(
            self.blob_id.clone(),
            self.plaintext_digest.clone(),
            self.chunk_size,
            chunks.to_vec(),
            self.encryption.clone(),
            self.created_at_ns,
        )?;
        if expected.ciphertext_digest != self.ciphertext_digest
            || expected.manifest_root != self.manifest_root
            || expected.chunk_digests != self.chunk_digests
            || expected.total_bytes != self.total_bytes
        {
            return Err(EvidenceError::IntegrityMismatch);
        }
        Ok(())
    }
}
fn merkle_root(leaves: &[String]) -> String {
    if leaves.is_empty() {
        return hex(&Sha256::digest([]));
    }
    let mut level = leaves
        .iter()
        .map(|leaf| {
            let mut hasher = Sha256::new();
            hasher.update(b"leaf:");
            hasher.update(leaf.as_bytes());
            hasher.finalize().to_vec()
        })
        .collect::<Vec<_>>();
    while level.len() > 1 {
        let mut next = Vec::new();
        for pair in level.chunks(2) {
            let mut hasher = Sha256::new();
            hasher.update(b"node:");
            hasher.update(&pair[0]);
            if pair.len() == 2 {
                hasher.update(&pair[1]);
            } else {
                hasher.update(&pair[0]);
            }
            next.push(hasher.finalize().to_vec());
        }
        level = next;
    }
    hex(&level[0])
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct EvidenceRecord {
    pub organization_id: String,
    pub location_id: Option<String>,
    pub evidence_ref: String,
    pub source_record: String,
    pub source_version: u32,
    pub manifest: BlobManifest,
    pub retention: RetentionPolicy,
    pub created_by: String,
    pub created_at_ns: u64,
}
impl EvidenceRecord {
    pub fn checked(mut self) -> Result<Self, EvidenceError> {
        self.organization_id = id(&self.organization_id, "organization_id")?;
        self.location_id = match self.location_id {
            Some(v) => Some(id(&v, "location_id")?),
            None => None,
        };
        self.evidence_ref = id(&self.evidence_ref, "evidence_ref")?;
        self.source_record = id(&self.source_record, "source_record")?;
        if self.source_version == 0 {
            return Err(EvidenceError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        self.created_by = id(&self.created_by, "created_by")?;
        Ok(self)
    }
    pub fn authorize(
        &self,
        organization_id: &str,
        evidence_ref: &str,
    ) -> Result<(), EvidenceError> {
        if self.organization_id != organization_id || self.evidence_ref != evidence_ref {
            return Err(EvidenceError::NotFound);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum StorageProviderKind {
    CanisterStable,
    EncryptedObjectStore,
    ExternalContentAddressed,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct StorageProviderConfig {
    pub provider_id: String,
    pub kind: StorageProviderKind,
    pub enabled: bool,
    pub endpoint_ref: String,
    pub credential_ref: Option<String>,
    pub max_blob_bytes: u64,
    pub source_record: String,
    pub source_version: u32,
}
impl StorageProviderConfig {
    pub fn checked(mut self) -> Result<Self, EvidenceError> {
        self.provider_id = id(&self.provider_id, "provider_id")?;
        self.endpoint_ref = id(&self.endpoint_ref, "endpoint_ref")?;
        self.credential_ref = match self.credential_ref {
            Some(v) => Some(id(&v, "credential_ref")?),
            None => None,
        };
        if self.max_blob_bytes == 0 || self.max_blob_bytes > MAX_BLOB_BYTES {
            return Err(EvidenceError::InvalidInput(
                "provider max_blob_bytes out of bounds".to_owned(),
            ));
        }
        self.source_record = id(&self.source_record, "source_record")?;
        if self.source_version == 0 {
            return Err(EvidenceError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        Ok(self)
    }
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct StorageAllowlist {
    pub providers: Vec<StorageProviderConfig>,
}
impl StorageAllowlist {
    pub fn checked(mut self) -> Result<Self, EvidenceError> {
        if self.providers.len() > MAX_PROVIDERS {
            return Err(EvidenceError::InvalidInput("too many providers".to_owned()));
        }
        let mut seen = std::collections::BTreeSet::new();
        for provider in &mut self.providers {
            *provider = provider.clone().checked()?;
            if !seen.insert(provider.provider_id.clone()) {
                return Err(EvidenceError::InvalidInput(
                    "duplicate provider_id".to_owned(),
                ));
            }
        }
        Ok(self)
    }
    pub fn resolve(&self, provider_id: &str) -> Result<&StorageProviderConfig, EvidenceError> {
        let provider = self
            .providers
            .iter()
            .find(|provider| provider.provider_id == provider_id)
            .ok_or(EvidenceError::UnknownProvider)?;
        if !provider.enabled {
            return Err(EvidenceError::DisabledProvider);
        }
        Ok(provider)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EvidenceError {
    InvalidInput(String),
    IntegrityMismatch,
    NotFound,
    UnknownProvider,
    DisabledProvider,
    LegalHold,
    RetentionActive,
}
impl EvidenceError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::IntegrityMismatch => "evidence integrity mismatch".to_owned(),
            Self::NotFound => "evidence not found".to_owned(),
            Self::UnknownProvider => "storage provider not allowlisted".to_owned(),
            Self::DisabledProvider => "storage provider disabled".to_owned(),
            Self::LegalHold => "legal hold blocks pruning".to_owned(),
            Self::RetentionActive => "retention window blocks pruning".to_owned(),
        }
    }
}
fn id(value: &str, field: &str) -> Result<String, EvidenceError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 256 {
        return Err(EvidenceError::InvalidInput(format!(
            "{field} must contain 1–256 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn text(value: &str, field: &str, max: usize) -> Result<String, EvidenceError> {
    let v = value.trim();
    if v.is_empty() || v.len() > max {
        return Err(EvidenceError::InvalidInput(format!(
            "{field} must contain 1–{max} UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn digest(value: &str, field: &str) -> Result<String, EvidenceError> {
    let v = value.trim();
    if v.len() != 64 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(EvidenceError::InvalidInput(format!(
            "{field} must be 64 hex characters"
        )));
    }
    Ok(v.to_ascii_lowercase())
}
fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 1_700_000_000_000_000_000;
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    fn encryption() -> EncryptionMetadata {
        EncryptionMetadata {
            algorithm: EncryptionAlgorithm::Aes256Gcm,
            key_ref: "key-ref".into(),
            nonce: "nonce".into(),
            aad_digest: HASH.into(),
        }
        .checked()
        .unwrap()
    }
    fn chunks() -> Vec<Vec<u8>> {
        vec![
            b"ciphertext-0".to_vec(),
            b"ciphertext-1".to_vec(),
            b"ciphertext-2".to_vec(),
        ]
    }
    #[test]
    fn manifest_binds_chunks_ciphertext_plaintext_and_verification() {
        let manifest =
            BlobManifest::new("blob-1".into(), HASH.into(), 4, chunks(), encryption(), NOW)
                .unwrap();
        assert_eq!(manifest.chunk_count, 3);
        assert_eq!(manifest.chunk_digests.len(), 3);
        assert_eq!(manifest.total_bytes, 36);
        assert_eq!(manifest.ciphertext_digest.len(), 64);
        assert_eq!(manifest.manifest_root.len(), 64);
        manifest.verify_chunks(&chunks()).unwrap();
        let mut tampered = chunks();
        tampered[1][0] ^= 1;
        assert_eq!(
            manifest.verify_chunks(&tampered),
            Err(EvidenceError::IntegrityMismatch)
        );
        let mut wrong = manifest.clone();
        wrong.chunk_digests[0] = HASH.into();
        assert_eq!(
            wrong.verify_chunks(&chunks()),
            Err(EvidenceError::IntegrityMismatch)
        );
    }
    #[test]
    fn retention_legal_hold_blocks_pruning_even_when_expired() {
        let policy = RetentionPolicy {
            retain_until_ns: Some(10),
            jurisdiction: Some("KE".into()),
            legal_hold: false,
            reason: "retention".into(),
        }
        .checked()
        .unwrap();
        assert_eq!(policy.prune_decision(9), PruneDecision::BlockedRetention);
        assert_eq!(policy.prune_decision(10), PruneDecision::Eligible);
        let held = RetentionPolicy {
            legal_hold: true,
            ..policy
        }
        .checked()
        .unwrap();
        assert_eq!(held.prune_decision(999), PruneDecision::BlockedLegalHold);
        let no_end = RetentionPolicy {
            retain_until_ns: None,
            jurisdiction: None,
            legal_hold: false,
            reason: "permanent".into(),
        }
        .checked()
        .unwrap();
        assert_eq!(no_end.prune_decision(999), PruneDecision::BlockedRetention);
    }
    #[test]
    fn provider_allowlist_rejects_unknown_disabled_duplicate_and_oversize() {
        let config = StorageProviderConfig {
            provider_id: "store-1".into(),
            kind: StorageProviderKind::EncryptedObjectStore,
            enabled: true,
            endpoint_ref: "secret://endpoint".into(),
            credential_ref: Some("secret://credential".into()),
            max_blob_bytes: 1024,
            source_record: "source".into(),
            source_version: 1,
        }
        .checked()
        .unwrap();
        let allowlist = StorageAllowlist {
            providers: vec![config.clone()],
        }
        .checked()
        .unwrap();
        assert_eq!(allowlist.resolve("store-1").unwrap().provider_id, "store-1");
        assert_eq!(
            allowlist.resolve("unknown"),
            Err(EvidenceError::UnknownProvider)
        );
        let mut disabled = config.clone();
        disabled.enabled = false;
        assert_eq!(
            StorageAllowlist {
                providers: vec![disabled]
            }
            .checked()
            .unwrap()
            .resolve("store-1"),
            Err(EvidenceError::DisabledProvider)
        );
        assert!(StorageAllowlist {
            providers: vec![config.clone(), config.clone()]
        }
        .checked()
        .is_err());
        let mut too_big = config;
        too_big.max_blob_bytes = MAX_BLOB_BYTES + 1;
        assert!(too_big.checked().is_err());
    }
    #[test]
    fn evidence_authorization_retention_and_tombstone_preserve_audit() {
        let manifest =
            BlobManifest::new("blob-1".into(), HASH.into(), 4, chunks(), encryption(), NOW)
                .unwrap();
        let record = EvidenceRecord {
            organization_id: "org-1".into(),
            location_id: Some("location-1".into()),
            evidence_ref: "evidence-1".into(),
            source_record: "source".into(),
            source_version: 1,
            manifest,
            retention: RetentionPolicy {
                retain_until_ns: Some(10),
                jurisdiction: Some("KE".into()),
                legal_hold: false,
                reason: "retention".into(),
            }
            .checked()
            .unwrap(),
            created_by: "creator".into(),
            created_at_ns: NOW,
        }
        .checked()
        .unwrap();
        assert_eq!(
            record.authorize("org-2", "evidence-1"),
            Err(EvidenceError::NotFound)
        );
        assert_eq!(
            record.authorize("org-1", "other"),
            Err(EvidenceError::NotFound)
        );
        record.authorize("org-1", "evidence-1").unwrap();
        let tombstone = BlobTombstone {
            blob_id: "blob-1".into(),
            reason: "approved deletion".into(),
            approved_by: "reviewer".into(),
            deleted_at_ns: NOW + 1,
        }
        .checked()
        .unwrap();
        assert_eq!(tombstone.approved_by, "reviewer");
    }
    #[test]
    fn invalid_chunks_and_limits_rejected() {
        assert!(
            BlobManifest::new("b".into(), HASH.into(), 0, chunks(), encryption(), NOW).is_err()
        );
        assert!(BlobManifest::new("b".into(), HASH.into(), 4, vec![], encryption(), NOW).is_err());
        assert!(
            BlobManifest::new("b".into(), "short".into(), 4, chunks(), encryption(), NOW).is_err()
        );
        let mut bad = encryption();
        bad.aad_digest = "bad".into();
        assert!(bad.checked().is_err());
    }
}
