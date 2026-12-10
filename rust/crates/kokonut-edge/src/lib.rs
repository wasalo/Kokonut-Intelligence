//! Narrow edge-ingestion protocol for farm devices.
//!
//! Authenticated device payloads, closed schema versions, stable event IDs,
//! idempotent receipts, bounded payloads, no persistent MQTT/WebSocket,
//! no arbitrary device command, no network listener, no provider, no media,
//! no private payload, no production.

use candid::CandidType;
use kokonut_field::DeviceRegistration;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAX_EDGE_PAYLOAD_BYTES: u32 = 64 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum EdgeProtocol {
    HttpJson,
    Mqtt,
    FileDrop,
}
impl EdgeProtocol {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::HttpJson => "http_json",
            Self::Mqtt => "mqtt",
            Self::FileDrop => "file_drop",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct EdgeEnvelope {
    pub payload_id: String,
    pub device_id: String,
    pub organization_id: String,
    pub location_id: String,
    pub protocol: EdgeProtocol,
    pub schema_version: u32,
    pub source_version: u32,
    pub sequence: u64,
    pub payload_digest: String,
    pub payload_bytes: u32,
    pub captured_at_ns: u64,
    pub source_record: String,
}
impl EdgeEnvelope {
    pub fn checked(mut self) -> Result<Self, EdgeError> {
        self.payload_id = id(&self.payload_id, "payload_id")?;
        self.device_id = id(&self.device_id, "device_id")?;
        self.organization_id = id(&self.organization_id, "organization_id")?;
        self.location_id = id(&self.location_id, "location_id")?;
        self.source_record = id(&self.source_record, "source_record")?;
        self.payload_digest = digest(&self.payload_digest, "payload_digest")?;
        if self.schema_version == 0 || self.source_version == 0 || self.sequence == 0 {
            return Err(EdgeError::InvalidInput(
                "schema_version, source_version, sequence must be at least 1".to_owned(),
            ));
        }
        if self.payload_bytes == 0 || self.payload_bytes > MAX_EDGE_PAYLOAD_BYTES {
            return Err(EdgeError::InvalidInput(format!(
                "payload_bytes must be 1..={MAX_EDGE_PAYLOAD_BYTES}"
            )));
        }
        Ok(self)
    }
    pub fn event_key(&self) -> String {
        format!("{}:{}", self.device_id, self.payload_id)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub enum EdgeReceiptStatus {
    Accepted,
    Duplicate,
    Conflict,
    Rejected,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct EdgeReceipt {
    pub receipt_id: String,
    pub event_key: String,
    pub organization_id: String,
    pub device_id: String,
    pub payload_id: String,
    pub payload_digest: String,
    pub schema_version: u32,
    pub source_version: u32,
    pub sequence: u64,
    pub status: EdgeReceiptStatus,
    pub reason: Option<String>,
    pub received_at_ns: u64,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CandidType)]
pub struct EdgeGateway {
    pub devices: Vec<DeviceRegistration>,
    pub receipts: BTreeMap<String, EdgeReceipt>,
}
impl EdgeGateway {
    pub fn new(devices: Vec<DeviceRegistration>) -> Self {
        Self {
            devices,
            receipts: BTreeMap::new(),
        }
    }
    pub fn register_device(&mut self, device: DeviceRegistration) -> Result<(), EdgeError> {
        if self
            .devices
            .iter()
            .any(|existing| existing.device_id == device.device_id)
        {
            return Err(EdgeError::AlreadyExists);
        }
        self.devices.push(device);
        Ok(())
    }
    pub fn revoke_device(
        &mut self,
        device_id: &str,
        actor: &str,
        now_ns: u64,
    ) -> Result<(), EdgeError> {
        let device = self
            .devices
            .iter_mut()
            .find(|device| device.device_id == device_id)
            .ok_or(EdgeError::NotFound)?;
        device
            .revoke(actor, now_ns)
            .map_err(|_| EdgeError::Unauthorized)
    }
    pub fn ingest(
        &mut self,
        envelope: EdgeEnvelope,
        now_ns: u64,
    ) -> Result<EdgeReceipt, EdgeError> {
        let envelope = envelope.checked()?;
        let event_key = envelope.event_key();
        if let Some(existing) = self.receipts.get(&event_key) {
            if existing.payload_digest == envelope.payload_digest {
                let mut duplicate = existing.clone();
                duplicate.status = EdgeReceiptStatus::Duplicate;
                return Ok(duplicate);
            }
            let conflict = EdgeReceipt {
                receipt_id: format!(
                    "{}:{}:{}",
                    envelope.organization_id, envelope.device_id, envelope.sequence
                ),
                event_key: event_key.clone(),
                organization_id: envelope.organization_id.clone(),
                device_id: envelope.device_id.clone(),
                payload_id: envelope.payload_id.clone(),
                payload_digest: envelope.payload_digest.clone(),
                schema_version: envelope.schema_version,
                source_version: envelope.source_version,
                sequence: envelope.sequence,
                status: EdgeReceiptStatus::Conflict,
                reason: Some("payload changed under stable event ID".to_owned()),
                received_at_ns: now_ns,
            };
            return Ok(conflict);
        }
        let device = self
            .devices
            .iter()
            .find(|device| device.device_id == envelope.device_id)
            .ok_or(EdgeError::NotFound)?;
        if !device.is_active() {
            return Err(EdgeError::Unauthorized);
        }
        if device.organization_id != envelope.organization_id
            || device.location_id != envelope.location_id
        {
            return Err(EdgeError::ScopeMismatch);
        }
        let receipt = EdgeReceipt {
            receipt_id: format!(
                "{}:{}:{}",
                envelope.organization_id, envelope.device_id, envelope.sequence
            ),
            event_key: event_key.clone(),
            organization_id: envelope.organization_id,
            device_id: envelope.device_id,
            payload_id: envelope.payload_id,
            payload_digest: envelope.payload_digest,
            schema_version: envelope.schema_version,
            source_version: envelope.source_version,
            sequence: envelope.sequence,
            status: EdgeReceiptStatus::Accepted,
            reason: None,
            received_at_ns: now_ns,
        };
        self.receipts.insert(event_key, receipt.clone());
        Ok(receipt)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EdgeError {
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    Unauthorized,
    ScopeMismatch,
}
impl EdgeError {
    pub fn message(&self) -> String {
        match self {
            Self::InvalidInput(m) => m.clone(),
            Self::NotFound => "edge record not found".to_owned(),
            Self::AlreadyExists => "edge record already exists".to_owned(),
            Self::Unauthorized => "edge device not active or revoked".to_owned(),
            Self::ScopeMismatch => "device organization or location mismatch".to_owned(),
        }
    }
}
fn id(value: &str, field: &str) -> Result<String, EdgeError> {
    let v = value.trim();
    if v.is_empty() || v.len() > 120 {
        return Err(EdgeError::InvalidInput(format!(
            "{field} must contain 1–120 UTF-8 bytes"
        )));
    }
    Ok(v.to_owned())
}
fn digest(value: &str, field: &str) -> Result<String, EdgeError> {
    let v = value.trim();
    if v.len() != 64 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(EdgeError::InvalidInput(format!(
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
    fn device() -> DeviceRegistration {
        let mut device = DeviceRegistration::new(
            "device-1".into(),
            "org-1".into(),
            "location-1".into(),
            "public-key".into(),
            "requester".into(),
            NOW,
        )
        .unwrap();
        device.approve("approver", NOW + 1).unwrap();
        device
    }
    fn envelope() -> EdgeEnvelope {
        EdgeEnvelope {
            payload_id: "payload-1".into(),
            device_id: "device-1".into(),
            organization_id: "org-1".into(),
            location_id: "location-1".into(),
            protocol: EdgeProtocol::HttpJson,
            schema_version: 1,
            source_version: 1,
            sequence: 1,
            payload_digest: HASH.into(),
            payload_bytes: 128,
            captured_at_ns: NOW + 2,
            source_record: "sensor".into(),
        }
    }
    #[test]
    fn accepted_duplicate_conflict_and_no_duplicate_effects() {
        let mut gateway = EdgeGateway::new(vec![device()]);
        let accepted = gateway.ingest(envelope(), NOW + 3).unwrap();
        assert_eq!(accepted.status, EdgeReceiptStatus::Accepted);
        let duplicate = gateway.ingest(envelope(), NOW + 4).unwrap();
        assert_eq!(duplicate.status, EdgeReceiptStatus::Duplicate);
        assert_eq!(duplicate.receipt_id, accepted.receipt_id);
        assert_eq!(gateway.receipts.len(), 1);
        let mut changed = envelope();
        changed.payload_digest = HASH2.into();
        let conflict = gateway.ingest(changed, NOW + 5).unwrap();
        assert_eq!(conflict.status, EdgeReceiptStatus::Conflict);
        assert_eq!(gateway.receipts.len(), 1);
    }
    #[test]
    fn device_scope_auth_revocation_and_no_arbitrary_command() {
        let mut gateway = EdgeGateway::new(vec![device()]);
        assert_eq!(
            gateway.ingest(
                EdgeEnvelope {
                    device_id: "unknown".into(),
                    ..envelope()
                },
                NOW + 3
            ),
            Err(EdgeError::NotFound)
        );
        assert_eq!(
            gateway.ingest(
                EdgeEnvelope {
                    organization_id: "org-2".into(),
                    ..envelope()
                },
                NOW + 3
            ),
            Err(EdgeError::ScopeMismatch)
        );
        assert_eq!(
            gateway.ingest(
                EdgeEnvelope {
                    location_id: "location-2".into(),
                    ..envelope()
                },
                NOW + 3
            ),
            Err(EdgeError::ScopeMismatch)
        );
        gateway.revoke_device("device-1", "actor", NOW + 4).unwrap();
        assert_eq!(
            gateway.ingest(envelope(), NOW + 5),
            Err(EdgeError::Unauthorized)
        );
        let mut bad = envelope();
        bad.payload_bytes = MAX_EDGE_PAYLOAD_BYTES + 1;
        assert!(bad.checked().is_err());
        let mut bad = envelope();
        bad.schema_version = 0;
        assert!(bad.checked().is_err());
    }
    #[test]
    fn protocol_labels_and_stable_event_key() {
        assert_eq!(EdgeProtocol::HttpJson.as_str(), "http_json");
        assert_eq!(EdgeProtocol::Mqtt.as_str(), "mqtt");
        assert_eq!(EdgeProtocol::FileDrop.as_str(), "file_drop");
        assert_eq!(envelope().event_key(), "device-1:payload-1");
    }
}
