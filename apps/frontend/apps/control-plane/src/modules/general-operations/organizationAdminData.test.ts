import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type {
  KokonutCoreActor,
  Membership,
  MembershipRole,
  Organization,
} from "@kokonut/icp-client";

import { CoreErrorFailure } from "./locationSetupData";
import {
  createOrganization,
  getMyMembership,
  getOrganization,
  grantMember,
  isOwner,
  listMembers,
  revokeMember,
  roleLabel,
} from "./organizationAdminData";

const ALICE = Principal.selfAuthenticating(new Uint8Array([1]));
const BOB = Principal.selfAuthenticating(new Uint8Array([2]));
const CAROL = Principal.selfAuthenticating(new Uint8Array([3]));

function organization(id: string, name: string): Organization {
  return { id, name, owner: ALICE, created_at_ns: 0n };
}

function membership(principal: Principal, role: MembershipRole): Membership {
  return {
    organization_id: "org-1",
    principal_id: principal,
    role,
    created_at_ns: 0n,
  };
}

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

describe("organization administration reads", () => {
  it("creates an organization with a trimmed name and the supplied key", async () => {
    const created = organization("org-1", "Adelphi");
    let captured: { name: string; key: string } | null = null;
    const actor = actorWith({
      create_organization: async (name: string, key: string) => {
        captured = { name, key };
        return { Ok: created };
      },
    });

    await expect(createOrganization(actor, "  Adelphi  ", "org-key-0001")).resolves.toEqual(
      created,
    );
    expect(captured).toEqual({ name: "Adelphi", key: "org-key-0001" });
  });

  it("reads an organization and the caller's membership", async () => {
    const org = organization("org-1", "Adelphi");
    const member = membership(ALICE, { owner: null });
    const actor = actorWith({
      get_my_organization: async () => ({ Ok: org }),
      get_my_membership: async () => ({ Ok: member }),
    });

    await expect(getOrganization(actor, "org-1")).resolves.toEqual(org);
    await expect(getMyMembership(actor, "org-1")).resolves.toEqual(member);
  });

  it("follows principal cursors through the member directory", async () => {
    const owner = membership(ALICE, { owner: null });
    const bob = membership(BOB, { member: null });
    const carol = membership(CAROL, { member: null });
    const actor = actorWith({
      list_organization_members: async (_organization: string, cursor: [] | [Principal]) => {
        if (cursor.length === 0) {
          return {
            Ok: { entries: [owner], next_after_principal: [BOB], scanned: 1 },
          };
        }
        if (cursor[0].toText() === BOB.toText()) {
          return {
            Ok: { entries: [bob], next_after_principal: [CAROL], scanned: 1 },
          };
        }
        return { Ok: { entries: [carol], next_after_principal: [], scanned: 1 } };
      },
    });

    await expect(listMembers(actor, "org-1")).resolves.toEqual([owner, bob, carol]);
  });
});

describe("membership writes", () => {
  it("grants the member role, never ownership", async () => {
    let captured: { organization: string; principal: Principal; role: MembershipRole; key: string } | null =
      null;
    const granted = membership(BOB, { member: null });
    const actor = actorWith({
      add_member: async (
        organizationId: string,
        principal: Principal,
        role: MembershipRole,
        key: string,
      ) => {
        captured = { organization: organizationId, principal, role, key };
        return { Ok: granted };
      },
    });

    await expect(grantMember(actor, "org-1", BOB, "grant-key-0001")).resolves.toEqual(granted);
    expect(captured).toEqual({
      organization: "org-1",
      principal: BOB,
      role: { member: null },
      key: "grant-key-0001",
    });
  });

  it("revokes the named principal", async () => {
    let captured: { organization: string; principal: Principal; key: string } | null = null;
    const revoked = membership(BOB, { member: null });
    const actor = actorWith({
      revoke_membership: async (organizationId: string, principal: Principal, key: string) => {
        captured = { organization: organizationId, principal, key };
        return { Ok: revoked };
      },
    });

    await expect(revokeMember(actor, "org-1", BOB, "revoke-key-0001")).resolves.toEqual(revoked);
    expect(captured).toEqual({
      organization: "org-1",
      principal: BOB,
      key: "revoke-key-0001",
    });
  });

  it("surfaces canister errors", async () => {
    const actor = actorWith({
      revoke_membership: async () => ({ Err: { NotFound: null } }),
    });

    await expect(revokeMember(actor, "org-1", BOB, "key")).rejects.toBeInstanceOf(
      CoreErrorFailure,
    );
  });
});

describe("role labels", () => {
  it("distinguishes owner from member", () => {
    expect(roleLabel({ owner: null })).toBe("owner");
    expect(roleLabel({ member: null })).toBe("member");
    expect(isOwner({ owner: null })).toBe(true);
    expect(isOwner({ member: null })).toBe(false);
  });
});