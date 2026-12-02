use std::{cell::RefCell, io::Cursor};

use candid::{CandidType, Principal};
use ic_cdk::{api, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    storable::Bound,
    DefaultMemoryImpl, StableBTreeMap, StableCell, Storable,
};
use kokonut_identity::{
    AuditEvent, Membership as StoredMembership, MembershipRole, Organization as StoredOrganization,
    OrganizationCreatedReceipt, Profile as StoredProfile,
};
use kokonut_policy::may_read_organization;
use serde::{de::DeserializeOwned, Deserialize, Serialize};

type Memory = VirtualMemory<DefaultMemoryImpl>;
const RECORD_VERSION: u16 = 1;
const MAX_STABLE_RECORD_BYTES: usize = 64 * 1024;
const MAX_NAME_BYTES: usize = 120;
const MAX_IDEMPOTENCY_KEY_BYTES: usize = 128;

// Stable memory IDs are durable schema. Never reuse or renumber an allocated ID.
mod memory_id {
    pub const PROFILES: u8 = 0;
    pub const ORGANIZATIONS: u8 = 1;
    pub const MEMBERSHIPS: u8 = 2;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 3;
    pub const AUDIT_EVENTS: u8 = 4;
    pub const ORGANIZATION_COUNTER: u8 = 5;
    pub const AUDIT_COUNTER: u8 = 6;
}

#[derive(CandidType, Deserialize, Debug)]
pub struct Profile {
    pub principal_id: Principal,
    pub created_at_ns: u64,
}

#[derive(CandidType, Deserialize, Debug)]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub owner: Principal,
    pub created_at_ns: u64,
}

#[derive(CandidType, Deserialize, Debug)]
pub struct Membership {
    pub organization_id: String,
    pub principal_id: Principal,
    pub role: String,
    pub created_at_ns: u64,
}

#[derive(CandidType, Deserialize, Debug)]
pub enum CoreError {
    AnonymousCaller,
    InvalidInput(String),
    NotFound,
    AlreadyExists,
    IdempotencyConflict,
    StorageError,
    UnsupportedRecordVersion(u16),
}

type ApiResult<T> = Result<T, CoreError>;

#[derive(Serialize, Deserialize)]
struct RecordEnvelope<T> {
    version: u16,
    payload: T,
}

#[derive(Clone)]
struct StableBytes(Vec<u8>);

impl Storable for StableBytes {
    fn to_bytes(&self) -> std::borrow::Cow<'_, [u8]> {
        std::borrow::Cow::Borrowed(&self.0)
    }

    fn from_bytes(bytes: std::borrow::Cow<'_, [u8]>) -> Self {
        Self(bytes.into_owned())
    }

    fn into_bytes(self) -> Vec<u8> {
        self.0
    }

    const BOUND: Bound = Bound::Bounded {
        max_size: MAX_STABLE_RECORD_BYTES as u32,
        is_fixed_size: false,
    };
}

thread_local! {
    static MEMORY_MANAGER: RefCell<MemoryManager<DefaultMemoryImpl>> =
        RefCell::new(MemoryManager::init(DefaultMemoryImpl::default()));

    static PROFILES: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::PROFILES))))
    );
    static ORGANIZATIONS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::ORGANIZATIONS))))
    );
    static MEMBERSHIPS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::MEMBERSHIPS))))
    );
    static IDEMPOTENCY_RECEIPTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::IDEMPOTENCY_RECEIPTS))))
    );
    static AUDIT_EVENTS: RefCell<StableBTreeMap<String, StableBytes, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableBTreeMap::init(manager.borrow().get(MemoryId::new(memory_id::AUDIT_EVENTS))))
    );
    static ORGANIZATION_COUNTER: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::ORGANIZATION_COUNTER)), 0))
    );
    static AUDIT_COUNTER: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::AUDIT_COUNTER)), 0))
    );
}

fn encode<T: Serialize>(payload: &T) -> ApiResult<Vec<u8>> {
    let envelope = RecordEnvelope {
        version: RECORD_VERSION,
        payload,
    };
    let mut bytes = Vec::new();
    ciborium::ser::into_writer(&envelope, &mut bytes).map_err(|_| CoreError::StorageError)?;
    if bytes.len() > MAX_STABLE_RECORD_BYTES {
        return Err(CoreError::StorageError);
    }
    Ok(bytes)
}

fn decode<T: DeserializeOwned>(bytes: &[u8]) -> ApiResult<T> {
    let envelope: RecordEnvelope<T> =
        ciborium::de::from_reader(Cursor::new(bytes)).map_err(|_| CoreError::StorageError)?;
    if envelope.version != RECORD_VERSION {
        return Err(CoreError::UnsupportedRecordVersion(envelope.version));
    }
    Ok(envelope.payload)
}

fn authenticated_caller() -> ApiResult<Principal> {
    let caller = api::msg_caller();
    if caller == Principal::anonymous() {
        return Err(CoreError::AnonymousCaller);
    }
    Ok(caller)
}

fn membership_key(organization_id: &str, principal: Principal) -> String {
    format!("{organization_id}:{}", principal.to_text())
}

fn audit_key(sequence: u64) -> String {
    format!("{sequence:020}")
}

fn to_profile(profile: StoredProfile) -> Profile {
    Profile {
        principal_id: profile.principal,
        created_at_ns: profile.created_at_ns,
    }
}

fn to_organization(organization: StoredOrganization) -> Organization {
    Organization {
        id: organization.id,
        name: organization.name,
        owner: organization.owner,
        created_at_ns: organization.created_at_ns,
    }
}

fn to_membership(membership: StoredMembership) -> Membership {
    Membership {
        organization_id: membership.organization_id,
        principal_id: membership.principal,
        role: match membership.role {
            MembershipRole::Owner => "owner".to_owned(),
        },
        created_at_ns: membership.created_at_ns,
    }
}

#[query]
fn whoami() -> Principal {
    api::msg_caller()
}

#[update]
fn create_my_profile() -> ApiResult<Profile> {
    let caller = authenticated_caller()?;
    let key = caller.to_text();
    if PROFILES.with(|profiles| profiles.borrow().contains_key(&key)) {
        return Err(CoreError::AlreadyExists);
    }
    let now = api::time();
    let profile = StoredProfile {
        principal: caller,
        created_at_ns: now,
    };
    let bytes = encode(&profile)?;
    let audit = AuditEvent {
        sequence: AUDIT_COUNTER.with(|counter| *counter.borrow().get()),
        actor: caller,
        action: "profile_created".to_owned(),
        subject_id: key.clone(),
        occurred_at_ns: now,
    };
    let audit_bytes = encode(&audit)?;
    let sequence = audit.sequence;
    let next = sequence.checked_add(1).ok_or(CoreError::StorageError)?;

    // All fallible serialization and counter checks happen before the first map write.
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next));
    PROFILES.with(|profiles| {
        profiles.borrow_mut().insert(key, StableBytes(bytes));
    });
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(audit_bytes));
    });
    Ok(to_profile(profile))
}

#[update]
fn get_my_profile() -> ApiResult<Profile> {
    let caller = authenticated_caller()?;
    let key = caller.to_text();
    let bytes = PROFILES
        .with(|profiles| profiles.borrow().get(&key))
        .ok_or(CoreError::NotFound)?;
    decode::<StoredProfile>(&bytes.0).map(to_profile)
}

#[update]
fn create_organization(name: String, idempotency_key: String) -> ApiResult<Organization> {
    let caller = authenticated_caller()?;
    let name = name.trim().to_owned();
    if name.is_empty() || name.len() > MAX_NAME_BYTES {
        return Err(CoreError::InvalidInput(
            "name must contain 1–120 UTF-8 bytes".to_owned(),
        ));
    }
    if idempotency_key.len() < 8
        || idempotency_key.len() > MAX_IDEMPOTENCY_KEY_BYTES
        || !idempotency_key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
    {
        return Err(CoreError::InvalidInput(
            "idempotency key must be 8–128 ASCII letters, digits, '-', '_' or '.'".to_owned(),
        ));
    }

    let principal_key = caller.to_text();
    if !PROFILES.with(|profiles| profiles.borrow().contains_key(&principal_key)) {
        return Err(CoreError::NotFound);
    }
    let receipt_key = format!("{}:{idempotency_key}", principal_key);
    if let Some(bytes) = IDEMPOTENCY_RECEIPTS.with(|receipts| receipts.borrow().get(&receipt_key)) {
        let receipt: OrganizationCreatedReceipt = decode(&bytes.0)?;
        if receipt.request_name != name {
            return Err(CoreError::IdempotencyConflict);
        }
        return get_organization_for_owner(&receipt.organization_id, caller);
    }

    let current = ORGANIZATION_COUNTER.with(|counter| *counter.borrow().get());
    let next = current.checked_add(1).ok_or(CoreError::StorageError)?;
    let id = format!("org-{current:016x}");
    let now = api::time();
    let organization = StoredOrganization {
        id: id.clone(),
        name,
        owner: caller,
        created_at_ns: now,
    };
    let membership = StoredMembership {
        organization_id: id.clone(),
        principal: caller,
        role: MembershipRole::Owner,
        created_at_ns: now,
    };
    let receipt = OrganizationCreatedReceipt {
        request_name: organization.name.clone(),
        organization_id: id.clone(),
    };
    let organization_bytes = encode(&organization)?;
    let membership_bytes = encode(&membership)?;
    let receipt_bytes = encode(&receipt)?;
    let audit = AuditEvent {
        sequence: AUDIT_COUNTER.with(|counter| *counter.borrow().get()),
        actor: caller,
        action: "organization_created".to_owned(),
        subject_id: id.clone(),
        occurred_at_ns: now,
    };
    let audit_bytes = encode(&audit)?;
    let next_audit = audit
        .sequence
        .checked_add(1)
        .ok_or(CoreError::StorageError)?;

    // A single update message is the atomic boundary for org + owner + receipt + audit.
    ORGANIZATION_COUNTER.with(|counter| counter.borrow_mut().set(next));
    AUDIT_COUNTER.with(|counter| counter.borrow_mut().set(next_audit));
    ORGANIZATIONS.with(|organizations| {
        organizations
            .borrow_mut()
            .insert(id.clone(), StableBytes(organization_bytes));
    });
    MEMBERSHIPS.with(|memberships| {
        memberships
            .borrow_mut()
            .insert(membership_key(&id, caller), StableBytes(membership_bytes));
    });
    IDEMPOTENCY_RECEIPTS.with(|receipts| {
        receipts
            .borrow_mut()
            .insert(receipt_key, StableBytes(receipt_bytes));
    });
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(audit.sequence), StableBytes(audit_bytes));
    });
    Ok(to_organization(organization))
}

#[update]
fn get_my_organization(organization_id: String) -> ApiResult<Organization> {
    let caller = authenticated_caller()?;
    let bytes = ORGANIZATIONS
        .with(|organizations| organizations.borrow().get(&organization_id))
        .ok_or(CoreError::NotFound)?;
    let organization: StoredOrganization = decode(&bytes.0)?;
    let membership_bytes = MEMBERSHIPS.with(|memberships| {
        memberships
            .borrow()
            .get(&membership_key(&organization_id, caller))
    });
    let membership = membership_bytes
        .as_ref()
        .map(|bytes| decode::<StoredMembership>(&bytes.0))
        .transpose()?;
    if !may_read_organization(caller, &organization, membership.as_ref()) {
        return Err(CoreError::NotFound);
    }
    Ok(to_organization(organization))
}

#[update]
fn get_my_membership(organization_id: String) -> ApiResult<Membership> {
    let caller = authenticated_caller()?;
    let key = membership_key(&organization_id, caller);
    let bytes = MEMBERSHIPS
        .with(|memberships| memberships.borrow().get(&key))
        .ok_or(CoreError::NotFound)?;
    decode::<StoredMembership>(&bytes.0).map(to_membership)
}

fn get_organization_for_owner(organization_id: &str, caller: Principal) -> ApiResult<Organization> {
    let bytes = ORGANIZATIONS
        .with(|organizations| organizations.borrow().get(&organization_id.to_owned()))
        .ok_or(CoreError::StorageError)?;
    let organization: StoredOrganization = decode(&bytes.0)?;
    if organization.owner != caller {
        return Err(CoreError::NotFound);
    }
    Ok(to_organization(organization))
}
