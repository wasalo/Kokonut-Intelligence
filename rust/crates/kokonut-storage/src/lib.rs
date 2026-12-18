//! Versioned stable-record storage contract for ICP canisters.
//!
//! Canister stable memory is durable schema. This crate owns the rules that
//! make a layout change safe, and it is deliberately free of `ic-cdk` so the
//! rules can be unit tested without a replica:
//!
//! - Every persisted value is a CBOR envelope carrying its own record version.
//! - Reads are strict. A version this build does not understand is rejected
//!   with the version in the error rather than guessed at.
//! - A layout change is an explicit, ordered list of migration steps. Each step
//!   consumes exactly one version and produces the next one.
//! - Migration is bounded and resumable. A durable cursor records the last
//!   record that was successfully migrated, so an interrupted sweep resumes
//!   without reprocessing or skipping records.
//!
//! See ADR-ICP-003 in `docs/refactor/icp/architecture-decisions.md`.

use std::{fmt, io::Cursor};

use ciborium::value::Value;
use serde::{de::DeserializeOwned, Deserialize, Serialize};

/// The oldest record version this build can read or migrate from.
pub const FIRST_SUPPORTED_VERSION: u16 = 1;

/// The version every new record is written with.
///
/// Changing this constant requires a migration step from the previous version;
/// [`migrate_record`] and the tests in this crate are the enforcement point.
pub const CURRENT_RECORD_VERSION: u16 = 2;

/// Upper bound for a single stable record, applied before anything is written.
pub const MAX_RECORD_BYTES: usize = 64 * 1024;

/// Why a stored record could not be encoded, decoded or migrated.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StorageError {
    /// The bytes are not a well-formed CBOR record envelope.
    Malformed,
    /// The encoded record exceeds [`MAX_RECORD_BYTES`].
    TooLarge { size: usize },
    /// The record version is zero, below the supported minimum, or newer than
    /// this build understands. The version is reported so operators can see
    /// whether they are running an old build or reading corrupted state.
    UnsupportedVersion(u16),
    /// No migration step starts at this version, so the chain is incomplete.
    MissingMigrationStep { from: u16 },
    /// A migration step failed to convert its input.
    MigrationFailed { from: u16, to: u16 },
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed => write!(formatter, "record is not a valid CBOR envelope"),
            Self::TooLarge { size } => write!(
                formatter,
                "record of {size} bytes exceeds the {MAX_RECORD_BYTES} byte limit"
            ),
            Self::UnsupportedVersion(version) => write!(
                formatter,
                "record version {version} is not supported by a build expecting \
                 {FIRST_SUPPORTED_VERSION}..={CURRENT_RECORD_VERSION}"
            ),
            Self::MissingMigrationStep { from } => {
                write!(formatter, "no migration step starts at version {from}")
            }
            Self::MigrationFailed { from, to } => {
                write!(formatter, "migration step {from} -> {to} failed")
            }
        }
    }
}

/// A persisted value together with the record version that produced it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecordEnvelope<T> {
    pub version: u16,
    pub payload: T,
}

/// Used to read the version without knowing or decoding the payload type.
#[derive(Deserialize)]
struct RecordHeader {
    version: u16,
}

pub fn encode<T: Serialize>(payload: &T) -> Result<Vec<u8>, StorageError> {
    encode_with_version(payload, CURRENT_RECORD_VERSION)
}

pub fn encode_with_version<T: Serialize>(
    payload: &T,
    version: u16,
) -> Result<Vec<u8>, StorageError> {
    let envelope = RecordEnvelope { version, payload };
    let bytes = to_cbor(&envelope)?;
    if bytes.len() > MAX_RECORD_BYTES {
        return Err(StorageError::TooLarge { size: bytes.len() });
    }
    Ok(bytes)
}

/// Reads the record version without decoding the payload.
pub fn envelope_version(bytes: &[u8]) -> Result<u16, StorageError> {
    if bytes.len() > MAX_RECORD_BYTES {
        return Err(StorageError::TooLarge { size: bytes.len() });
    }
    let header: RecordHeader =
        ciborium::de::from_reader(Cursor::new(bytes)).map_err(|_| StorageError::Malformed)?;
    Ok(header.version)
}

/// Decodes a record that must already be at [`CURRENT_RECORD_VERSION`].
///
/// A record from a newer build, or one below the supported minimum, is
/// rejected rather than reinterpreted. Callers that need to accept older
/// records must migrate them first with [`migrate_record`].
pub fn decode_current<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, StorageError> {
    let version = envelope_version(bytes)?;
    if version != CURRENT_RECORD_VERSION {
        return Err(StorageError::UnsupportedVersion(version));
    }
    decode_payload(bytes)
}

/// Decodes a record written at an exact, historical version.
///
/// This exists for migration fixtures and differential tests. It must not be
/// used to serve application reads, which go through [`decode_current`].
pub fn decode_as<T: DeserializeOwned>(bytes: &[u8], version: u16) -> Result<T, StorageError> {
    let actual = envelope_version(bytes)?;
    if actual != version {
        return Err(StorageError::UnsupportedVersion(actual));
    }
    decode_payload(bytes)
}

fn decode_payload<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, StorageError> {
    let value: Value =
        ciborium::de::from_reader(Cursor::new(bytes)).map_err(|_| StorageError::Malformed)?;
    let envelope: RecordEnvelope<Value> =
        value.deserialized().map_err(|_| StorageError::Malformed)?;
    envelope
        .payload
        .deserialized()
        .map_err(|_| StorageError::Malformed)
}

/// One ordered step in a record's version history.
///
/// Steps operate on decoded CBOR [`Value`]s rather than typed payloads so that
/// the chain can be walked generically while each step stays type safe in its
/// own implementation.
pub trait RecordMigration {
    /// The version this step consumes; it produces `source_version() + 1`.
    fn source_version(&self) -> u16;

    fn migrate_value(&self, payload: Value) -> Result<Value, StorageError>;
}

/// Applies the migration chain to a stored record.
///
/// Returns `Ok(None)` when the record is already current, so a sweep can call
/// this unconditionally and only write when something actually changed.
pub fn migrate_record(
    bytes: &[u8],
    steps: &[&dyn RecordMigration],
) -> Result<Option<Vec<u8>>, StorageError> {
    let mut version = envelope_version(bytes)?;

    if version == CURRENT_RECORD_VERSION {
        return Ok(None);
    }
    if version == 0 || version > CURRENT_RECORD_VERSION {
        return Err(StorageError::UnsupportedVersion(version));
    }

    let envelope: RecordEnvelope<Value> =
        ciborium::de::from_reader(Cursor::new(bytes)).map_err(|_| StorageError::Malformed)?;
    let mut payload = envelope.payload;

    while version < CURRENT_RECORD_VERSION {
        let from = version;
        let step = steps
            .iter()
            .find(|step| step.source_version() == from)
            .ok_or(StorageError::MissingMigrationStep { from })?;

        payload = step
            .migrate_value(payload)
            .map_err(|_| StorageError::MigrationFailed { from, to: from + 1 })?;
        version = from + 1;
    }

    // Re-encode from the migrated value so the stored bytes and the version
    // always change together.
    let migrated: Vec<u8> = to_cbor(&RecordEnvelope { version, payload })?;
    if migrated.len() > MAX_RECORD_BYTES {
        return Err(StorageError::TooLarge {
            size: migrated.len(),
        });
    }
    Ok(Some(migrated))
}

/// Durable progress marker for a bounded migration sweep.
///
/// `through_sequence` is the ordering key of the last record that was
/// successfully migrated, or `None` when no sweep has completed yet. It is an
/// `Option` on purpose: a bare zero would be indistinguishable from "record
/// zero was migrated" and would silently skip the first record.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MigrationProgress {
    pub target_version: u16,
    pub through_sequence: Option<u64>,
}

/// Outcome of one bounded sweep.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SweepOutcome {
    pub progress: MigrationProgress,
    pub migrated: u64,
    pub already_current: u64,
    pub complete: bool,
}

/// Migrates at most `batch_limit` records starting after the durable cursor.
///
/// `fetch_after(exclusive_sequence, limit)` returns records in ascending key
/// order; `store(sequence, bytes)` persists one migrated record. The cursor only
/// advances past a record once it has been stored, so an interruption leaves a
/// resumable state: re-running the sweep resumes at the cursor and re-running a
/// completed sweep migrates nothing.
///
/// `complete` is true when fewer records than the batch limit were pending,
/// which is the signal to stop rescheduling sweeps for this target version.
pub fn run_bounded_migration<F, S>(
    progress: MigrationProgress,
    batch_limit: usize,
    steps: &[&dyn RecordMigration],
    mut fetch_after: F,
    mut store: S,
) -> Result<SweepOutcome, StorageError>
where
    F: FnMut(Option<u64>, usize) -> Vec<(u64, Vec<u8>)>,
    S: FnMut(u64, &[u8]),
{
    let mut outcome = SweepOutcome {
        progress: MigrationProgress {
            target_version: if progress.target_version == 0 {
                CURRENT_RECORD_VERSION
            } else {
                progress.target_version
            },
            through_sequence: progress.through_sequence,
        },
        migrated: 0,
        already_current: 0,
        complete: true,
    };

    if batch_limit == 0 {
        return Err(StorageError::Malformed);
    }

    let pending = fetch_after(progress.through_sequence, batch_limit);
    let exhausted_batch = pending.len() == batch_limit;

    for (sequence, bytes) in pending {
        match migrate_record(&bytes, steps) {
            Ok(Some(migrated)) => {
                store(sequence, &migrated);
                outcome.migrated += 1;
            }
            Ok(None) => outcome.already_current += 1,
            Err(error) => {
                // Do not advance past a record that could not be migrated: the
                // sweep must surface the operator-visible failure and retry the
                // same record rather than skip it.
                return Err(error);
            }
        }
        outcome.progress.through_sequence = Some(sequence);
    }

    outcome.complete = !exhausted_batch;
    Ok(outcome)
}

pub fn value_from<T: Serialize>(payload: &T) -> Result<Value, StorageError> {
    let bytes = to_cbor(payload)?;
    ciborium::de::from_reader(Cursor::new(bytes)).map_err(|_| StorageError::Malformed)
}

pub fn value_into<T: DeserializeOwned>(value: Value) -> Result<T, StorageError> {
    value.deserialized().map_err(|_| StorageError::Malformed)
}

fn to_cbor<T: Serialize>(payload: &T) -> Result<Vec<u8>, StorageError> {
    let mut bytes = Vec::new();
    ciborium::ser::into_writer(payload, &mut bytes).map_err(|_| StorageError::Malformed)?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct Sample {
        label: String,
        count: u64,
    }

    impl Sample {
        fn new(label: &str, count: u64) -> Self {
            Self {
                label: label.to_owned(),
                count,
            }
        }
    }

    /// v1 of `Sample`: the `count` field did not exist yet.
    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    struct SampleV1 {
        label: String,
    }

    /// v1 -> v2 introduced `count`, defaulting to zero for legacy records.
    struct SampleV1ToV2;

    impl RecordMigration for SampleV1ToV2 {
        fn source_version(&self) -> u16 {
            1
        }

        fn migrate_value(&self, payload: Value) -> Result<Value, StorageError> {
            let legacy: SampleV1 = value_into(payload)?;
            value_from(&Sample::new(&legacy.label, 0))
        }
    }

    fn steps() -> Vec<&'static dyn RecordMigration> {
        vec![&SampleV1ToV2]
    }

    fn v1_bytes(sample: &SampleV1) -> Vec<u8> {
        encode_with_version(sample, 1).expect("valid v1 record")
    }

    // --- encode / decode round trip -------------------------------------

    #[test]
    fn records_round_trip_at_the_current_version() {
        let sample = Sample::new("adelphi", 7);
        let bytes = encode(&sample).expect("encode");

        assert_eq!(envelope_version(&bytes).unwrap(), CURRENT_RECORD_VERSION);
        assert_eq!(decode_current::<Sample>(&bytes).unwrap(), sample);
    }

    // --- reject paths ---------------------------------------------------

    #[test]
    fn a_record_from_a_newer_build_is_rejected_with_its_version() {
        let bytes = encode_with_version(&Sample::new("future", 1), CURRENT_RECORD_VERSION + 1)
            .expect("encoding a future version is allowed");

        assert_eq!(
            decode_current::<Sample>(&bytes),
            Err(StorageError::UnsupportedVersion(CURRENT_RECORD_VERSION + 1))
        );
    }

    #[test]
    fn a_record_from_an_older_build_is_rejected_rather_than_reinterpreted() {
        let bytes = v1_bytes(&SampleV1 {
            label: "legacy".to_owned(),
        });

        assert_eq!(
            decode_current::<Sample>(&bytes),
            Err(StorageError::UnsupportedVersion(1))
        );
    }

    #[test]
    fn version_zero_is_rejected_as_unsupported() {
        let bytes = encode_with_version(&Sample::new("zero", 0), 0).expect("encode");

        assert_eq!(
            decode_current::<Sample>(&bytes),
            Err(StorageError::UnsupportedVersion(0))
        );
        assert_eq!(
            migrate_record(&bytes, &steps()),
            Err(StorageError::UnsupportedVersion(0))
        );
    }

    #[test]
    fn bytes_that_are_not_an_envelope_are_rejected_as_malformed() {
        assert_eq!(
            decode_current::<Sample>(b"not cbor at all"),
            Err(StorageError::Malformed)
        );
        assert_eq!(envelope_version(b"\xff\xff"), Err(StorageError::Malformed));
    }

    #[test]
    fn an_oversized_record_is_refused_before_it_is_written() {
        let oversized = Sample::new(&"x".repeat(MAX_RECORD_BYTES + 1), 1);

        match encode(&oversized) {
            Err(StorageError::TooLarge { size }) => assert!(size > MAX_RECORD_BYTES),
            other => panic!("expected TooLarge, got {other:?}"),
        }
    }

    #[test]
    fn an_oversized_read_is_refused_before_parsing() {
        let bytes = vec![0u8; MAX_RECORD_BYTES + 1];

        assert!(matches!(
            envelope_version(&bytes),
            Err(StorageError::TooLarge { .. })
        ));
    }

    // --- migration chain ------------------------------------------------

    #[test]
    fn an_older_record_migrates_to_the_current_version() {
        let bytes = v1_bytes(&SampleV1 {
            label: "adelphi".to_owned(),
        });

        let migrated = migrate_record(&bytes, &steps())
            .expect("migration succeeds")
            .expect("a v1 record must be rewritten");

        assert_eq!(envelope_version(&migrated).unwrap(), CURRENT_RECORD_VERSION);
        assert_eq!(
            decode_current::<Sample>(&migrated).unwrap(),
            Sample::new("adelphi", 0)
        );
    }

    #[test]
    fn a_current_record_is_left_untouched() {
        let bytes = encode(&Sample::new("adelphi", 3)).expect("encode");

        assert_eq!(migrate_record(&bytes, &steps()), Ok(None));
    }

    #[test]
    fn a_missing_step_is_reported_rather_than_skipped() {
        let bytes = v1_bytes(&SampleV1 {
            label: "legacy".to_owned(),
        });

        assert_eq!(
            migrate_record(&bytes, &[]),
            Err(StorageError::MissingMigrationStep { from: 1 })
        );
    }

    #[test]
    fn a_corrupt_payload_fails_the_step_instead_of_producing_a_record() {
        // A v1 envelope whose payload cannot deserialize as `SampleV1`.
        // Serde ignores unknown fields, so the fixture must be a non-struct.
        let bytes = encode_with_version(&"not a sample", 1).expect("encode");

        assert_eq!(
            migrate_record(&bytes, &steps()),
            Err(StorageError::MigrationFailed { from: 1, to: 2 })
        );
    }

    #[test]
    fn migration_is_idempotent() {
        let bytes = v1_bytes(&SampleV1 {
            label: "adelphi".to_owned(),
        });

        let once = migrate_record(&bytes, &steps()).unwrap().unwrap();
        assert_eq!(migrate_record(&once, &steps()), Ok(None));
    }

    // --- bounded, resumable sweep ---------------------------------------

    fn records(count: u64) -> Vec<(u64, Vec<u8>)> {
        (0..count)
            .map(|sequence| {
                (
                    sequence,
                    v1_bytes(&SampleV1 {
                        label: format!("r{sequence}"),
                    }),
                )
            })
            .collect()
    }

    fn fetch_from<'a>(
        all: &'a [(u64, Vec<u8>)],
    ) -> impl FnMut(Option<u64>, usize) -> Vec<(u64, Vec<u8>)> + 'a {
        move |after, limit| {
            all.iter()
                .filter(|(sequence, _)| after.is_none_or(|cursor| *sequence > cursor))
                .take(limit)
                .cloned()
                .collect()
        }
    }

    #[test]
    fn a_sweep_migrates_only_up_to_the_batch_limit_and_resumes() {
        let all = records(5);
        let mut stored: Vec<(u64, Vec<u8>)> = Vec::new();

        let first = run_bounded_migration(
            MigrationProgress::default(),
            2,
            &steps(),
            fetch_from(&all),
            |sequence, bytes| stored.push((sequence, bytes.to_vec())),
        )
        .expect("sweep succeeds");

        assert_eq!(first.migrated, 2);
        assert_eq!(first.progress.through_sequence, Some(1));
        assert!(!first.complete, "a full batch means more work is pending");

        let second = run_bounded_migration(
            first.progress,
            2,
            &steps(),
            fetch_from(&all),
            |sequence, bytes| stored.push((sequence, bytes.to_vec())),
        )
        .expect("sweep resumes");

        assert_eq!(second.progress.through_sequence, Some(3));
        assert_eq!(second.migrated, 2);

        let third = run_bounded_migration(
            second.progress,
            2,
            &steps(),
            fetch_from(&all),
            |sequence, bytes| stored.push((sequence, bytes.to_vec())),
        )
        .expect("final sweep");

        assert_eq!(third.progress.through_sequence, Some(4));
        assert!(third.complete, "a short batch means the sweep is drained");
        assert_eq!(stored.len(), 5, "every record was migrated exactly once");
        assert_eq!(
            stored
                .iter()
                .map(|(sequence, _)| *sequence)
                .collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 4],
            "records are visited in ascending key order"
        );
    }

    #[test]
    fn resuming_after_completion_migrates_nothing_more() {
        let all = records(3);
        let mut stored = 0usize;

        let done = run_bounded_migration(
            MigrationProgress::default(),
            10,
            &steps(),
            fetch_from(&all),
            |_sequence, _bytes| stored += 1,
        )
        .expect("sweep");
        assert!(done.complete);

        let again = run_bounded_migration(
            done.progress,
            10,
            &steps(),
            fetch_from(&all),
            |_sequence, _bytes| stored += 1,
        )
        .expect("re-running a finished sweep is a no-op");

        assert_eq!(again.migrated, 0);
        assert_eq!(stored, 3, "no record was migrated twice");
    }

    #[test]
    fn a_failure_does_not_advance_the_cursor_past_the_bad_record() {
        let mut all = records(3);
        // Make the third record's payload invalid for its declared v1 version.
        all[2].1 = encode_with_version(&"not a sample", 1).expect("encode");

        let mut stored: Vec<u64> = Vec::new();
        let result = run_bounded_migration(
            MigrationProgress::default(),
            10,
            &steps(),
            fetch_from(&all),
            |sequence, _bytes| stored.push(sequence),
        );

        assert_eq!(
            result,
            Err(StorageError::MigrationFailed { from: 1, to: 2 }),
            "the failing step is surfaced, not swallowed"
        );
        assert_eq!(
            stored,
            vec![0, 1],
            "records before the failure were stored and the bad one was not"
        );
    }

    #[test]
    fn a_zero_batch_limit_is_refused() {
        let all = records(1);

        assert_eq!(
            run_bounded_migration(
                MigrationProgress::default(),
                0,
                &steps(),
                fetch_from(&all),
                |_sequence, _bytes| {}
            ),
            Err(StorageError::Malformed)
        );
    }

    #[test]
    fn already_current_records_advance_the_cursor_without_being_rewritten() {
        let current = encode(&Sample::new("current", 1)).expect("encode");
        let all = vec![
            (0u64, current),
            (
                1u64,
                v1_bytes(&SampleV1 {
                    label: "old".to_owned(),
                }),
            ),
        ];
        let mut stored: Vec<u64> = Vec::new();

        let outcome = run_bounded_migration(
            MigrationProgress::default(),
            10,
            &steps(),
            fetch_from(&all),
            |sequence, _bytes| stored.push(sequence),
        )
        .expect("sweep");

        assert_eq!(outcome.already_current, 1);
        assert_eq!(outcome.migrated, 1);
        assert!(outcome.complete);
        assert_eq!(outcome.progress.through_sequence, Some(1));
        assert_eq!(stored, vec![1], "only the outdated record is written back");
    }

    #[test]
    fn the_cursor_only_moves_forward() {
        let all = records(3);

        let outcome = run_bounded_migration(
            MigrationProgress {
                target_version: CURRENT_RECORD_VERSION,
                through_sequence: Some(10),
            },
            10,
            &steps(),
            fetch_from(&all),
            |_sequence, _bytes| panic!("nothing should be migrated past the cursor"),
        )
        .expect("a cursor beyond the data is a no-op");

        assert_eq!(outcome.migrated, 0);
        assert_eq!(outcome.progress.through_sequence, Some(10));
        assert!(outcome.complete);
    }
}
