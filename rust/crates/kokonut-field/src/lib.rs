//! Field/Delphi client protocol: device identity, consent, offline queue,
//! deterministic dedupe + sync receipts. No network, no binary media, no
//! plaintext private payload, no production.
//!
//! `FieldCollector` holds ciphertext/payload digests only. Consent is explicit
//! + scoped + expiring + revocable. Device registration requires independent
//!   human approval. Sync receipts bind device, capture, payload digest,
//!   source version, and tenant. Replays are idempotent and changed payloads
//!   conflict. No arbitrary device command, no MQTT/WebSocket, no media.

use candid::CandidType;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum DeviceStatus {
    Pending,
    Active,
    Revoked,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct DeviceRegistration {
    pub device_id: String,
    pub organization_id: String,
    pub location_id: String,
    pub public_key: String,
    pub status: DeviceStatus,
    pub requested_by: String,
    pub approved_by: Option<String>,
    pub registered_at_ns: u64,
    pub approved_at_ns: Option<u64>,
    pub revoked_at_ns: Option<u64>,
}
impl DeviceRegistration {
    pub fn new(
        device_id: String,
        organization_id: String,
        location_id: String,
        public_key: String,
        requested_by: String,
        now_ns: u64,
    ) -> Result<Self, FieldError> {
        Ok(Self {
            device_id: id(&device_id, "device_id")?,
            organization_id: id(&organization_id, "organization_id")?,
            location_id: id(&location_id, "location_id")?,
            public_key: id(&public_key, "public_key")?,
            status: DeviceStatus::Pending,
            requested_by: id(&requested_by, "requested_by")?,
            approved_by: None,
            registered_at_ns: now_ns,
            approved_at_ns: None,
            revoked_at_ns: None,
        })
    }
    pub fn approve(&mut self, approver: &str, now_ns: u64) -> Result<(), FieldError> {
        let approver = id(approver, "approver")?;
        if approver == self.requested_by {
            return Err(FieldError::SelfApproval);
        }
        if self.status != DeviceStatus::Pending {
            return Err(FieldError::InvalidTransition {
                from: format_device_status(self.status),
                to: "active",
            });
        }
        self.status = DeviceStatus::Active;
        self.approved_by = Some(approver);
        self.approved_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn revoke(&mut self, actor: &str, now_ns: u64) -> Result<(), FieldError> {
        let _ = id(actor, "actor")?;
        if self.status != DeviceStatus::Active {
            return Err(FieldError::InvalidTransition {
                from: format_device_status(self.status),
                to: "revoked",
            });
        }
        self.status = DeviceStatus::Revoked;
        self.revoked_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn is_active(&self) -> bool {
        self.status == DeviceStatus::Active
    }
}
fn format_device_status(status: DeviceStatus) -> &'static str {
    match status {
        DeviceStatus::Pending => "pending",
        DeviceStatus::Active => "active",
        DeviceStatus::Revoked => "revoked",
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum ConsentStatus {
    Pending,
    Granted,
    Withdrawn,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct ConsentGrant {
    pub consent_id: String,
    pub organization_id: String,
    pub participant_id: String,
    pub purpose: String,
    pub scope: String,
    pub status: ConsentStatus,
    pub granted_at_ns: Option<u64>,
    pub expires_at_ns: Option<u64>,
    pub revoked_at_ns: Option<u64>,
}
impl ConsentGrant {
    pub fn new(
        consent_id: String,
        organization_id: String,
        participant_id: String,
        purpose: String,
        scope: String,
    ) -> Result<Self, FieldError> {
        Ok(Self {
            consent_id: id(&consent_id, "consent_id")?,
            organization_id: id(&organization_id, "organization_id")?,
            participant_id: id(&participant_id, "participant_id")?,
            purpose: text(&purpose, "purpose", 1024)?,
            scope: id(&scope, "scope")?,
            status: ConsentStatus::Pending,
            granted_at_ns: None,
            expires_at_ns: None,
            revoked_at_ns: None,
        })
    }
    pub fn grant(&mut self, now_ns: u64, expires_at_ns: Option<u64>) -> Result<(), FieldError> {
        if self.status != ConsentStatus::Pending {
            return Err(FieldError::InvalidTransition {
                from: format_consent_status(self.status),
                to: "granted",
            });
        }
        if let Some(expires) = expires_at_ns {
            if expires <= now_ns {
                return Err(FieldError::InvalidInput(
                    "expiry must be after grant time".to_owned(),
                ));
            }
        }
        self.status = ConsentStatus::Granted;
        self.granted_at_ns = Some(now_ns);
        self.expires_at_ns = expires_at_ns;
        Ok(())
    }
    pub fn revoke(&mut self, now_ns: u64) -> Result<(), FieldError> {
        if self.status != ConsentStatus::Granted {
            return Err(FieldError::InvalidTransition {
                from: format_consent_status(self.status),
                to: "withdrawn",
            });
        }
        self.status = ConsentStatus::Withdrawn;
        self.revoked_at_ns = Some(now_ns);
        Ok(())
    }
    pub fn is_valid_at(&self, organization_id: &str, participant_id: &str, now_ns: u64) -> bool {
        self.status == ConsentStatus::Granted
            && self.organization_id == organization_id
            && self.participant_id == participant_id
            && self.granted_at_ns.is_some_and(|granted| granted <= now_ns)
            && self.expires_at_ns.is_none_or(|expires| now_ns < expires)
    }
}
fn format_consent_status(status: ConsentStatus) -> &'static str {
    match status {
        ConsentStatus::Pending => "pending",
        ConsentStatus::Granted => "granted",
        ConsentStatus::Withdrawn => "withdrawn",
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct OfflineCapture {
    pub capture_id: String,
    pub device_id: String,
    pub organization_id: String,
    pub location_id: String,
    pub participant_id: String,
    pub consent_id: String,
    pub observation_id: String,
    pub payload_digest: String,
    pub sequence: u64,
    pub captured_at_ns: u64,
    pub schema_version: u32,
    pub source_version: u32,
}
impl OfflineCapture {
    pub fn checked(mut self) -> Result<Self, FieldError> {
        self.capture_id = id(&self.capture_id, "capture_id")?;
        self.device_id = id(&self.device_id, "device_id")?;
        self.organization_id = id(&self.organization_id, "organization_id")?;
        self.location_id = id(&self.location_id, "location_id")?;
        self.participant_id = id(&self.participant_id, "participant_id")?;
        self.consent_id = id(&self.consent_id, "consent_id")?;
        self.observation_id = id(&self.observation_id, "observation_id")?;
        self.payload_digest = digest(&self.payload_digest, "payload_digest")?;
        if self.sequence == 0 || self.schema_version == 0 || self.source_version == 0 {
            return Err(FieldError::InvalidInput(
                "sequence, schema_version, source_version must be at least 1".to_owned(),
            ));
        }
        Ok(self)
    }
    pub fn dedupe_key(&self) -> String {
        format!("{}:{}", self.device_id, self.capture_id)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum SyncStatus {
    Accepted,
    Duplicate,
    Conflict,
    Rejected,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct SyncReceipt {
    pub receipt_id: String,
    pub organization_id: String,
    pub device_id: String,
    pub capture_id: String,
    pub observation_id: String,
    pub payload_digest: String,
    pub sequence: u64,
    pub source_version: u32,
    pub status: SyncStatus,
    pub reason: Option<String>,
    pub received_at_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct SyncBatch {
    pub batch_id: String,
    pub organization_id: String,
    pub device_id: String,
    pub source_version: u32,
    pub captures: Vec<OfflineCapture>,
}
impl SyncBatch {
    pub fn checked(mut self) -> Result<Self, FieldError> {
        self.batch_id = id(&self.batch_id, "batch_id")?;
        self.organization_id = id(&self.organization_id, "organization_id")?;
        self.device_id = id(&self.device_id, "device_id")?;
        if self.source_version == 0 {
            return Err(FieldError::InvalidInput(
                "source_version must be at least 1".to_owned(),
            ));
        }
        if self.captures.len() > 1000 {
            return Err(FieldError::InvalidInput("too many captures".to_owned()));
        }
        let mut captures = Vec::new();
        for capture in self.captures {
            captures.push(capture.checked()?);
        }
        self.captures = captures;
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct OfflineQueue {
    pub devices: Vec<DeviceRegistration>,
    pub consents: Vec<ConsentGrant>,
    pub captures: Vec<OfflineCapture>,
    pub receipts: Vec<SyncReceipt>,
}
impl OfflineQueue {
    pub fn new() -> Self {
        Self {
            devices: Vec::new(),
            consents: Vec::new(),
            captures: Vec::new(),
            receipts: Vec::new(),
        }
    }
    pub fn register_device(&mut self, device: DeviceRegistration) -> Result<(), FieldError> {
        if self
            .devices
            .iter()
            .any(|existing| existing.device_id == device.device_id)
        {
            return Err(FieldError::AlreadyExists);
        }
        self.devices.push(device);
        Ok(())
    }
    pub fn approve_device(
        &mut self,
        device_id: &str,
        approver: &str,
        now_ns: u64,
    ) -> Result<(), FieldError> {
        let device = self
            .devices
            .iter_mut()
            .find(|device| device.device_id == device_id)
            .ok_or(FieldError::NotFound)?;
        device.approve(approver, now_ns)
    }
    pub fn revoke_device(
        &mut self,
        device_id: &str,
        actor: &str,
        now_ns: u64,
    ) -> Result<(), FieldError> {
        let device = self
            .devices
            .iter_mut()
            .find(|device| device.device_id == device_id)
            .ok_or(FieldError::NotFound)?;
        device.revoke(actor, now_ns)
    }
    pub fn add_consent(&mut self, consent: ConsentGrant) -> Result<(), FieldError> {
        if self
            .consents
            .iter()
            .any(|existing| existing.consent_id == consent.consent_id)
        {
            return Err(FieldError::AlreadyExists);
        }
        self.consents.push(consent);
        Ok(())
    }
    pub fn grant_consent(
        &mut self,
        consent_id: &str,
        now_ns: u64,
        expires_at_ns: Option<u64>,
    ) -> Result<(), FieldError> {
        let consent = self
            .consents
            .iter_mut()
            .find(|consent| consent.consent_id == consent_id)
            .ok_or(FieldError::NotFound)?;
        consent.grant(now_ns, expires_at_ns)
    }
    pub fn revoke_consent(&mut self, consent_id: &str, now_ns: u64) -> Result<(), FieldError> {
        let consent = self
            .consents
            .iter_mut()
            .find(|consent| consent.consent_id == consent_id)
            .ok_or(FieldError::NotFound)?;
        consent.revoke(now_ns)
    }
    fn device(&self, device_id: &str) -> Result<&DeviceRegistration, FieldError> {
        self.devices
            .iter()
            .find(|device| device.device_id == device_id)
            .ok_or(FieldError::NotFound)
    }
    fn consent(&self, consent_id: &str) -> Result<&ConsentGrant, FieldError> {
        self.consents
            .iter()
            .find(|consent| consent.consent_id == consent_id)
            .ok_or(FieldError::NotFound)
    }
    pub fn enqueue(&mut self, capture: OfflineCapture) -> Result<(), FieldError> {
        let capture = capture.checked()?;
        let device = self.device(&capture.device_id)?;
        if !device.is_active() {
            return Err(FieldError::Unauthorized);
        }
        if device.organization_id != capture.organization_id
            || device.location_id != capture.location_id
        {
            return Err(FieldError::InvalidInput("device scope mismatch".to_owned()));
        }
        let consent = self.consent(&capture.consent_id)?;
        if !consent.is_valid_at(
            &capture.organization_id,
            &capture.participant_id,
            capture.captured_at_ns,
        ) {
            return Err(FieldError::ConsentRequired);
        }
        if self.captures.iter().any(|existing| {
            existing.capture_id == capture.capture_id
                || existing.dedupe_key() == capture.dedupe_key()
        }) {
            return Err(FieldError::AlreadyExists);
        }
        if let Some(max_sequence) = self
            .captures
            .iter()
            .filter(|existing| existing.device_id == capture.device_id)
            .map(|existing| existing.sequence)
            .max()
        {
            if capture.sequence <= max_sequence {
                return Err(FieldError::InvalidInput(
                    "capture sequence must increase per device".to_owned(),
                ));
            }
        }
        self.captures.push(capture);
        Ok(())
    }
    pub fn sync(&mut self, batch: SyncBatch, now_ns: u64) -> Result<Vec<SyncReceipt>, FieldError> {
        let batch = batch.checked()?;
        let mut receipts = Vec::new();
        for capture in batch.captures {
            let receipt_id = format!(
                "{}:{}:{}",
                batch.organization_id, batch.device_id, capture.sequence
            );
            if let Some(existing) = self
                .receipts
                .iter()
                .find(|receipt| receipt.receipt_id == receipt_id)
            {
                if existing.payload_digest == capture.payload_digest {
                    receipts.push(SyncReceipt {
                        status: SyncStatus::Duplicate,
                        ..existing.clone()
                    });
                } else {
                    receipts.push(SyncReceipt {
                        receipt_id: receipt_id.clone(),
                        organization_id: batch.organization_id.clone(),
                        device_id: batch.device_id.clone(),
                        capture_id: capture.capture_id.clone(),
                        observation_id: capture.observation_id.clone(),
                        payload_digest: capture.payload_digest.clone(),
                        sequence: capture.sequence,
                        source_version: batch.source_version,
                        status: SyncStatus::Conflict,
                        reason: Some("payload changed".to_owned()),
                        received_at_ns: now_ns,
                    });
                }
                continue;
            }
            let device = self.device(&batch.device_id)?;
            if !device.is_active() || device.organization_id != batch.organization_id {
                return Err(FieldError::Unauthorized);
            }
            let consent = self.consent(&capture.consent_id)?;
            if !consent.is_valid_at(&capture.organization_id, &capture.participant_id, now_ns) {
                let receipt = SyncReceipt {
                    receipt_id: receipt_id.clone(),
                    organization_id: batch.organization_id.clone(),
                    device_id: batch.device_id.clone(),
                    capture_id: capture.capture_id.clone(),
                    observation_id: capture.observation_id.clone(),
                    payload_digest: capture.payload_digest.clone(),
                    sequence: capture.sequence,
                    source_version: batch.source_version,
                    status: SyncStatus::Rejected,
                    reason: Some("consent missing or expired".to_owned()),
                    received_at_ns: now_ns,
                };
                self.receipts.push(receipt.clone());
                receipts.push(receipt);
                continue;
            }
            if capture.organization_id != batch.organization_id
                || capture.device_id != batch.device_id
            {
                return Err(FieldError::InvalidInput(
                    "capture/batch scope mismatch".to_owned(),
                ));
            }
            if let Some(existing) = self
                .captures
                .iter()
                .find(|existing| existing.dedupe_key() == capture.dedupe_key())
            {
                let status = if existing.payload_digest == capture.payload_digest {
                    SyncStatus::Duplicate
                } else {
                    SyncStatus::Conflict
                };
                let receipt = SyncReceipt {
                    receipt_id: receipt_id.clone(),
                    organization_id: batch.organization_id.clone(),
                    device_id: batch.device_id.clone(),
                    capture_id: capture.capture_id.clone(),
                    observation_id: capture.observation_id.clone(),
                    payload_digest: capture.payload_digest.clone(),
                    sequence: capture.sequence,
                    source_version: batch.source_version,
                    status,
                    reason: if status == SyncStatus::Conflict {
                        Some("payload changed".to_owned())
                    } else {
                        None
                    },
                    received_at_ns: now_ns,
                };
                self.receipts.push(receipt.clone());
                receipts.push(receipt);
                continue;
            }
            let receipt = SyncReceipt {
                receipt_id: receipt_id.clone(),
                organization_id: batch.organization_id.clone(),
                device_id: batch.device_id.clone(),
                capture_id: capture.capture_id.clone(),
                observation_id: capture.observation_id.clone(),
                payload_digest: capture.payload_digest.clone(),
                sequence: capture.sequence,
                source_version: batch.source_version,
                status: SyncStatus::Accepted,
                reason: None,
                received_at_ns: now_ns,
            };
            self.captures.push(capture);
            self.receipts.push(receipt.clone());
            receipts.push(receipt);
        }
        Ok(receipts)
    }
}
impl Default for OfflineQueue {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FieldError {
    InvalidInput(String),
    InvalidTransition {
        from: &'static str,
        to: &'static str,
    },
    AlreadyExists,
    NotFound,
    Unauthorized,
    SelfApproval,
    ConsentRequired,
}
impl FieldError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::InvalidTransition { from, to } => {
                format!("field transition {from}->{to} is not allowed")
            }
            Self::AlreadyExists => "already exists".to_owned(),
            Self::NotFound => "not found".to_owned(),
            Self::Unauthorized => "unauthorized".to_owned(),
            Self::SelfApproval => "requester cannot approve own device".to_owned(),
            Self::ConsentRequired => "valid consent required".to_owned(),
        }
    }
}
fn id(value: &str, field: &str) -> Result<String, FieldError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 120 {
        return Err(FieldError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn text(value: &str, field: &str, max: usize) -> Result<String, FieldError> {
    let v = value.trim();
    if v.is_empty() || v.len() > max {
        return Err(FieldError::InvalidInput(format!(
            "{field} must contain 1–{max} UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn digest(value: &str, field: &str) -> Result<String, FieldError> {
    let v = value.trim();
    if v.len() != 64 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(FieldError::InvalidInput(format!(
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
    fn queue() -> OfflineQueue {
        let mut queue = OfflineQueue::new();
        let device = DeviceRegistration::new(
            "device-1".into(),
            "org-1".into(),
            "location-1".into(),
            "device-public-key".into(),
            "requester".into(),
            NOW,
        )
        .unwrap();
        queue.register_device(device).unwrap();
        queue
            .approve_device("device-1", "approver", NOW + 1)
            .unwrap();
        let mut consent = ConsentGrant::new(
            "consent-1".into(),
            "org-1".into(),
            "participant-1".into(),
            "field observation".into(),
            "observation".into(),
        )
        .unwrap();
        consent.grant(NOW + 1, Some(NOW + 1000)).unwrap();
        queue.add_consent(consent).unwrap();
        queue
    }
    fn capture(sequence: u64) -> OfflineCapture {
        OfflineCapture {
            capture_id: format!("capture-{sequence}"),
            device_id: "device-1".into(),
            organization_id: "org-1".into(),
            location_id: "location-1".into(),
            participant_id: "participant-1".into(),
            consent_id: "consent-1".into(),
            observation_id: format!("observation-{sequence}"),
            payload_digest: HASH.into(),
            sequence,
            captured_at_ns: NOW + 10,
            schema_version: 1,
            source_version: 1,
        }
    }
    #[test]
    fn device_registration_requires_independent_approval_and_revocation() {
        let mut queue = OfflineQueue::new();
        let device = DeviceRegistration::new(
            "device-1".into(),
            "org-1".into(),
            "location-1".into(),
            "pk".into(),
            "requester".into(),
            NOW,
        )
        .unwrap();
        queue.register_device(device).unwrap();
        assert!(matches!(
            queue.approve_device("device-1", "requester", NOW + 1),
            Err(FieldError::SelfApproval)
        ));
        queue
            .approve_device("device-1", "approver", NOW + 1)
            .unwrap();
        assert!(queue.devices[0].is_active());
        queue.revoke_device("device-1", "actor", NOW + 2).unwrap();
        assert_eq!(queue.devices[0].status, DeviceStatus::Revoked);
    }
    #[test]
    fn consent_required_and_expiry_scope_and_revocation_enforced() {
        let mut queue = queue();
        let mut missing_consent_capture = capture(1);
        missing_consent_capture.consent_id = "missing".into();
        assert_eq!(
            queue.enqueue(missing_consent_capture),
            Err(FieldError::NotFound)
        );
        let capture_record = capture(1);
        queue.enqueue(capture_record).unwrap();
        queue.revoke_consent("consent-1", NOW + 20).unwrap();
        assert_eq!(queue.enqueue(capture(2)), Err(FieldError::ConsentRequired));
        let mut expired = ConsentGrant::new(
            "consent-2".into(),
            "org-1".into(),
            "participant-1".into(),
            "field".into(),
            "observation".into(),
        )
        .unwrap();
        expired.grant(NOW + 1, Some(NOW + 10)).unwrap();
        assert!(!expired.is_valid_at("org-1", "participant-1", NOW + 10));
        assert!(expired.is_valid_at("org-1", "participant-1", NOW + 9));
    }
    #[test]
    fn enqueue_sequence_scope_and_duplicate_protection() {
        let mut queue = queue();
        queue.enqueue(capture(1)).unwrap();
        assert!(matches!(
            queue.enqueue(capture(1)),
            Err(FieldError::AlreadyExists)
        ));
        assert!(queue.enqueue(capture(1)).is_err());
        assert!(queue.enqueue(capture(0)).is_err());
        let mut wrong_device = capture(2);
        wrong_device.device_id = "device-2".into();
        assert_eq!(queue.enqueue(wrong_device), Err(FieldError::NotFound));
        let mut wrong_location = capture(2);
        wrong_location.location_id = "location-2".into();
        assert_eq!(
            queue.enqueue(wrong_location),
            Err(FieldError::InvalidInput("device scope mismatch".to_owned()))
        );
    }
    #[test]
    fn sync_exact_duplicate_changed_payload_conflict_and_replay_receipt() {
        let mut queue = queue();
        let first = queue
            .sync(
                SyncBatch {
                    batch_id: "batch-1".into(),
                    organization_id: "org-1".into(),
                    device_id: "device-1".into(),
                    source_version: 1,
                    captures: vec![capture(1), capture(2)],
                },
                NOW + 20,
            )
            .unwrap();
        assert!(first
            .iter()
            .all(|receipt| receipt.status == SyncStatus::Accepted));
        assert_eq!(first.len(), 2);
        let replay = queue
            .sync(
                SyncBatch {
                    batch_id: "batch-1".into(),
                    organization_id: "org-1".into(),
                    device_id: "device-1".into(),
                    source_version: 1,
                    captures: vec![capture(1), capture(2)],
                },
                NOW + 21,
            )
            .unwrap();
        assert!(replay
            .iter()
            .all(|receipt| receipt.status == SyncStatus::Duplicate));
        assert_eq!(replay[0].payload_digest, first[0].payload_digest);
        assert_eq!(queue.receipts.len(), 2);
        let mut changed = capture(1);
        changed.payload_digest = HASH2.into();
        let conflict = queue
            .sync(
                SyncBatch {
                    batch_id: "batch-2".into(),
                    organization_id: "org-1".into(),
                    device_id: "device-1".into(),
                    source_version: 1,
                    captures: vec![changed],
                },
                NOW + 22,
            )
            .unwrap();
        assert_eq!(conflict[0].status, SyncStatus::Conflict);
        assert_eq!(conflict[0].reason.as_deref(), Some("payload changed"));
        assert_eq!(queue.captures.len(), 2);
    }
    #[test]
    fn revoked_device_and_consent_block_future_sync_and_batch_scope() {
        let mut queue = queue();
        queue.revoke_consent("consent-1", NOW + 20).unwrap();
        let receipt = queue
            .sync(
                SyncBatch {
                    batch_id: "batch-1".into(),
                    organization_id: "org-1".into(),
                    device_id: "device-1".into(),
                    source_version: 1,
                    captures: vec![capture(1)],
                },
                NOW + 21,
            )
            .unwrap();
        assert_eq!(receipt[0].status, SyncStatus::Rejected);
        assert_eq!(
            receipt[0].reason.as_deref(),
            Some("consent missing or expired")
        );
        let mut other = queue;
        other.revoke_device("device-1", "actor", NOW + 22).unwrap();
        assert_eq!(
            other.sync(
                SyncBatch {
                    batch_id: "batch-2".into(),
                    organization_id: "org-1".into(),
                    device_id: "device-1".into(),
                    source_version: 1,
                    captures: vec![capture(2)]
                },
                NOW + 23
            ),
            Err(FieldError::Unauthorized)
        );
    }
}
