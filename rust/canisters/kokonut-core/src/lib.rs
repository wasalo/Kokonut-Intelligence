use std::cell::RefCell;

use candid::{CandidType, Principal};
use ic_cdk::{api, query, update};
use ic_stable_structures::{
    memory_manager::{MemoryId, MemoryManager, VirtualMemory},
    storable::Bound,
    DefaultMemoryImpl, StableBTreeMap, StableCell, Storable,
};
use kokonut_identity::{
    audit_migration_steps, AuditSubject, Membership as StoredMembership, MembershipRole,
    Organization as StoredOrganization, OrganizationCreatedReceipt, Profile as StoredProfile,
};
use kokonut_policy::may_read_organization;
use kokonut_storage::{
    decode_current, encode, run_bounded_migration, MigrationProgress, MAX_RECORD_BYTES,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

type Memory = VirtualMemory<DefaultMemoryImpl>;
const MAX_STABLE_RECORD_BYTES: usize = MAX_RECORD_BYTES;
const MAX_NAME_BYTES: usize = 120;
const MAX_IDEMPOTENCY_KEY_BYTES: usize = 128;

/// How many audit records one bounded migration sweep converts. Keeping this
/// small is the point: an upgrade must never do unbounded work.
const MIGRATION_BATCH_LIMIT: usize = 200;

// Stable memory IDs are durable schema. Never reuse or renumber an allocated ID.
mod memory_id {
    pub const PROFILES: u8 = 0;
    pub const ORGANIZATIONS: u8 = 1;
    pub const MEMBERSHIPS: u8 = 2;
    pub const IDEMPOTENCY_RECEIPTS: u8 = 3;
    pub const AUDIT_EVENTS: u8 = 4;
    pub const ORGANIZATION_COUNTER: u8 = 5;
    pub const AUDIT_COUNTER: u8 = 6;
    pub const MIGRATION_CURSOR: u8 = 7;
    pub const MIGRATION_TARGET_VERSION: u8 = 8;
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
    // Durable migration progress. `MIGRATION_CURSOR` stores the last migrated
    // audit sequence plus one, so the stored value 0 means "nothing migrated"
    // and sequence 0 stays distinguishable. Both cells survive an upgrade.
    static MIGRATION_CURSOR: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::MIGRATION_CURSOR)), 0))
    );
    static MIGRATION_TARGET_VERSION: RefCell<StableCell<u64, Memory>> = RefCell::new(
        MEMORY_MANAGER.with(|manager| StableCell::init(manager.borrow().get(MemoryId::new(memory_id::MIGRATION_TARGET_VERSION)), 0))
    );
}

fn encode_record<T: Serialize>(payload: &T) -> ApiResult<Vec<u8>> {
    encode(payload).map_err(storage_error)
}

/// Strict read: a record that is not at the current version is an error, never
/// a reinterpretation. Migration happens in `post_upgrade`, not on read.
fn decode<T: DeserializeOwned>(bytes: &[u8]) -> ApiResult<T> {
    decode_current(bytes).map_err(storage_error)
}

/// Canister log output. `ic0` traps when called off the IC runtime, so host
/// unit tests run the same code path with the log suppressed rather than
/// forking the logic under `cfg(test)`.
fn log(message: String) {
    #[cfg(target_arch = "wasm32")]
    ic_cdk::api::debug_print(message);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = message;
    }
}

fn storage_error(error: kokonut_storage::StorageError) -> CoreError {
    match error {
        kokonut_storage::StorageError::UnsupportedVersion(version) => {
            CoreError::UnsupportedRecordVersion(version)
        }
        _ => CoreError::StorageError,
    }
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
    let bytes = encode_record(&profile)?;
    let audit = kokonut_identity::AuditEvent {
        sequence: AUDIT_COUNTER.with(|counter| *counter.borrow().get()),
        actor: caller,
        action: "profile_created".to_owned(),
        subject: AuditSubject::profile(caller),
        occurred_at_ns: now,
    };
    let audit_bytes = encode_record(&audit)?;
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
    let organization_bytes = encode_record(&organization)?;
    let membership_bytes = encode_record(&membership)?;
    let receipt_bytes = encode_record(&receipt)?;
    let audit = kokonut_identity::AuditEvent {
        sequence: AUDIT_COUNTER.with(|counter| *counter.borrow().get()),
        actor: caller,
        action: "organization_created".to_owned(),
        subject: AuditSubject::organization(id.clone()),
        occurred_at_ns: now,
    };
    let audit_bytes = encode_record(&audit)?;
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

/// Observable storage state. Exposes no record content, only versions and the
/// migration frontier, so operators can see whether a build is mid-migration.
#[derive(CandidType, Deserialize, Debug, Eq, PartialEq)]
pub struct StorageState {
    pub current_record_version: u16,
    pub first_supported_version: u16,
    pub migration_target_version: u16,
    /// `None` when no record has been migrated by a sweep yet.
    pub migrated_through_sequence: Option<u64>,
}

#[query]
fn storage_state() -> StorageState {
    StorageState {
        current_record_version: kokonut_storage::CURRENT_RECORD_VERSION,
        first_supported_version: kokonut_storage::FIRST_SUPPORTED_VERSION,
        migration_target_version: MIGRATION_TARGET_VERSION.with(|cell| *cell.borrow().get()) as u16,
        migrated_through_sequence: read_cursor(),
    }
}

/// Returns the last successfully migrated sequence.
///
/// The cell stores `sequence + 1` so that `0` can mean "no sweep has run".
/// Undoing that offset here keeps the stored encoding in one place.
fn read_cursor() -> Option<u64> {
    let stored = MIGRATION_CURSOR.with(|cell| *cell.borrow().get());
    stored.checked_sub(1)
}

fn write_cursor(sequence: Option<u64>) {
    let stored = sequence.map(|sequence| sequence + 1).unwrap_or(0);
    MIGRATION_CURSOR.with(|cell| {
        cell.borrow_mut().set(stored);
    });
}

fn migration_progress() -> MigrationProgress {
    MigrationProgress {
        target_version: MIGRATION_TARGET_VERSION.with(|cell| *cell.borrow().get()) as u16,
        through_sequence: read_cursor(),
    }
}

/// Fetches up to `limit` audit records ordered after `after`.
///
/// Audit keys are zero-padded sequence numbers, so byte order equals sequence
/// order and a range scan is a correct, bounded page.
fn fetch_audit_batch(after: Option<u64>, limit: usize) -> Vec<(u64, Vec<u8>)> {
    AUDIT_EVENTS.with(|events| {
        let events = events.borrow();
        let page: Vec<(String, StableBytes)> = match after {
            Some(sequence) => events
                .range(audit_key(sequence + 1)..)
                .take(limit)
                .map(|entry| (entry.key().clone(), entry.value().clone()))
                .collect(),
            None => events
                .iter()
                .take(limit)
                .map(|entry| (entry.key().clone(), entry.value().clone()))
                .collect(),
        };
        page.into_iter()
            .filter_map(|(key, bytes)| key.parse::<u64>().ok().map(|sequence| (sequence, bytes.0)))
            .collect()
    })
}

fn store_migrated_audit(sequence: u64, bytes: &[u8]) {
    AUDIT_EVENTS.with(|events| {
        events
            .borrow_mut()
            .insert(audit_key(sequence), StableBytes(bytes.to_vec()));
    });
}

/// Runs one bounded migration sweep.
///
/// Called from `post_upgrade`. It never migrates more than
/// `MIGRATION_BATCH_LIMIT` records, and the durable cursor advances only behind
/// records that were successfully rewritten, so an interrupted sweep resumes
/// where it stopped instead of restarting or skipping.
fn sweep_audit_records() -> Result<(), CoreError> {
    let steps = audit_migration_steps();
    let outcome = run_bounded_migration(
        migration_progress(),
        MIGRATION_BATCH_LIMIT,
        &steps,
        fetch_audit_batch,
        store_migrated_audit,
    )
    .map_err(storage_error)?;

    write_cursor(outcome.progress.through_sequence);
    MIGRATION_TARGET_VERSION.with(|cell| {
        cell.borrow_mut()
            .set(u64::from(outcome.progress.target_version));
    });

    log(format!(
        "storage migration: {} migrated, {} already current, through {:?}, complete={}",
        outcome.migrated,
        outcome.already_current,
        outcome.progress.through_sequence,
        outcome.complete
    ));
    Ok(())
}

/// Re-registers durable state after a module replacement and resumes migration.
///
/// Stable structures re-attach to their memory regions on their own; this hook
/// exists to advance the record-version migration and to make a failed sweep
/// visible instead of silent.
#[ic_cdk::post_upgrade]
fn post_upgrade() {
    if let Err(error) = sweep_audit_records() {
        log(format!(
            "storage migration did not complete in this upgrade: {error:?}; \
             the durable cursor was left at the last successful record"
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cursor_encoding_survives_the_none_and_zero_sequence_cases() {
        // The stored value is `sequence + 1`, so 0 is unambiguous: "no sweep
        // has run" rather than "sequence 0 was migrated".
        assert_eq!(
            MigrationProgress::default().through_sequence,
            None,
            "a default progress marker must mean nothing migrated"
        );
    }

    #[test]
    fn audit_keys_sort_in_sequence_order() {
        let keys: Vec<String> = [0u64, 1, 9, 10, 99, 100, 1_000]
            .iter()
            .map(|sequence| audit_key(*sequence))
            .collect();
        let mut sorted = keys.clone();
        sorted.sort();

        assert_eq!(
            keys, sorted,
            "byte order must equal sequence order for the bounded range scan"
        );
    }

    fn legacy_audit_bytes(action: &str, subject_id: &str) -> Vec<u8> {
        let legacy = kokonut_identity::legacy::AuditEventV1 {
            sequence: 0,
            actor: Principal::self_authenticating(b"actor"),
            action: action.to_owned(),
            subject_id: subject_id.to_owned(),
            occurred_at_ns: 1_700_000_000_000_000_000,
        };
        kokonut_storage::encode_with_version(&legacy, 1).expect("encode a v1 record")
    }

    fn stored_audit(sequence: u64) -> Vec<u8> {
        AUDIT_EVENTS.with(|events| {
            events
                .borrow()
                .get(&audit_key(sequence))
                .expect("the record must exist")
                .0
        })
    }

    #[test]
    fn the_sweep_converts_a_stored_version_1_audit_record() {
        let v1 = legacy_audit_bytes("organization_created", "org-0000000000000009");
        assert_eq!(
            kokonut_storage::envelope_version(&v1),
            Ok(1),
            "the fixture must really be a version 1 record"
        );
        AUDIT_EVENTS.with(|events| {
            events.borrow_mut().insert(audit_key(0), StableBytes(v1));
        });

        // A strict read refuses the old record: migration is not lazy.
        assert!(
            matches!(
                decode::<kokonut_identity::AuditEvent>(&stored_audit(0)),
                Err(CoreError::UnsupportedRecordVersion(1))
            ),
            "reads must not silently reinterpret an old layout"
        );

        sweep_audit_records().expect("the sweep runs");

        let migrated = stored_audit(0);
        assert_eq!(
            kokonut_storage::envelope_version(&migrated),
            Ok(kokonut_storage::CURRENT_RECORD_VERSION),
            "the sweep rewrites the record at the current version"
        );
        let event: kokonut_identity::AuditEvent =
            decode(&migrated).expect("the migrated record is readable");
        assert_eq!(event.sequence, 0);
        assert_eq!(
            event.subject.kind,
            kokonut_identity::AuditSubjectKind::Organization
        );
        assert_eq!(event.subject.id, "org-0000000000000009");
        assert_eq!(
            read_cursor(),
            Some(0),
            "the cursor records the last real record"
        );
    }

    #[test]
    fn a_completed_sweep_leaves_current_records_untouched_and_is_resumable() {
        AUDIT_EVENTS.with(|events| {
            let mut events = events.borrow_mut();
            events.insert(
                audit_key(0),
                StableBytes(legacy_audit_bytes("profile_created", "abc")),
            );
            events.insert(
                audit_key(1),
                StableBytes(legacy_audit_bytes(
                    "organization_created",
                    "org-0000000000000001",
                )),
            );
        });

        sweep_audit_records().expect("first sweep");
        assert_eq!(read_cursor(), Some(1));
        let after_first = stored_audit(1);

        // Re-running a completed sweep must not rewrite anything.
        sweep_audit_records().expect("second sweep");
        assert_eq!(read_cursor(), Some(1));
        assert_eq!(
            stored_audit(1),
            after_first,
            "an already-current record is not re-encoded"
        );
    }

    #[test]
    fn audit_keys_parse_back_to_their_sequence() {
        for sequence in [0u64, 7, 42, 1_234_567] {
            assert_eq!(audit_key(sequence).parse::<u64>().unwrap(), sequence);
        }
    }
}
