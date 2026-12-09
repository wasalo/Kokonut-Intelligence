pub mod observation;
pub mod recovery;
pub mod registry;

use candid::Principal;
use serde::{Deserialize, Serialize};

/// Internal profile data intentionally excludes email, display name and other
/// personal attributes. The authenticated principal is derived from the call.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub principal: Principal,
    pub created_at_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub owner: Principal,
    pub created_at_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Membership {
    pub organization_id: String,
    pub principal: Principal,
    pub role: MembershipRole,
    pub created_at_ns: u64,
}

/// The role a membership grants. A variant, not `text`: a free-form string let a
/// caller nominate its own authority, and no reader could tell a typo from a role.
#[derive(candid::CandidType, Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MembershipRole {
    Owner,
    /// A non-owner member. Added with increment 4c, and it is what makes the grant
    /// path meaningful at all: with `Owner` as the only variant, `add_member` could
    /// grant nothing except ownership, so the only thing it could do was escalate.
    /// A role that cannot be granted safely is not evidence that granting is safe.
    Member,
}

/// The receipt for granting a role to another principal.
///
/// It records all three parts of the request — organization, target principal and role —
/// because a replay that changes any of them is a different grant, and returning the
/// first membership for a second, different request would silently discard the role the
/// caller asked for.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MembershipGrantedReceipt {
    pub organization_id: String,
    pub principal_id: Principal,
    pub role: MembershipRole,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrganizationCreatedReceipt {
    pub request_name: String,
    pub organization_id: String,
}

/// What an audit event is about.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum AuditSubjectKind {
    Profile,
    Organization,
    Membership,
    /// Added with increment 4. Appended rather than interleaved: the codec is CBOR, so
    /// a new variant name decodes old records intact, but appending keeps the variant
    /// order readable against the history of what existed when.
    Location,
    Farm,
    /// Recorded for subjects the writer could not classify. Migration never
    /// guesses a kind it cannot derive deterministically.
    Observation,
    Other,
    /// A computed metric value. Appended after Other so existing CBOR variant
    /// order is unchanged.
    MetricValue,
    /// An approved metric attestation intent. Appended after MetricValue.
    AttestationIntent,
    /// A governance circle. Appended after AttestationIntent so existing CBOR
    /// variant order is unchanged; Phase 5 governance records append further.
    Circle,
    /// A governance role. Appended after Circle.
    Role,
    /// A governance role assignment. Appended after Role.
    Assignment,
    /// A governance authority domain. Appended after Assignment.
    AuthorityDomain,
    /// A governance tension. Appended after AuthorityDomain.
    Tension,
    /// A governance proposal. Appended after Tension.
    Proposal,
    /// An objection raised against a governance proposal.
    ProposalObjection,
    /// An independent review recorded on a governance proposal.
    ProposalReview,
    /// An append-only decision-history record for a governance proposal.
    ProposalDecision,
    /// A registered supervised agent. Appended after governance proposal records.
    Agent,
    /// An organization-scoped agent delegation.
    AgentDelegation,
    /// A supervised agent task. Appended after agent registration + delegation.
    AgentTask,
    /// An append-only supervised agent action.
    AgentAction,
    /// Phase 6 farm operation records. Appended after existing variants.
    FarmActivity,
}

/// Record version 2 replaced the free-form `subject_id` string with this typed
/// subject, so an audit reader can tell an organization identifier from a
/// principal without parsing the string and without a second lookup.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AuditSubject {
    pub kind: AuditSubjectKind,
    pub id: String,
}

impl AuditSubject {
    pub fn organization(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Organization,
            id: id.into(),
        }
    }

    pub fn membership(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Membership,
            id: id.into(),
        }
    }

    pub fn location(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Location,
            id: id.into(),
        }
    }

    pub fn farm(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Farm,
            id: id.into(),
        }
    }

    pub fn observation(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Observation,
            id: id.into(),
        }
    }

    pub fn metric_value(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::MetricValue,
            id: id.into(),
        }
    }

    pub fn attestation_intent(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::AttestationIntent,
            id: id.into(),
        }
    }

    pub fn circle(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Circle,
            id: id.into(),
        }
    }

    pub fn role(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Role,
            id: id.into(),
        }
    }

    pub fn assignment(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Assignment,
            id: id.into(),
        }
    }

    pub fn authority_domain(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::AuthorityDomain,
            id: id.into(),
        }
    }

    pub fn tension(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Tension,
            id: id.into(),
        }
    }

    pub fn proposal(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Proposal,
            id: id.into(),
        }
    }

    pub fn proposal_objection(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::ProposalObjection,
            id: id.into(),
        }
    }

    pub fn proposal_review(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::ProposalReview,
            id: id.into(),
        }
    }

    pub fn proposal_decision(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::ProposalDecision,
            id: id.into(),
        }
    }

    pub fn agent(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::Agent,
            id: id.into(),
        }
    }

    pub fn agent_delegation(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::AgentDelegation,
            id: id.into(),
        }
    }

    pub fn agent_task(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::AgentTask,
            id: id.into(),
        }
    }

    pub fn agent_action(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::AgentAction,
            id: id.into(),
        }
    }

    pub fn farm_activity(id: impl Into<String>) -> Self {
        Self {
            kind: AuditSubjectKind::FarmActivity,
            id: id.into(),
        }
    }

    pub fn profile(principal: Principal) -> Self {
        Self {
            kind: AuditSubjectKind::Profile,
            id: principal.to_text(),
        }
    }
}

/// Append-only audit record. Version 2 layout; see [`legacy::AuditEventV1`] for
/// the previous layout and `AuditEventV1ToV2` for the migration.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AuditEvent {
    pub sequence: u64,
    pub actor: Principal,
    pub action: String,
    pub subject: AuditSubject,
    pub occurred_at_ns: u64,
}

/// Previously persisted layouts.
///
/// These types exist only so a bounded migration can read what older builds
/// wrote. Do not use them for new records or for application reads. See
/// ADR-ICP-003 and `docs/refactor/icp/README.md`.
pub mod legacy {
    use super::*;

    /// Record version 1 audit event: the subject was an untyped string that
    /// held either an organization id or a principal text.
    #[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
    pub struct AuditEventV1 {
        pub sequence: u64,
        pub actor: Principal,
        pub action: String,
        pub subject_id: String,
        pub occurred_at_ns: u64,
    }

    impl AuditEventV1 {
        /// Classifies a version 1 subject deterministically.
        ///
        /// The action name is authoritative because the canister is the only
        /// writer of these records. Anything unrecognised becomes
        /// [`AuditSubjectKind::Other`] rather than a guess.
        pub fn subject_kind(&self) -> AuditSubjectKind {
            match self.action.as_str() {
                "profile_created" => AuditSubjectKind::Profile,
                "organization_created" => AuditSubjectKind::Organization,
                "metric_computed" | "metric_verified" => AuditSubjectKind::MetricValue,
                _ => AuditSubjectKind::Other,
            }
        }

        pub fn into_current(self) -> AuditEvent {
            let kind = self.subject_kind();
            AuditEvent {
                sequence: self.sequence,
                actor: self.actor,
                action: self.action,
                subject: AuditSubject {
                    kind,
                    id: self.subject_id,
                },
                occurred_at_ns: self.occurred_at_ns,
            }
        }
    }
}

/// Ordered migration steps for the identity domain's stored records.
///
/// The ordering here is the record version history. Append a step when the
/// layout changes; never edit or reorder an existing one.
pub fn audit_migration_steps() -> Vec<&'static dyn kokonut_storage::RecordMigration> {
    vec![&AuditEventV1ToV2]
}

/// Record version 1 -> 2 for [`legacy::AuditEventV1`].
pub struct AuditEventV1ToV2;

impl kokonut_storage::RecordMigration for AuditEventV1ToV2 {
    fn source_version(&self) -> u16 {
        1
    }

    fn migrate_value(
        &self,
        payload: ciborium::value::Value,
    ) -> Result<ciborium::value::Value, kokonut_storage::StorageError> {
        let legacy: legacy::AuditEventV1 = kokonut_storage::value_into(payload)?;
        kokonut_storage::value_from(&legacy.into_current())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kokonut_storage::{
        decode_current, encode_with_version, migrate_record, CURRENT_RECORD_VERSION,
    };

    fn principal() -> Principal {
        Principal::self_authenticating(b"actor")
    }

    fn v1_event(action: &str, subject_id: &str) -> legacy::AuditEventV1 {
        legacy::AuditEventV1 {
            sequence: 7,
            actor: principal(),
            action: action.to_owned(),
            subject_id: subject_id.to_owned(),
            occurred_at_ns: 1_700_000_000_000_000_000,
        }
    }

    #[test]
    fn the_v1_to_v2_step_is_the_identity_domain_chain() {
        let steps = audit_migration_steps();

        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].source_version(), 1);
        assert_eq!(
            steps[0].source_version() + 1,
            CURRENT_RECORD_VERSION,
            "the chain must end exactly at the current record version"
        );
    }

    #[test]
    fn an_organization_audit_event_migrates_with_an_organization_subject() {
        let bytes =
            encode_with_version(&v1_event("organization_created", "org-0000000000000001"), 1)
                .expect("encode v1");

        let migrated = migrate_record(&bytes, &audit_migration_steps())
            .expect("migration succeeds")
            .expect("a v1 record must be rewritten");
        let event: AuditEvent = decode_current(&migrated).expect("decode v2");

        assert_eq!(event.sequence, 7);
        assert_eq!(event.action, "organization_created");
        assert_eq!(event.subject.kind, AuditSubjectKind::Organization);
        assert_eq!(event.subject.id, "org-0000000000000001");
        assert_eq!(event.occurred_at_ns, 1_700_000_000_000_000_000);
    }

    #[test]
    fn a_profile_audit_event_migrates_with_a_profile_subject() {
        let principal_text = principal().to_text();
        let bytes = encode_with_version(&v1_event("profile_created", &principal_text), 1)
            .expect("encode v1");

        let migrated = migrate_record(&bytes, &audit_migration_steps())
            .unwrap()
            .unwrap();
        let event: AuditEvent = decode_current(&migrated).unwrap();

        assert_eq!(event.subject.kind, AuditSubjectKind::Profile);
        assert_eq!(event.subject.id, principal_text);
    }

    #[test]
    fn an_unrecognised_action_migrates_to_other_instead_of_guessing() {
        let bytes =
            encode_with_version(&v1_event("something_new", "opaque-id"), 1).expect("encode");

        let migrated = migrate_record(&bytes, &audit_migration_steps())
            .unwrap()
            .unwrap();
        let event: AuditEvent = decode_current(&migrated).unwrap();

        assert_eq!(event.subject.kind, AuditSubjectKind::Other);
        assert_eq!(event.subject.id, "opaque-id");
    }

    #[test]
    fn a_version_2_audit_event_is_not_rewritten() {
        let current = AuditEvent {
            sequence: 1,
            actor: principal(),
            action: "profile_created".to_owned(),
            subject: AuditSubject::profile(principal()),
            occurred_at_ns: 1,
        };
        let bytes = kokonut_storage::encode(&current).expect("encode v2");

        assert_eq!(migrate_record(&bytes, &audit_migration_steps()), Ok(None));
    }
}
