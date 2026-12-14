import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import {
  RecoveryAction,
  RecoveryRequestStatus,
  type BreakGlassRecord,
  type ControllerPolicy,
  type KokonutOpsActor,
  type OwnershipTransferRecord,
} from "@kokonut/icp-client";

import {
  createControllerPolicy,
  decideBreakGlass,
  describeOpsError,
  isReasonDigest,
  listControllerPolicies,
  opsIdempotencyKey,
  parsePrincipals,
  recoveryActionLabel,
  unwrapOps,
  OpsErrorFailure,
} from "./opsRecoveryData";

const ALICE = Principal.fromUint8Array(new Uint8Array([1, 2, 3]));
const BOB = Principal.fromUint8Array(new Uint8Array([4, 5, 6]));

function ok<T>(value: T): { Ok: T } {
  return { Ok: value };
}

function policy(index: number): ControllerPolicy {
  return {
    policy_id: `policy-${index}`,
    organization_id: "org-1",
    controllers: [ALICE, BOB],
    threshold: 2,
    recovery_principal: BOB,
    reason_digest: "a".repeat(64),
    configured_by: ALICE,
    configured_at_ns: 1n,
    expires_at_ns: undefined,
    revoked_at_ns: undefined,
  };
}

function breakGlass(): BreakGlassRecord {
  return {
    policy_id: "policy-1",
    request: {
      request_id: "request-1",
      organization_id: "org-1",
      policy_id: "policy-1",
      case_digest: "b".repeat(64),
      requested_by: ALICE,
      approvals: [],
      allowed_actions: [RecoveryAction.ReadEvidence],
      status: RecoveryRequestStatus.Requested,
      expires_at_ns: 10n,
      created_at_ns: 1n,
      decided_at_ns: undefined,
      revoked_at_ns: undefined,
    },
  };
}

describe("opsRecoveryData typed client", () => {
  it("unwraps closed ops errors", () => {
    expect(unwrapOps(ok(42))).toBe(42);
    const invalid = { __kind__: "InvalidInput", InvalidInput: "bad threshold" } as const;
    expect(() => unwrapOps({ Err: invalid })).toThrow(OpsErrorFailure);
    expect(describeOpsError(invalid)).toBe("bad threshold");
    expect(
      describeOpsError({ __kind__: "NotFound", NotFound: null }),
    ).toContain("not a canister controller");
  });

  it("follows stable policy cursors", async () => {
    const calls: Array<{ after: string | null; limit: number | null }> = [];
    const actor = {
      ops_list_controller_policies: (
        after: string | null,
        limit: number | null,
      ) => {
        calls.push({ after, limit });
        if (calls.length === 1) {
          return Promise.resolve(
            ok(Array.from({ length: 100 }, (_, index) => policy(index))),
          );
        }
        return Promise.resolve(ok([policy(100)]));
      },
    } as unknown as KokonutOpsActor;
    await expect(listControllerPolicies(actor)).resolves.toHaveLength(101);
    expect(calls).toEqual([
      { after: null, limit: 100 },
      { after: "policy-99", limit: 100 },
    ]);
  });

  it("forwards policy creation with the idempotency key", async () => {
    let received: { input: unknown; key: string } | null = null;
    const actor = {
      ops_create_controller_policy: (input: unknown, key: string) => {
        received = { input, key };
        return Promise.resolve(ok(policy(1)));
      },
    } as unknown as KokonutOpsActor;
    const input = {
      policy_id: "policy-1",
      organization_id: "org-1",
      controllers: [ALICE],
      threshold: 1,
      recovery_principal: BOB,
      reason_digest: "a".repeat(64),
      expires_at_ns: undefined,
    };
    await createControllerPolicy(actor, input, "ops-policy-0001");
    expect(received).toEqual({ input, key: "ops-policy-0001" });
  });

  it("routes break-glass decisions to the closed methods", async () => {
    const calls: string[] = [];
    const record = breakGlass();
    const actor = {
      ops_approve_break_glass: () => {
        calls.push("approve");
        return Promise.resolve(ok(record));
      },
      ops_reject_break_glass: () => {
        calls.push("reject");
        return Promise.resolve(ok(record));
      },
      ops_revoke_break_glass: () => {
        calls.push("revoke");
        return Promise.resolve(ok(record));
      },
    } as unknown as KokonutOpsActor;
    await decideBreakGlass(actor, "request-1", "approve", "ops-approve-0001");
    await decideBreakGlass(actor, "request-1", "reject", "ops-reject-0001");
    await decideBreakGlass(actor, "request-1", "revoke", "ops-revoke-0001");
    expect(calls).toEqual(["approve", "reject", "revoke"]);
  });

  it("validates digests and parses unique principals", () => {
    expect(isReasonDigest("ab".repeat(32))).toBe(true);
    expect(isReasonDigest("not-a-digest")).toBe(false);
    expect(
      parsePrincipals(`${ALICE.toText()}, ${BOB.toText()}\n${ALICE.toText()}`),
    ).toEqual([ALICE.toText(), BOB.toText()]);
    expect(recoveryActionLabel(RecoveryAction.ReadEvidence)).toBe("Read evidence");
    expect(recoveryActionLabel(RecoveryAction.ReleaseEvidenceKey)).toBe(
      "Release evidence key",
    );
    expect(recoveryActionLabel(RecoveryAction.TransferOwnership)).toBe(
      "Transfer ownership",
    );
  });

  it("reuses ops idempotency keys only for the same payload", () => {
    const first = opsIdempotencyKey(null, "policy-create", { sequence: 1n });
    expect(opsIdempotencyKey(first, "policy-create", { sequence: 1n })).toBe(
      first,
    );
    expect(
      opsIdempotencyKey(first, "policy-create", { sequence: 2n }).key,
    ).not.toBe(first.key);
    expect(first.key).toMatch(/^ops-recovery-policy-create-/);
  });
});

// Compile-time fixture for the transfer record shape.
const _transfer: OwnershipTransferRecord = {
  policy_id: "policy-1",
  request: {
    transfer_id: "transfer-1",
    organization_id: "org-1",
    current_owner: ALICE,
    new_owner: BOB,
    reason_digest: "c".repeat(64),
    requested_by: ALICE,
    approvals: [],
    status: RecoveryRequestStatus.Requested,
    expires_at_ns: 10n,
    created_at_ns: 1n,
    decided_at_ns: undefined,
  },
};
void _transfer;
