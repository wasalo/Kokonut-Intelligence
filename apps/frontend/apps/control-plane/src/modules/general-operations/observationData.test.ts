import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type {
  KokonutCoreActor,
  Observation,
  ObservationInput,
  ObservationStatus,
  PublicObservation,
} from "@kokonut/icp-client";

import { CoreErrorFailure } from "./locationSetupData";
import {
  canReviewObservation,
  createObservation,
  findPublicObservation,
  getObservation,
  getObservationRework,
  getPublicObservation,
  listObservations,
  rejectObservation,
  reworkObservation,
  submitObservation,
  verifyObservation,
} from "./observationData";

const ALICE = Principal.selfAuthenticating(new Uint8Array([1]));
const BOB = Principal.selfAuthenticating(new Uint8Array([2]));

function observation(id: string, status: ObservationStatus = { Draft: null }): Observation {
  return {
    id,
    organization_id: "org-1",
    location_id: "loc-1",
    farm_id: "farm-1",
    source: "field notebook",
    captured_at_ns: 41n,
    created_by: ALICE,
    created_at_ns: 42n,
    submitted_by: [],
    submitted_at_ns: [],
    reviewed_by: [],
    reviewed_at_ns: [],
    review_reason: [],
    status,
    evidence_digest: "ab".repeat(32),
    public_consent: true,
    public_summary: ["Approved summary"],
  };
}

function publicObservation(id: string): PublicObservation {
  return {
    id,
    organization_id: "org-1",
    location_id: "loc-1",
    farm_id: "farm-1",
    public_summary: "Approved summary",
    evidence_digest: "ab".repeat(32),
    reviewed_at_ns: 44n,
  };
}

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

describe("observation writes", () => {
  it("maps a draft and removes an empty public summary", async () => {
    let captured: { input: ObservationInput; key: string } | null = null;
    const actor = actorWith({
      create_observation: async (input: ObservationInput, key: string) => {
        captured = { input, key };
        return { Ok: observation("obs-1") };
      },
    });

    const created = await createObservation(
      actor,
      "org-1",
      "loc-1",
      "farm-1",
      {
        source: " field notebook ",
        capturedAtNs: 41n,
        publicConsent: true,
        publicSummary: "   ",
      },
      "obs-0001",
    );

    expect(captured).toEqual({
      input: {
        organization_id: "org-1",
        location_id: "loc-1",
        farm_id: "farm-1",
        source: "field notebook",
        captured_at_ns: 41n,
        public_consent: true,
        public_summary: [],
      },
      key: "obs-0001",
    });
    expect(created).toMatchObject({
      id: "obs-1",
      organizationId: "org-1",
      locationId: "loc-1",
      farmId: "farm-1",
      source: "field notebook",
      capturedAtNs: 41n,
      createdBy: ALICE,
      status: "draft",
      publicConsent: true,
      publicSummary: "Approved summary",
    });
  });

  it("preserves a non-empty trimmed summary", async () => {
    let captured: ObservationInput | null = null;
    const actor = actorWith({
      create_observation: async (input: ObservationInput) => {
        captured = input;
        return { Ok: observation("obs-1") };
      },
    });

    await createObservation(actor, "org-1", "loc-1", "farm-1", {
      source: "field notebook",
      capturedAtNs: 41n,
      publicConsent: false,
      publicSummary: " Approved summary ",
    }, "observation-key-0002");

    expect(captured).not.toBeNull();
    expect(captured!.public_consent).toBe(false);
    expect(captured!.public_summary).toEqual(["Approved summary"]);
  });

  it("submits with the organization, observation and attempt key", async () => {
    let captured: unknown[] | null = null;
    const actor = actorWith({
      submit_observation: async (...args: unknown[]) => {
        captured = args;
        return { Ok: observation("obs-1", { Submitted: null }) };
      },
    });

    await expect(submitObservation(actor, "org-1", "obs-1", "submit-key-0001")).resolves.toMatchObject({
      id: "obs-1",
      status: "submitted",
    });
    expect(captured).toEqual(["org-1", "obs-1", "submit-key-0001"]);
  });

  it("trims verify and reject reasons and forwards each review method", async () => {
    const calls: Array<{ method: string; args: unknown[] }> = [];
    const actor = actorWith({
      verify_observation: async (...args: unknown[]) => {
        calls.push({ method: "verify", args });
        return { Ok: observation("obs-1", { Verified: null }) };
      },
      reject_observation: async (...args: unknown[]) => {
        calls.push({ method: "reject", args });
        return { Ok: observation("obs-2", { Rejected: null }) };
      },
    });

    await expect(
      verifyObservation(actor, "org-1", "obs-1", " Confirmed ", "verify-key-0001"),
    ).resolves.toMatchObject({ status: "verified" });
    await expect(
      rejectObservation(actor, "org-1", "obs-2", " Insufficient ", "reject-key-0001"),
    ).resolves.toMatchObject({ status: "rejected" });
    expect(calls).toEqual([
      { method: "verify", args: ["org-1", "obs-1", "Confirmed", "verify-key-0001"] },
      { method: "reject", args: ["org-1", "obs-2", "Insufficient", "reject-key-0001"] },
    ]);
  });

  it("surfaces canister errors", async () => {
    const actor = actorWith({
      submit_observation: async () => ({ Err: { IdempotencyConflict: null } }),
    });

    await expect(submitObservation(actor, "org-1", "obs-1", "key")).rejects.toBeInstanceOf(
      CoreErrorFailure,
    );
  });
});

describe("observation reads", () => {
  it("maps every optional lifecycle field to a nullable value", async () => {
    const reviewed = observation("obs-1", { Verified: null });
    reviewed.submitted_by = [ALICE];
    reviewed.submitted_at_ns = [43n];
    reviewed.reviewed_by = [BOB];
    reviewed.reviewed_at_ns = [44n];
    reviewed.review_reason = ["Checked"];
    reviewed.public_summary = [];
    const actor = actorWith({
      get_my_observation: async () => ({ Ok: reviewed }),
    });

    await expect(getObservation(actor, "org-1", "obs-1")).resolves.toMatchObject({
      submittedBy: ALICE,
      submittedAtNs: 43n,
      reviewedBy: BOB,
      reviewedAtNs: 44n,
      reviewReason: "Checked",
      publicSummary: null,
      status: "verified",
    });
  });

  it("follows observation cursors and maps every page", async () => {
    const first = observation("obs-1");
    const second = observation("obs-2", { Submitted: null });
    const actor = actorWith({
      list_my_observations: async (
        organization: string,
        cursor: [] | [string],
        limit: [] | [number],
      ) => {
        expect(organization).toBe("org-1");
        expect(limit).toEqual([100]);
        if (cursor.length === 0) {
          return { Ok: { entries: [first], next_after_observation_id: ["obs-1"], scanned: 2 } };
        }
        expect(cursor).toEqual(["obs-1"]);
        return { Ok: { entries: [second], next_after_observation_id: [], scanned: 1 } };
      },
    });

    const entries = await listObservations(actor, "org-1");
    expect(entries.map((entry) => entry.id)).toEqual(["obs-1", "obs-2"]);
    expect(entries.map((entry) => entry.status)).toEqual(["draft", "submitted"]);
  });

  it("maps the allowlisted public projection", async () => {
    const actor = actorWith({
      get_public_observation: async () => ({ Ok: publicObservation("obs-1") }),
    });

    await expect(getPublicObservation(actor, "org-1", "obs-1")).resolves.toEqual({
      id: "obs-1",
      organizationId: "org-1",
      locationId: "loc-1",
      farmId: "farm-1",
      publicSummary: "Approved summary",
      evidenceDigest: "ab".repeat(32),
      reviewedAtNs: 44n,
    });
  });

  it("treats only NotFound as an absent public projection", async () => {
    const missing = actorWith({
      get_public_observation: async () => ({ Err: { NotFound: null } }),
    });
    await expect(findPublicObservation(missing, "org-1", "obs-1")).resolves.toBeNull();

    const available = actorWith({
      get_public_observation: async () => ({ Ok: publicObservation("obs-1") }),
    });
    await expect(findPublicObservation(available, "org-1", "obs-1")).resolves.toMatchObject({
      id: "obs-1",
    });

    const failed = actorWith({
      get_public_observation: async () => ({ Err: { StorageError: null } }),
    });
    await expect(findPublicObservation(failed, "org-1", "obs-1")).rejects.toBeInstanceOf(
      CoreErrorFailure,
    );
  });
});

describe("review controls", () => {
  it("allows only a distinct reviewer for a submitted observation", () => {
    const submitted = observation("obs-1", { Submitted: null });
    const actor = actorWith({ get_my_observation: async () => ({ Ok: submitted }) });

    return getObservation(actor, "org-1", "obs-1").then((record) => {
      expect(canReviewObservation(record, BOB)).toBe(true);
      expect(canReviewObservation(record, ALICE)).toBe(false);
      expect(canReviewObservation({ ...record, status: "draft" }, BOB)).toBe(false);
      expect(canReviewObservation({ ...record, status: "verified" }, BOB)).toBe(false);
    });
  });
});

describe("rework", () => {
  it("maps the rework status and attribution record", async () => {
    const rework = {
      organization_id: "org-1",
      observation_id: "obs-1",
      reason: "Clarified source",
      actor: ALICE,
      occurred_at_ns: 45n,
      previous_reviewer: [BOB],
      previous_reviewed_at_ns: [44n],
      previous_review_reason: ["Source is unclear"],
    };
    const actor = actorWith({
      get_my_observation: async () => ({ Ok: observation("obs-1", { Rework: null }) }),
      get_my_observation_rework: async () => ({ Ok: rework }),
    });

    await expect(getObservation(actor, "org-1", "obs-1")).resolves.toMatchObject({
      status: "rework",
    });
    await expect(getObservationRework(actor, "org-1", "obs-1")).resolves.toEqual({
      organizationId: "org-1",
      observationId: "obs-1",
      reason: "Clarified source",
      actor: ALICE,
      occurredAtNs: 45n,
      previousReviewer: BOB,
      previousReviewedAtNs: 44n,
      previousReviewReason: "Source is unclear",
    });
  });

  it("returns null for an observation without a rework record", async () => {
    const actor = actorWith({
      get_my_observation_rework: async () => ({ Err: { NotFound: null } }),
    });
    await expect(getObservationRework(actor, "org-1", "obs-1")).resolves.toBeNull();
  });

  it("trims the revised source and reason before sending them", async () => {
    let captured: unknown[] | null = null;
    const actor = actorWith({
      rework_observation: async (...args: unknown[]) => {
        captured = args;
        return { Ok: observation("obs-1", { Rework: null }) };
      },
    });

    await expect(
      reworkObservation(actor, "org-1", "obs-1", " revised ", " clearer ", "rework-key-0001"),
    ).resolves.toMatchObject({ status: "rework" });
    expect(captured).toEqual([
      "org-1",
      "obs-1",
      "revised",
      "clearer",
      "rework-key-0001",
    ]);
  });
});
