import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type { KokonutCoreActor, Observation, RecoveryPolicy } from "@kokonut/icp-client";

import {
  configureRecoveryPolicy,
  getRecoveryPolicy,
  listRecoveryObservations,
  recoverOrganizationOwner,
} from "./recoveryData";

const ALICE = Principal.selfAuthenticating(new Uint8Array([1]));
const BOB = Principal.selfAuthenticating(new Uint8Array([2]));

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

function observation(id: string): Observation {
  return {
    id,
    organization_id: "org-1",
    location_id: "loc-1",
    farm_id: "farm-1",
    source: "enc:v1:abcd",
    captured_at_ns: 41n,
    created_by: ALICE,
    created_at_ns: 42n,
    submitted_by: [],
    submitted_at_ns: [],
    reviewed_by: [],
    reviewed_at_ns: [],
    review_reason: [],
    status: { Verified: null },
    evidence_digest: "ab".repeat(32),
    public_consent: true,
    public_summary: ["Public summary"],
  };
}

const policy: RecoveryPolicy = {
  organization_id: "org-1",
  recovery_principal: BOB,
  reason_digest: "ab".repeat(32),
  configured_by: ALICE,
  configured_at_ns: 43n,
};

describe("recovery policy data", () => {
  it("maps a policy into a UI-ready record", async () => {
    const actor = actorWith({
      get_recovery_policy: async () => ({ Ok: policy }),
    });

    await expect(getRecoveryPolicy(actor, "org-1")).resolves.toEqual({
      organizationId: "org-1",
      recoveryPrincipal: BOB,
      reasonDigest: "ab".repeat(32),
      configuredBy: ALICE,
      configuredAtNs: 43n,
    });
  });

  it("configures recovery with the organization, principal and case digest", async () => {
    let captured: unknown[] | null = null;
    const actor = actorWith({
      configure_recovery_policy: async (...args: unknown[]) => {
        captured = args;
        return { Ok: policy };
      },
    });

    await configureRecoveryPolicy(actor, "org-1", BOB, "ab".repeat(32));
    expect(captured).toEqual(["org-1", BOB, "ab".repeat(32)]);
  });
});

describe("recovery observations", () => {
  it("follows observation cursors through the recovery read path", async () => {
    const first = observation("obs-1");
    const second = observation("obs-2");
    const actor = actorWith({
      list_recovery_observations: async (
        _organization: string,
        cursor: [] | [string],
        limit: [] | [number],
      ) => {
        expect(limit).toEqual([100]);
        if (cursor.length === 0) {
          return { Ok: { entries: [first], next_after_observation_id: ["obs-1"], scanned: 2 } };
        }
        expect(cursor).toEqual(["obs-1"]);
        return { Ok: { entries: [second], next_after_observation_id: [], scanned: 1 } };
      },
    });

    const entries = await listRecoveryObservations(actor, "org-1");
    expect(entries.map((entry) => entry.id)).toEqual(["obs-1", "obs-2"]);
    expect(entries[0].source).toBe("enc:v1:abcd");
  });

  it("recovers ownership with the named principal and reason digest", async () => {
    let captured: unknown[] | null = null;
    const actor = actorWith({
      recover_organization_owner: async (...args: unknown[]) => {
        captured = args;
        return {
          Ok: {
            id: "org-1",
            name: "Adelphi",
            owner: BOB,
            created_at_ns: 0n,
          },
        };
      },
    });

    await expect(
      recoverOrganizationOwner(actor, "org-1", BOB, "cd".repeat(32)),
    ).resolves.toMatchObject({ owner: BOB });
    expect(captured).toEqual(["org-1", BOB, "cd".repeat(32)]);
  });
});
