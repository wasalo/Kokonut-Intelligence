use candid::Principal;
use kokonut_identity::{Membership, MembershipRole, Organization};

/// Authorization derives the actor from the canister call and role from the
/// stored membership. The caller cannot nominate its own principal or role.
pub fn may_read_organization(
    caller: Principal,
    organization: &Organization,
    membership: Option<&Membership>,
) -> bool {
    if caller == Principal::anonymous() {
        return false;
    }

    organization.owner == caller
        || membership.is_some_and(|membership| {
            membership.principal == caller
                && membership.organization_id == organization.id
                && matches!(membership.role, MembershipRole::Owner)
        })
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
