import type { Principal } from "@icp-sdk/core/principal";

import type {
  KokonutCoreActor,
  Membership,
  MembershipRole,
  Organization,
} from "@kokonut/icp-client";

import {
  collectPages,
  fromCandidOpt,
  REGISTRY_PAGE_SIZE,
  toCandidOpt,
  unwrap,
} from "./locationSetupData";

export { listOrganizations } from "./locationSetupData";

export async function createOrganization(
  actor: KokonutCoreActor,
  name: string,
  idempotencyKey: string,
): Promise<Organization> {
  return unwrap(await actor.create_organization(name.trim(), idempotencyKey));
}

export async function getOrganization(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Organization> {
  return unwrap(await actor.get_my_organization(organizationId));
}

export async function getMyMembership(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Membership> {
  return unwrap(await actor.get_my_membership(organizationId));
}

export async function listMembers(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Membership[]> {
  return collectPages<Membership, Principal>(async (cursor) => {
    const page = unwrap(
      await actor.list_organization_members(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_principal),
    };
  });
}

// The canister refuses `Owner` here: ownership is `organization.owner`, not a
// grantable role. Keeping the UI to the one role the canister accepts avoids a
// caller asking for ownership and receiving a membership instead.
export async function grantMember(
  actor: KokonutCoreActor,
  organizationId: string,
  principal: Principal,
  idempotencyKey: string,
): Promise<Membership> {
  const role: MembershipRole = { Member: null };
  return unwrap(await actor.add_member(organizationId, principal, role, idempotencyKey));
}

export async function revokeMember(
  actor: KokonutCoreActor,
  organizationId: string,
  principal: Principal,
  idempotencyKey: string,
): Promise<Membership> {
  return unwrap(await actor.revoke_membership(organizationId, principal, idempotencyKey));
}

export function roleLabel(role: MembershipRole): string {
  return "Owner" in role ? "owner" : "member";
}

export function isOwner(role: MembershipRole): boolean {
  return "Owner" in role;
}