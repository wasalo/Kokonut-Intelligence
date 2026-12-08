use candid::Principal;
use kokonut_identity::{Membership, MembershipRole, Organization};

/// A named permission. Authorization asks about a capability, never about a role
/// string: a role is a label, and when it arrived as `text` a caller could supply
/// its own.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Capability {
    ReadOrganization,
    ReadMembership,
    ReadOrganizationAudit,
    /// Reading a location or farm record.
    ReadRegistry,
    /// Creating a location or farm record. A write, kept separate from the read so a
    /// future read-only role cannot inherit it by holding a read capability.
    ManageRegistry,
    /// Granting a membership in this organization to another principal.
    ///
    /// This is the only capability a caller can direct at a subject other than itself,
    /// which is why it is its own capability rather than folded into an administrative
    /// umbrella: a role that can edit records is not thereby a role that can decide who
    /// else may read them.
    ManageMembers,
    /// Reviewing an observation created by somebody else. Kept separate from
    /// `ManageRegistry`: writing a record is not the same as approving it.
    ReviewEvidence,
    /// Authorizing an already verified public claim for an external attestation.
    /// Kept separate from review: the reviewer of a claim cannot be its publisher.
    PublishAttestation,
    /// Reading governance records in the caller's organization.
    ///
    /// Governance records are a separate domain from registry records: this
    /// capability is what later PRs bind circles, roles, tensions, proposals and
    /// decisions to authorization.
    ReadGovernance,
    /// Creating, editing, submitting or implementing governance records.
    ManageGovernance,
    /// Triaging, approving, rejecting and recording independent governance
    /// decisions. Separation of duties (proposer vs approver, assignee vs
    /// approver) is enforced by the governance transitions, not by this table
    /// alone.
    ReviewGovernance,
}

/// Deny by default. A role grants exactly what is listed here, and a role added
/// later without an entry grants nothing rather than everything — the failing
/// direction is a denied read, not a granted one.
pub fn capabilities_for(role: MembershipRole) -> &'static [Capability] {
    match role {
        MembershipRole::Owner => &[
            Capability::ReadOrganization,
            Capability::ReadMembership,
            Capability::ReadOrganizationAudit,
            Capability::ReadRegistry,
            Capability::ManageRegistry,
            Capability::ManageMembers,
            Capability::ReviewEvidence,
            Capability::PublishAttestation,
            Capability::ReadGovernance,
            Capability::ManageGovernance,
            Capability::ReviewGovernance,
        ],
        // Registry writes, administration and external publication stay with the
        // owner. A member may read the organization and registry, and may review
        // evidence created by somebody else; it may not create registry records,
        // publish claims externally, read the audit log, or grant a membership —
        // otherwise the first grant a member makes is itself.
        MembershipRole::Member => &[
            Capability::ReadOrganization,
            Capability::ReadMembership,
            Capability::ReadRegistry,
            Capability::ReviewEvidence,
            Capability::ReadGovernance,
            Capability::ReviewGovernance,
        ],
    }
}

pub fn role_grants(role: MembershipRole, capability: Capability) -> bool {
    capabilities_for(role).contains(&capability)
}

/// Authorization derives the actor from the canister call and the role from the
/// stored membership. The caller cannot nominate its own principal or role.
///
/// Two grants reach this and they are not the same claim:
///
/// - the recorded organization owner, whose authority is the organization record
///   itself — a stale membership row must not subtract it;
/// - a stored membership naming this caller, scoped to this organization, whose
///   role grants the requested capability.
///
/// Deny by default: no membership, a foreign organization, another principal's
/// membership, or a role without the capability all return false.
pub fn may_access_organization(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
    capability: Capability,
) -> bool {
    if caller == Principal::anonymous() {
        return false;
    }

    organization.owner == caller
        || membership.is_some_and(|membership| {
            membership.principal == caller
                && membership.organization_id == organization.id
                && role_grants(membership.role, capability)
        })
}

/// Reading an organization record.
pub fn may_read_organization(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
) -> bool {
    may_access_organization(
        caller,
        organization,
        membership,
        Capability::ReadOrganization,
    )
}

/// Reading a location or farm record.
pub fn may_read_registry(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
) -> bool {
    may_access_organization(caller, organization, membership, Capability::ReadRegistry)
}

/// Granting a membership in this organization to another principal.
pub fn may_manage_members(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
) -> bool {
    may_access_organization(caller, organization, membership, Capability::ManageMembers)
}

/// Reviewing an observation created by somebody else.
pub fn may_review_evidence(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
) -> bool {
    may_access_organization(caller, organization, membership, Capability::ReviewEvidence)
}

/// Creating a location or farm record.
pub fn may_manage_registry(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
) -> bool {
    may_access_organization(caller, organization, membership, Capability::ManageRegistry)
}

/// Authorizing an externally visible attestation. This is deliberately
/// separate from reviewing the underlying evidence: the caller of an
/// attestation intent must also differ from the recorded reviewer, and that
/// check needs the domain record in addition to this capability.
pub fn may_publish_attestation(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
) -> bool {
    may_access_organization(
        caller,
        organization,
        membership,
        Capability::PublishAttestation,
    )
}

/// Reading governance records in the caller's organization.
///
/// Governance records are organization-scoped; a foreign or cross-tenant
/// membership grants nothing. Anonymous callers are denied.
pub fn may_read_governance(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
) -> bool {
    may_access_organization(caller, organization, membership, Capability::ReadGovernance)
}

/// Managing governance records: creating, editing, submitting and implementing
/// them. Owner-only in this phase.
pub fn may_manage_governance(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
) -> bool {
    may_access_organization(
        caller,
        organization,
        membership,
        Capability::ManageGovernance,
    )
}

/// Reviewing governance: triaging, approving, rejecting and recording independent
/// decisions. Owner and member in this phase.
pub fn may_review_governance(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
) -> bool {
    may_access_organization(
        caller,
        organization,
        membership,
        Capability::ReviewGovernance,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORG_ID: &str = "org-0000000000000000";
    const OTHER_ORG_ID: &str = "org-0000000000000001";

    fn principal(tag: u8) -> Principal {
        Principal::from_slice(&[tag, 0x11, 0x22, 0x33])
    }

    fn owner() -> Principal {
        principal(1)
    }

    fn member() -> Principal {
        principal(2)
    }

    fn outsider() -> Principal {
        principal(3)
    }

    fn organization() -> Organization {
        Organization {
            id: ORG_ID.to_owned(),
            name: "Adelphi".to_owned(),
            owner: owner(),
            created_at_ns: 1_700_000_000_000_000_000,
        }
    }

    fn owner_membership_of(organization_id: &str, principal: Principal) -> Membership {
        Membership {
            organization_id: organization_id.to_owned(),
            principal,
            role: MembershipRole::Owner,
            created_at_ns: 1_700_000_000_000_000_000,
        }
    }

    #[test]
    fn anonymous_caller_is_denied_even_as_named_owner() {
        // Guards FR-ID-007: an unauthenticated call cannot borrow authority.
        let organization = organization();
        let anonymous_membership = owner_membership_of(ORG_ID, Principal::anonymous());

        assert!(!may_read_organization(
            Principal::anonymous(),
            &organization,
            None
        ));
        assert!(!may_read_organization(
            Principal::anonymous(),
            &organization,
            Some(&anonymous_membership)
        ));
    }

    #[test]
    fn recorded_organization_owner_is_allowed_without_membership_lookup() {
        assert!(may_read_organization(owner(), &organization(), None));
    }

    #[test]
    fn owner_role_membership_grants_read_to_a_non_owner_principal() {
        let membership = owner_membership_of(ORG_ID, member());

        assert!(may_read_organization(
            member(),
            &organization(),
            Some(&membership)
        ));
    }

    #[test]
    fn caller_without_membership_is_denied() {
        // Deny-by-default: owning no record is not a grant.
        assert!(!may_read_organization(outsider(), &organization(), None));
    }

    #[test]
    fn membership_for_another_organization_is_denied() {
        // Cross-tenant guard: a valid membership must not leak into a second org.
        let foreign_membership = owner_membership_of(OTHER_ORG_ID, member());

        assert!(!may_read_organization(
            member(),
            &organization(),
            Some(&foreign_membership)
        ));
    }

    #[test]
    fn membership_belonging_to_another_principal_is_denied() {
        // The caller cannot borrow a stored membership by supplying its own org id.
        let someone_elses_membership = owner_membership_of(ORG_ID, owner());

        assert!(!may_read_organization(
            outsider(),
            &organization(),
            Some(&someone_elses_membership)
        ));
    }

    #[test]
    fn mismatched_scope_and_principal_is_denied() {
        let foreign_membership = owner_membership_of(OTHER_ORG_ID, owner());

        assert!(!may_read_organization(
            outsider(),
            &organization(),
            Some(&foreign_membership)
        ));
    }

    #[test]
    fn organization_owner_is_allowed_even_when_membership_is_foreign() {
        // Ownership is authoritative on its own; a stale membership row must not
        // subtract authority the organization record already grants.
        let foreign_membership = owner_membership_of(OTHER_ORG_ID, owner());

        assert!(may_read_organization(
            owner(),
            &organization(),
            Some(&foreign_membership)
        ));
    }

    #[test]
    fn the_owner_role_grants_exactly_the_listed_capabilities() {
        // A drift guard on the grant table: a capability added to the enum without
        // being granted, or granted without being listed, fails here.
        assert_eq!(
            capabilities_for(MembershipRole::Owner),
            &[
                Capability::ReadOrganization,
                Capability::ReadMembership,
                Capability::ReadOrganizationAudit,
                Capability::ReadRegistry,
                Capability::ManageRegistry,
                Capability::ManageMembers,
                Capability::ReviewEvidence,
                Capability::PublishAttestation,
                Capability::ReadGovernance,
                Capability::ManageGovernance,
                Capability::ReviewGovernance,
            ]
        );
    }

    #[test]
    fn an_owner_may_read_and_manage_registry_records() {
        assert!(may_read_registry(owner(), &organization(), None));
        assert!(may_manage_registry(owner(), &organization(), None));
    }

    #[test]
    fn a_non_owner_without_membership_may_neither_read_nor_manage_the_registry() {
        // The denial pair: without both halves, a canister that refuses every caller
        // would satisfy this test. The positive case above is what rules that out.
        assert!(!may_read_registry(member(), &organization(), None));
        assert!(!may_manage_registry(member(), &organization(), None));
        // A membership that belongs to a *different* organization must not grant either.
        let foreign = owner_membership_of(OTHER_ORG_ID, member());
        assert!(!may_read_registry(
            member(),
            &organization(),
            Some(&foreign)
        ));
        assert!(!may_manage_registry(
            member(),
            &organization(),
            Some(&foreign)
        ));
    }

    #[test]
    fn managing_the_registry_is_a_separate_capability_from_reading_it() {
        // If a future read-only role holds ReadRegistry but not ManageRegistry, the two
        // must not collapse into one another. This asserts the table is consulted per
        // capability rather than the presence of any grant sufficing.
        assert!(role_grants(
            MembershipRole::Owner,
            Capability::ManageRegistry
        ));
        assert_ne!(Capability::ReadRegistry, Capability::ManageRegistry);
    }

    #[test]
    fn the_member_role_grants_reads_and_nothing_that_writes_or_widens() {
        // Also a drift guard: a capability added to `Member` without being listed here
        // fails, so the role cannot quietly acquire a write.
        assert_eq!(
            capabilities_for(MembershipRole::Member),
            &[
                Capability::ReadOrganization,
                Capability::ReadMembership,
                Capability::ReadRegistry,
                Capability::ReviewEvidence,
                Capability::ReadGovernance,
                Capability::ReviewGovernance,
            ]
        );
    }

    #[test]
    fn a_member_may_review_but_cannot_create_or_grant() {
        let membership = Membership {
            organization_id: ORG_ID.to_owned(),
            principal: member(),
            role: MembershipRole::Member,
            created_at_ns: 1_700_000_000_000_000_000,
        };
        assert!(may_review_evidence(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(!may_manage_registry(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(!may_manage_members(
            member(),
            &organization(),
            Some(&membership)
        ));
    }

    #[test]
    fn a_member_may_read_but_not_manage_audit_or_members() {
        // The capabilities a member lacks are the ones that reach beyond the member's
        // own records: changing the registry, publishing externally, reading every
        // actor in the audit log, and deciding who else may read.
        let membership = Membership {
            organization_id: ORG_ID.to_owned(),
            principal: member(),
            role: MembershipRole::Member,
            created_at_ns: 1_700_000_000_000_000_000,
        };

        assert!(may_read_organization(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(may_read_registry(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(!may_manage_registry(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(!may_manage_members(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(!may_publish_attestation(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(!may_access_organization(
            member(),
            &organization(),
            Some(&membership),
            Capability::ReadOrganizationAudit
        ));
    }

    #[test]
    fn attestation_publication_is_owner_only_and_scoped_to_the_organization() {
        let membership = Membership {
            organization_id: ORG_ID.to_owned(),
            principal: member(),
            role: MembershipRole::Member,
            created_at_ns: 1_700_000_000_000_000_000,
        };
        let foreign = Membership {
            organization_id: OTHER_ORG_ID.to_owned(),
            principal: member(),
            role: MembershipRole::Member,
            created_at_ns: 1_700_000_000_000_000_000,
        };
        let borrowed = owner_membership_of(ORG_ID, Principal::anonymous());

        // Positive controls for both authority paths.
        assert!(may_publish_attestation(owner(), &organization(), None));
        assert!(may_publish_attestation(
            owner(),
            &organization(),
            Some(&owner_membership_of(ORG_ID, owner()))
        ));

        // A member can review but cannot publish, and a foreign membership or
        // anonymous caller cannot borrow the owner's capability.
        assert!(!may_publish_attestation(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(!may_publish_attestation(
            member(),
            &organization(),
            Some(&foreign)
        ));
        assert!(!may_publish_attestation(
            Principal::anonymous(),
            &organization(),
            Some(&borrowed)
        ));
    }

    #[test]
    fn owner_may_read_manage_and_review_governance() {
        let membership = owner_membership_of(ORG_ID, member());

        assert!(may_read_governance(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(may_manage_governance(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(may_review_governance(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(may_read_governance(owner(), &organization(), None));
    }

    #[test]
    fn member_may_read_and_review_governance_but_cannot_manage_it() {
        // ManageGovernance is owner-only in this phase; Read and Review are the
        // member governance grants. The separation of duties itself is enforced
        // by the governance transitions, not by the capability table alone.
        let membership = Membership {
            organization_id: ORG_ID.to_owned(),
            principal: member(),
            role: MembershipRole::Member,
            created_at_ns: 1_700_000_000_000_000_000,
        };

        assert!(may_read_governance(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(may_review_governance(
            member(),
            &organization(),
            Some(&membership)
        ));
        assert!(!may_manage_governance(
            member(),
            &organization(),
            Some(&membership)
        ));
    }

    #[test]
    fn governance_capabilities_are_scoped_to_the_organization() {
        // The same member principal, granted governance capabilities in another
        // organization, must not carry them across the tenant boundary.
        let foreign = Membership {
            organization_id: OTHER_ORG_ID.to_owned(),
            principal: member(),
            role: MembershipRole::Member,
            created_at_ns: 1_700_000_000_000_000_000,
        };

        assert!(!may_read_governance(
            member(),
            &organization(),
            Some(&foreign)
        ));
        assert!(!may_manage_governance(
            member(),
            &organization(),
            Some(&foreign)
        ));
        assert!(!may_review_governance(
            member(),
            &organization(),
            Some(&foreign)
        ));
    }

    #[test]
    fn a_membership_role_is_not_consulted_outside_its_organization() {
        // The same member principal, granted in another organization, must not carry the
        // grant across the tenant boundary even though the role is identical.
        let foreign = Membership {
            organization_id: OTHER_ORG_ID.to_owned(),
            principal: member(),
            role: MembershipRole::Member,
            created_at_ns: 1_700_000_000_000_000_000,
        };
        assert!(!may_read_registry(
            member(),
            &organization(),
            Some(&foreign)
        ));
    }

    #[test]
    fn every_capability_is_denied_to_an_anonymous_caller() {
        // Guards the denial per capability, not only for the organization read: the
        // audit path is a separate capability and needs its own denial.
        let borrowed = owner_membership_of(ORG_ID, Principal::anonymous());
        for capability in capabilities_for(MembershipRole::Owner) {
            assert!(
                !may_access_organization(
                    Principal::anonymous(),
                    &organization(),
                    None,
                    *capability
                ),
                "{capability:?} reached an anonymous caller with no membership"
            );
            assert!(
                !may_access_organization(
                    Principal::anonymous(),
                    &organization(),
                    Some(&borrowed),
                    *capability
                ),
                "{capability:?} reached an anonymous caller holding a membership"
            );
        }
    }

    #[test]
    fn the_recorded_owner_holds_every_capability() {
        // Ownership is authoritative per capability, not only for the read that
        // happened to be implemented first.
        for capability in capabilities_for(MembershipRole::Owner) {
            assert!(
                may_access_organization(owner(), &organization(), None, *capability),
                "the recorded owner must hold {capability:?}"
            );
        }
    }

    #[test]
    fn a_membership_grants_only_its_own_capabilities() {
        // The scoped membership check must ask `role_grants` about the requested
        // capability rather than inferring it from an unrelated granted one.
        let membership = owner_membership_of(ORG_ID, member());
        for capability in capabilities_for(MembershipRole::Owner) {
            assert!(may_access_organization(
                member(),
                &organization(),
                Some(&membership),
                *capability
            ));
        }
    }

    #[test]
    fn decision_depends_only_on_arguments_not_on_identity_text() {
        // Two principals with equal text encodings must behave identically; the
        // decision must not be derived from anything but principal identity.
        let organization = organization();
        let membership = owner_membership_of(ORG_ID, member());

        let first = may_read_organization(member(), &organization, Some(&membership));
        let second = may_read_organization(principal(2), &organization, Some(&membership));

        assert_eq!(first, second);
        assert!(first);
    }
}
