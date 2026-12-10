//! Read-first chain operations + owner-gated write plans.
//!
//! No RPC, provider, signer, private key, network, transaction submission,
//! arbitrary contract call, live Celo/Gnosis write, production, or mainnet
//! claim. Celo is the configured primary EAS target per repository rules;
//! Gnosis Moloch treasury governance remains separate from legacy Moloch v2.

use candid::CandidType;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize, CandidType,
)]
pub enum ChainNetwork {
    Celo,
    CeloAlfajores,
    Gnosis,
    Sepolia,
}
impl ChainNetwork {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Celo => "celo",
            Self::CeloAlfajores => "celo-alfajores",
            Self::Gnosis => "gnosis",
            Self::Sepolia => "sepolia",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ChainConfig {
    pub network: ChainNetwork,
    pub chain_id: u64,
    pub rpc_ref: String,
    pub finality_confirmations: u32,
    pub enabled: bool,
    pub writes_enabled: bool,
    pub source_record: String,
    pub source_version: u32,
}
impl ChainConfig {
    pub fn checked(mut self) -> Result<Self, ChainError> {
        if self.chain_id == 0 {
            return Err(ChainError::InvalidInput(
                "chain_id must be at least 1".to_owned(),
            ));
        }
        self.rpc_ref = id(&self.rpc_ref, "rpc_ref")?;
        if self.finality_confirmations == 0 {
            return Err(ChainError::InvalidInput(
                "finality_confirmations must be at least 1".to_owned(),
            ));
        }
        self.source_record = id(&self.source_record, "source_record")?;
        if self.source_version == 0 {
            return Err(ChainError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        if self.writes_enabled && !self.enabled {
            return Err(ChainError::InvalidInput(
                "writes require enabled chain".to_owned(),
            ));
        }
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ChainReadAllowlist {
    pub networks: Vec<ChainConfig>,
}
impl ChainReadAllowlist {
    pub fn checked(mut self) -> Result<Self, ChainError> {
        if self.networks.is_empty() {
            return Err(ChainError::InvalidInput(
                "at least one chain config required".to_owned(),
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut configs = Vec::new();
        for config in self.networks {
            let config = config.checked()?;
            if !seen.insert(config.network) {
                return Err(ChainError::InvalidInput("duplicate network".to_owned()));
            }
            configs.push(config);
        }
        self.networks = configs;
        Ok(self)
    }
    pub fn resolve(&self, network: ChainNetwork) -> Result<&ChainConfig, ChainError> {
        let config = self
            .networks
            .iter()
            .find(|config| config.network == network)
            .ok_or(ChainError::UnknownNetwork)?;
        if !config.enabled {
            return Err(ChainError::DisabledNetwork);
        }
        Ok(config)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ChainReadOperation {
    ReadBlock,
    ReadTransaction,
    ReadAttestation,
    ReadContractState,
}
impl ChainReadOperation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ReadBlock => "read_block",
            Self::ReadTransaction => "read_transaction",
            Self::ReadAttestation => "read_attestation",
            Self::ReadContractState => "read_contract_state",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ChainReadRequest {
    pub request_id: String,
    pub network: ChainNetwork,
    pub operation: ChainReadOperation,
    pub target: String,
    pub block_number: Option<u64>,
    pub idempotency_key: String,
    pub source_record: String,
    pub source_version: u32,
}
impl ChainReadRequest {
    pub fn checked(mut self, allowlist: &ChainReadAllowlist) -> Result<Self, ChainError> {
        let config = allowlist.resolve(self.network)?;
        self.request_id = id(&self.request_id, "request_id")?;
        self.target = id(&self.target, "target")?;
        self.idempotency_key = id(&self.idempotency_key, "idempotency_key")?;
        self.source_record = id(&self.source_record, "source_record")?;
        if self.source_version == 0 {
            return Err(ChainError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        if self.operation == ChainReadOperation::ReadContractState && self.target.trim().is_empty()
        {
            return Err(ChainError::InvalidInput(
                "contract state target required".to_owned(),
            ));
        }
        let _ = config;
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ChainFinality {
    Pending,
    Confirmed,
    Finalized,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ChainReadReceipt {
    pub request_id: String,
    pub network: ChainNetwork,
    pub operation: ChainReadOperation,
    pub target: String,
    pub block_number: u64,
    pub block_hash: String,
    pub state_root: Option<String>,
    pub confirmations: u32,
    pub response_digest: String,
    pub source_record: String,
    pub source_version: u32,
    pub observed_at_ns: u64,
}
impl ChainReadReceipt {
    pub fn checked(
        mut self,
        config: &ChainConfig,
        request: &ChainReadRequest,
    ) -> Result<Self, ChainError> {
        if self.request_id != request.request_id
            || self.network != request.network
            || self.operation != request.operation
            || self.target != request.target
            || self.source_record != request.source_record
            || self.source_version != request.source_version
        {
            return Err(ChainError::ResponseMismatch);
        }
        if let Some(requested_block) = request.block_number {
            if requested_block != self.block_number {
                return Err(ChainError::ResponseMismatch);
            }
        }
        self.block_hash = digest(&self.block_hash, "block_hash")?;
        if let Some(state_root) = &self.state_root {
            self.state_root = Some(digest(state_root, "state_root")?);
        }
        self.response_digest = digest(&self.response_digest, "response_digest")?;
        if self.source_version == 0 {
            return Err(ChainError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        if self.confirmations < config.finality_confirmations {
            return Err(ChainError::NotFinal);
        }
        Ok(self)
    }
    pub fn finality(&self, config: &ChainConfig) -> ChainFinality {
        if self.confirmations >= config.finality_confirmations {
            ChainFinality::Finalized
        } else if self.confirmations > 0 {
            ChainFinality::Confirmed
        } else {
            ChainFinality::Pending
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ChainReorg {
    pub network: ChainNetwork,
    pub block_number: u64,
    pub old_block_hash: String,
    pub new_block_hash: String,
    pub detected_at_ns: u64,
    pub reason: String,
}
impl ChainReorg {
    pub fn checked(mut self) -> Result<Self, ChainError> {
        self.old_block_hash = digest(&self.old_block_hash, "old_block_hash")?;
        self.new_block_hash = digest(&self.new_block_hash, "new_block_hash")?;
        self.reason = text(&self.reason, "reason")?;
        if self.old_block_hash == self.new_block_hash {
            return Err(ChainError::InvalidInput(
                "reorg block hashes must differ".to_owned(),
            ));
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum AttestationChainStatus {
    Pending,
    Confirmed,
    Finalized,
    Failed,
    Reorged,
    Unknown,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct AttestationChainRecord {
    pub attestation_uid: String,
    pub network: ChainNetwork,
    pub tx_hash: String,
    pub block_number: Option<u64>,
    pub block_hash: Option<String>,
    pub confirmations: u32,
    pub status: AttestationChainStatus,
    pub source_record: String,
    pub source_version: u32,
    pub observed_at_ns: u64,
}
impl AttestationChainRecord {
    pub fn checked(mut self) -> Result<Self, ChainError> {
        self.attestation_uid = id(&self.attestation_uid, "attestation_uid")?;
        self.tx_hash = digest(&self.tx_hash, "tx_hash")?;
        if let Some(hash) = &self.block_hash {
            self.block_hash = Some(digest(hash, "block_hash")?);
        }
        self.source_record = id(&self.source_record, "source_record")?;
        if self.source_version == 0 {
            return Err(ChainError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        Ok(self)
    }
    pub fn observe_receipt(&mut self, receipt: &ChainReadReceipt) -> Result<(), ChainError> {
        if self.network != receipt.network {
            return Err(ChainError::ResponseMismatch);
        }
        if let Some(block_hash) = &self.block_hash {
            if block_hash != &receipt.block_hash {
                return Err(ChainError::ReorgDetected);
            }
        }
        self.block_number = Some(receipt.block_number);
        self.block_hash = Some(receipt.block_hash.clone());
        self.confirmations = receipt.confirmations;
        self.status = if self.confirmations == 0 {
            AttestationChainStatus::Pending
        } else {
            AttestationChainStatus::Confirmed
        };
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ChainWriteAction {
    SubmitAttestation,
    RevokeAttestation,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ChainWriteStatus {
    Requested,
    Approved,
    Rejected,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ChainWritePlan {
    pub plan_id: String,
    pub network: ChainNetwork,
    pub action: ChainWriteAction,
    pub target: String,
    pub payload_digest: String,
    pub idempotency_key: String,
    pub requested_by: String,
    pub approved_by: Option<String>,
    pub status: ChainWriteStatus,
    pub expires_at_ns: u64,
    pub created_at_ns: u64,
    pub decided_at_ns: Option<u64>,
}
impl ChainWritePlan {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        plan_id: String,
        network: ChainNetwork,
        action: ChainWriteAction,
        target: String,
        payload_digest: String,
        idempotency_key: String,
        requested_by: String,
        expires_at_ns: u64,
        now_ns: u64,
    ) -> Result<Self, ChainError> {
        let plan_id = id(&plan_id, "plan_id")?;
        let target = id(&target, "target")?;
        let payload_digest = digest(&payload_digest, "payload_digest")?;
        let idempotency_key = id(&idempotency_key, "idempotency_key")?;
        let requested_by = id(&requested_by, "requested_by")?;
        if expires_at_ns <= now_ns {
            return Err(ChainError::InvalidInput(
                "write plan expiry must be in future".to_owned(),
            ));
        }
        Ok(Self {
            plan_id,
            network,
            action,
            target,
            payload_digest,
            idempotency_key,
            requested_by,
            approved_by: None,
            status: ChainWriteStatus::Requested,
            expires_at_ns,
            created_at_ns: now_ns,
            decided_at_ns: None,
        })
    }
    pub fn approve(&mut self, approver: &str, now_ns: u64) -> Result<(), ChainError> {
        let approver = id(approver, "approver")?;
        if approver == self.requested_by {
            return Err(ChainError::SelfApproval);
        }
        if self.status != ChainWriteStatus::Requested || now_ns >= self.expires_at_ns {
            return Err(ChainError::InvalidInput(
                "write plan not approvable".to_owned(),
            ));
        }
        self.status = ChainWriteStatus::Approved;
        self.approved_by = Some(approver);
        self.decided_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn reject(&mut self, reviewer: &str, now_ns: u64) -> Result<(), ChainError> {
        let reviewer = id(reviewer, "reviewer")?;
        if reviewer == self.requested_by {
            return Err(ChainError::SelfApproval);
        }
        if self.status != ChainWriteStatus::Requested || now_ns >= self.expires_at_ns {
            return Err(ChainError::InvalidInput(
                "write plan not rejectable".to_owned(),
            ));
        }
        self.status = ChainWriteStatus::Rejected;
        self.approved_by = Some(reviewer);
        self.decided_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn authorize_execution(&self, now_ns: u64) -> Result<(), ChainError> {
        if self.status != ChainWriteStatus::Approved || now_ns >= self.expires_at_ns {
            return Err(ChainError::Unauthorized);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChainError {
    InvalidInput(String),
    UnknownNetwork,
    DisabledNetwork,
    NotFinal,
    ResponseMismatch,
    ReorgDetected,
    SelfApproval,
    Unauthorized,
}
impl ChainError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::UnknownNetwork => "chain network not allowlisted".to_owned(),
            Self::DisabledNetwork => "chain network disabled".to_owned(),
            Self::NotFinal => "chain read not final".to_owned(),
            Self::ResponseMismatch => "chain response mismatch".to_owned(),
            Self::ReorgDetected => "chain reorg detected".to_owned(),
            Self::SelfApproval => "requester cannot approve or reject own write plan".to_owned(),
            Self::Unauthorized => "chain write not authorized".to_owned(),
        }
    }
}
fn id(value: &str, field: &str) -> Result<String, ChainError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 120 {
        return Err(ChainError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn text(value: &str, field: &str) -> Result<String, ChainError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 4096 {
        return Err(ChainError::InvalidInput(format!(
            "{field} must contain 1–4096 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn digest(value: &str, field: &str) -> Result<String, ChainError> {
    let v = value.trim();
    if v.len() != 64 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ChainError::InvalidInput(format!(
            "{field} must be 64 hex characters"
        )));
    }
    Ok(v.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    const NOW: u64 = 1_700_000_000_000_000_000;
    const HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const HASH2: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    fn config() -> ChainConfig {
        ChainConfig {
            network: ChainNetwork::Celo,
            chain_id: 42220,
            rpc_ref: "rpc-ref".into(),
            finality_confirmations: 12,
            enabled: true,
            writes_enabled: false,
            source_record: "chain-config".into(),
            source_version: 1,
        }
        .checked()
        .unwrap()
    }
    fn allowlist() -> ChainReadAllowlist {
        ChainReadAllowlist {
            networks: vec![config()],
        }
        .checked()
        .unwrap()
    }
    fn request() -> ChainReadRequest {
        ChainReadRequest {
            request_id: "request-1".into(),
            network: ChainNetwork::Celo,
            operation: ChainReadOperation::ReadAttestation,
            target: "attestation-uid".into(),
            block_number: Some(100),
            idempotency_key: "idem-1".into(),
            source_record: "source".into(),
            source_version: 1,
        }
        .checked(&allowlist())
        .unwrap()
    }
    #[test]
    fn chain_config_allowlist_and_read_request_no_arbitrary_network() {
        assert!(ChainReadAllowlist {
            networks: vec![config(), config()]
        }
        .checked()
        .is_err());
        let mut disabled = config();
        disabled.enabled = false;
        assert_eq!(
            ChainReadAllowlist {
                networks: vec![disabled]
            }
            .checked()
            .unwrap()
            .resolve(ChainNetwork::Celo),
            Err(ChainError::DisabledNetwork)
        );
        let mut unknown = request();
        unknown.network = ChainNetwork::Sepolia;
        assert_eq!(
            unknown.checked(&allowlist()),
            Err(ChainError::UnknownNetwork)
        );
        assert!(ChainConfig {
            chain_id: 0,
            ..config()
        }
        .checked()
        .is_err());
        assert!(ChainConfig {
            writes_enabled: true,
            ..config()
        }
        .checked()
        .is_ok());
    }
    #[test]
    fn read_receipt_requires_final_source_and_response_match() {
        let config = config();
        let request = request();
        let receipt = ChainReadReceipt {
            request_id: "request-1".into(),
            network: ChainNetwork::Celo,
            operation: ChainReadOperation::ReadAttestation,
            target: "attestation-uid".into(),
            block_number: 100,
            block_hash: HASH.into(),
            state_root: Some(HASH2.into()),
            confirmations: 12,
            response_digest: HASH.into(),
            source_record: "source".into(),
            source_version: 1,
            observed_at_ns: NOW,
        }
        .checked(&config, &request)
        .unwrap();
        assert_eq!(receipt.finality(&config), ChainFinality::Finalized);
        let mut pending = receipt.clone();
        pending.confirmations = 0;
        assert_eq!(pending.finality(&config), ChainFinality::Pending);
        let mut not_final = receipt;
        not_final.confirmations = 11;
        assert_eq!(
            not_final.checked(&config, &request),
            Err(ChainError::NotFinal)
        );
    }
    #[test]
    fn attestation_chain_status_and_reorg_detection() {
        let config = config();
        let request = request();
        let receipt = ChainReadReceipt {
            request_id: "request-1".into(),
            network: ChainNetwork::Celo,
            operation: ChainReadOperation::ReadAttestation,
            target: "attestation-uid".into(),
            block_number: 100,
            block_hash: HASH.into(),
            state_root: None,
            confirmations: 12,
            response_digest: HASH.into(),
            source_record: "source".into(),
            source_version: 1,
            observed_at_ns: NOW,
        }
        .checked(&config, &request)
        .unwrap();
        let mut record = AttestationChainRecord {
            attestation_uid: "uid-1".into(),
            network: ChainNetwork::Celo,
            tx_hash: HASH.into(),
            block_number: None,
            block_hash: None,
            confirmations: 0,
            status: AttestationChainStatus::Pending,
            source_record: "source".into(),
            source_version: 1,
            observed_at_ns: NOW,
        }
        .checked()
        .unwrap();
        record.observe_receipt(&receipt).unwrap();
        assert_eq!(record.status, AttestationChainStatus::Confirmed);
        assert_eq!(record.block_hash.as_deref(), Some(HASH));
        let reorg = ChainReorg {
            network: ChainNetwork::Celo,
            block_number: 100,
            old_block_hash: HASH.into(),
            new_block_hash: HASH2.into(),
            detected_at_ns: NOW + 1,
            reason: "reorg".into(),
        }
        .checked()
        .unwrap();
        assert_ne!(reorg.old_block_hash, reorg.new_block_hash);
        assert!(ChainReorg {
            old_block_hash: HASH.into(),
            new_block_hash: HASH.into(),
            ..reorg
        }
        .checked()
        .is_err());
    }
    #[test]
    fn write_plans_need_independent_approval_and_never_execute() {
        let mut plan = ChainWritePlan::new(
            "plan-1".into(),
            ChainNetwork::Celo,
            ChainWriteAction::SubmitAttestation,
            "eas-target".into(),
            HASH.into(),
            "idem-1".into(),
            "requester".into(),
            NOW + 100,
            NOW,
        )
        .unwrap();
        assert!(plan.authorize_execution(NOW + 1).is_err());
        assert!(matches!(
            plan.approve("requester", NOW + 1),
            Err(ChainError::SelfApproval)
        ));
        plan.approve("reviewer", NOW + 1).unwrap();
        assert_eq!(plan.status, ChainWriteStatus::Approved);
        plan.authorize_execution(NOW + 2).unwrap();
        assert_eq!(
            plan.authorize_execution(NOW + 100),
            Err(ChainError::Unauthorized)
        );
        assert!(ChainWritePlan::new(
            "plan-2".into(),
            ChainNetwork::Celo,
            ChainWriteAction::RevokeAttestation,
            "eas-target".into(),
            HASH.into(),
            "idem-2".into(),
            "requester".into(),
            NOW,
            NOW
        )
        .is_err());
    }
}
