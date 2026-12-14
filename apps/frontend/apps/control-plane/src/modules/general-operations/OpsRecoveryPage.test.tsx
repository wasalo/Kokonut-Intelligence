import { renderToString } from "react-dom/server";
import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import {
  RecoveryAction,
  RecoveryRequestStatus,
  type BreakGlassRecord,
  type ControllerPolicy,
  type OwnershipTransferRecord,
} from "@kokonut/icp-client";

import {
  BreakGlassCardView,
  ControllerPolicyCardView,
  OwnershipTransferCardView,
  RecoveryBoundaryNote,
} from "./OpsRecoveryPage";

const ALICE = Principal.fromUint8Array(new Uint8Array([1, 2, 3]));
const BOB = Principal.fromUint8Array(new Uint8Array([4, 5, 6]));
const CAROL = Principal.fromUint8Array(new Uint8Array([7, 8, 9]));
const caller = CAROL.toText();

function policy(overrides: Partial<ControllerPolicy> = {}): ControllerPolicy {
  return {
    policy_id: "policy-1",
    organization_id: "org-1",
    controllers: [ALICE, BOB],
    threshold: 2,
    recovery_principal: BOB,
    reason_digest: "a".repeat(64),
    configured_by: ALICE,
    configured_at_ns: 1n,
    expires_at_ns: undefined,
    revoked_at_ns: undefined,
    ...overrides,
  };
}

function breakGlass(
  overrides: Partial<BreakGlassRecord["request"]> = {},
): BreakGlassRecord {
  return {
    policy_id: "policy-1",
    request: {
      request_id: "request-1",
      organization_id: "org-1",
      policy_id: "policy-1",
      case_digest: "b".repeat(64),
      requested_by: ALICE,
      approvals: [],
      allowed_actions: [
        RecoveryAction.ReadEvidence,
        RecoveryAction.ReleaseEvidenceKey,
      ],
      status: RecoveryRequestStatus.Requested,
      expires_at_ns: 10n,
      created_at_ns: 1n,
      decided_at_ns: undefined,
      revoked_at_ns: undefined,
      ...overrides,
    },
  };
}

function transfer(
  overrides: Partial<OwnershipTransferRecord["request"]> = {},
): OwnershipTransferRecord {
  return {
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
      ...overrides,
    },
  };
}

const noop = () => {};

describe("ops recovery workflow rendering", () => {
  it("states that records do not custody keys or execute recovery", () => {
    const html = renderToString(<RecoveryBoundaryNote />);
    expect(html).toContain("do not hold private keys");
    expect(html).toContain("transfer canister control");
    expect(html).toContain("owner-gated");
  });

  it("renders controller threshold and revocation state", () => {
    const active = renderToString(
      <ControllerPolicyCardView
        policy={policy()}
        pending={false}
        onRevoke={noop}
      />,
    );
    expect(active).toContain("Threshold");
    expect(active).toContain("Controllers");
    expect(active).toContain("Revoke policy record");

    const revoked = renderToString(
      <ControllerPolicyCardView
        policy={policy({ revoked_at_ns: 5n })}
        pending={false}
        onRevoke={noop}
      />,
    );
    expect(revoked).toContain("Revoked");
    expect(revoked).not.toContain("Revoke policy record");
  });

  it("requires an independent break-glass approver", () => {
    const independent = renderToString(
      <BreakGlassCardView
        record={breakGlass()}
        caller={caller}
        pending={false}
        onApprove={noop}
        onReject={noop}
        onRevoke={noop}
      />,
    );
    expect(independent).toContain("Approve independently");
    expect(independent).toContain("Read evidence");
    expect(independent).toContain("Release evidence key");

    const requester = renderToString(
      <BreakGlassCardView
        record={breakGlass({ requested_by: CAROL })}
        caller={caller}
        pending={false}
        onApprove={noop}
        onReject={noop}
        onRevoke={noop}
      />,
    );
    expect(requester).not.toContain("Approve independently");
    expect(requester).toContain("cannot approve their own");

    const already = renderToString(
      <BreakGlassCardView
        record={breakGlass({ approvals: [CAROL] })}
        caller={caller}
        pending={false}
        onApprove={noop}
        onReject={noop}
        onRevoke={noop}
      />,
    );
    expect(already).not.toContain("Approve independently");
  });

  it("does not equate approval with executed recovery", () => {
    const approved = renderToString(
      <BreakGlassCardView
        record={breakGlass({
          status: RecoveryRequestStatus.Approved,
          approvals: [BOB, CAROL],
        })}
        caller={caller}
        pending={false}
        onApprove={noop}
        onReject={noop}
        onRevoke={noop}
      />,
    );
    expect(approved).toContain("does not mean a recovery");
    expect(approved).toContain("Revoke approved request");
  });

  it("renders transfer records without a transfer action", () => {
    const html = renderToString(
      <OwnershipTransferCardView
        record={transfer()}
        caller={caller}
        pending={false}
        onApprove={noop}
        onReject={noop}
      />,
    );
    expect(html).toContain("Approve independently");
    expect(html).toContain("never transfers organization or canister ownership");

    const requester = renderToString(
      <OwnershipTransferCardView
        record={transfer({ requested_by: CAROL })}
        caller={caller}
        pending={false}
        onApprove={noop}
        onReject={noop}
      />,
    );
    expect(requester).not.toContain("Approve independently");
    expect(requester).toContain("cannot approve their own");
  });
});
