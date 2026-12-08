import { readFileSync } from "node:fs";
import { join } from "node:path";

import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type {
  Circle,
  KokonutCoreActor,
  Proposal,
  ProposalDecision,
  ProposalObjection,
  ProposalReview,
} from "@kokonut/icp-client";

import {
  createAssignment,
  createCircle,
  createProposal,
  createRole,
  createTension,
  hasOpenBlockingObjection,
  implementProposal,
  listCircles,
  listDecisions,
  listProposals,
  proposalCanApprove,
  submitProposal,
  submitTension,
  triageTension,
  unresolvedRequiredReviews,
  variantKey,
} from "./governanceData";

const actor1 = Principal.fromUint8Array(new Uint8Array([1, 2, 3, 4]));
const actor2 = Principal.fromUint8Array(new Uint8Array([5, 6, 7, 8]));

function ok<T>(value: T): { Ok: T } {
  return { Ok: value };
}

const circleFixture: Circle = {
  circle_key: "agri-circle",
  name: "Agriculture",
  purpose: "Care for land.",
  description: [],
  parent_circle_key: [],
  scope_type: { Organization: null },
  scope_id: [],
  status: { Draft: null },
  created_by: actor1,
  created_at_ns: 0n,
  updated_at_ns: 0n,
  retired_at_ns: [],
};

function proposalFixture(overrides: Partial<Proposal> = {}): Proposal {
  return {
    proposal_key: "proposal-1",
    title: "Clarify purpose",
    description: [],
    proposal_type: { Process: null },
    status: { InReview: null },
    proposed_by: actor1,
    circle_key: [],
    role_key: [],
    source_tension_key: [],
    required_reviews: [{ Harm: null }, { Minority: null }],
    approved_by: [],
    implementation_summary: [],
    implementation_reference: [],
    created_at_ns: 0n,
    updated_at_ns: 0n,
    ...overrides,
  };
}

function objectionFixture(overrides: Partial<ProposalObjection> = {}): ProposalObjection {
  return {
    objection_key: "objection-1",
    proposal_key: "proposal-1",
    objector: actor2,
    objection_type: { MaterialHarm: null },
    status: { Open: null },
    reason: "harm not assessed",
    evidence: [],
    resolution_summary: [],
    created_at_ns: 0n,
    updated_at_ns: 0n,
    ...overrides,
  };
}

function reviewFixture(overrides: Partial<ProposalReview> = {}): ProposalReview {
  return {
    review_key: "review-1",
    proposal_key: "proposal-1",
    reviewer: actor2,
    review_type: { Harm: null },
    status: { Satisfied: null },
    reason: "no harm found",
    evidence: [],
    created_at_ns: 0n,
    updated_at_ns: 0n,
    ...overrides,
  };
}

describe("governanceData typed client", () => {
  it("lists circles across pages + bounded page size", async () => {
    const calls: Array<{ cursor: [] | [string]; limit: [] | [number] }> = [];
    const actor = {
      list_governance_circles: (_org: string, cursor: [] | [string], limit: [] | [number]) => {
        calls.push({ cursor, limit });
        if (calls.length === 1) {
          return Promise.resolve(ok({ entries: [{ ...circleFixture, circle_key: "a" }], next_after_circle_key: ["a"], scanned: 1 }));
        }
        return Promise.resolve(ok({ entries: [{ ...circleFixture, circle_key: "b" }], next_after_circle_key: [], scanned: 1 }));
      },
    } as unknown as KokonutCoreActor;

    const circles = await listCircles(actor, "org-1");
    expect(circles.map((circle) => circle.circle_key)).toEqual(["a", "b"]);
    expect(calls[0]?.cursor).toEqual([]);
    expect(calls[1]?.cursor).toEqual(["a"]);
    expect((calls[0]?.limit ?? [])[0] ?? 0).toBeGreaterThan(0);
  });

  it("creates a circle with closed scope + canonical fields + idempotency key", async () => {
    let received: { input: Record<string, unknown>; key: string } | null = null;
    const actor = {
      create_governance_circle: (input: Record<string, unknown>, key: string) => {
        received = { input, key };
        return Promise.resolve(ok(circleFixture));
      },
    } as unknown as KokonutCoreActor;

    await createCircle(actor, "org-1", "agri-circle", "Agriculture", "Care for land.", "key-00000001");
    expect(received!.key).toBe("key-00000001");
    expect(received!.input).toMatchObject({
      organization_id: "org-1",
      circle_key: "agri-circle",
      name: "Agriculture",
      purpose: "Care for land.",
      scope_type: { Organization: null },
      description: [],
      parent_circle_key: [],
      scope_id: [],
    });
  });

  it("creates a role inside a circle", async () => {
    let received: { input: Record<string, unknown>; key: string } | null = null;
    const actor = {
      create_governance_role: (input: Record<string, unknown>, key: string) => {
        received = { input, key };
        return Promise.resolve(ok({}));
      },
    } as unknown as KokonutCoreActor;
    await createRole(actor, "org-1", "agri-circle", "steward", "Steward", "Tend.", "key-00000001");
    expect(received!.input).toMatchObject({
      organization_id: "org-1",
      circle_key: "agri-circle",
      role_key: "steward",
      name: "Steward",
      purpose: "Tend.",
    });
  });

  it("creates an assignment for a principal", async () => {
    let received: Record<string, unknown> | null = null;
    const actor = {
      create_governance_assignment: (input: Record<string, unknown>) => {
        received = input;
        return Promise.resolve(ok({}));
      },
    } as unknown as KokonutCoreActor;
    await createAssignment(actor, "org-1", "a-1", "agri-circle", "steward", actor2, "key-00000001");
    expect(received!).toMatchObject({
      organization_id: "org-1",
      assignment_key: "a-1",
      circle_key: "agri-circle",
      role_key: "steward",
      principal: actor2,
      assignment_type: { Primary: null },
    });
  });

  it("creates, submits + triages a tension", async () => {
    const calls: string[] = [];
    let createInput: Record<string, unknown> | null = null;
    const actor = {
      create_governance_tension: (input: Record<string, unknown>) => {
        createInput = input;
        calls.push("create");
        return Promise.resolve(ok({}));
      },
      submit_governance_tension: (org: string, key: string, reason: string, idem: string) => {
        calls.push(`submit:${org}:${key}:${reason}:${idem}`);
        return Promise.resolve(ok({}));
      },
      triage_governance_tension: (org: string, key: string, reason: string, idem: string) => {
        calls.push(`triage:${org}:${key}:${reason}:${idem}`);
        return Promise.resolve(ok({}));
      },
    } as unknown as KokonutCoreActor;

    await createTension(actor, "org-1", "t1", "Purpose stale", "Purpose no longer matches.", actor1, "key-00000001");
    await submitTension(actor, "org-1", "t1", "submit", "key-00000002");
    await triageTension(actor, "org-1", "t1", "triaged", "key-00000003");
    expect(calls[0]).toBe("create");
    expect(createInput!).toMatchObject({ tension_key: "t1", title: "Purpose stale", owner_principal: [actor1] });
    expect(calls[1]).toContain("submit:org-1:t1:submit");
    expect(calls[2]).toContain("triage:org-1:t1:triaged");
  });

  it("creates proposals with harm + minority required + submits + implements", async () => {
    let createInput: Record<string, unknown> | null = null;
    const actor = {
      create_governance_proposal: (input: Record<string, unknown>) => {
        createInput = input;
        return Promise.resolve(ok(proposalFixture()));
      },
      submit_governance_proposal: () => Promise.resolve(ok(proposalFixture())),
      implement_governance_proposal: () => Promise.resolve(ok(proposalFixture())),
    } as unknown as KokonutCoreActor;

    await createProposal(actor, "org-1", "p1", "Title", "Body", "t1", "key-00000001");
    expect(createInput!).toMatchObject({
      proposal_key: "p1",
      title: "Title",
      source_tension_key: ["t1"],
      required_reviews: [{ Harm: null }, { Minority: null }],
    });
    await submitProposal(actor, "org-1", "p1", "submit", "key-00000002");
    await implementProposal(actor, "org-1", "p1", "summary", "ref", "reason", "key-00000003");
  });

  it("lists proposals + append-only decision history + evidence + reason + timestamp + actor", async () => {
    const decision: ProposalDecision = {
      decision_key: "000000000000",
      proposal_key: "p1",
      decision_type: { Created: null },
      actor: actor1,
      reason: "created",
      evidence: ["evidence-1"],
      occurred_at_ns: 1n,
    };
    const actor = {
      list_governance_proposals: () => Promise.resolve(ok({ entries: [proposalFixture()], next_after_proposal_key: [], scanned: 1 })),
      list_governance_decisions: () => Promise.resolve(ok({ entries: [decision], next_after_decision_key: [], scanned: 1 })),
    } as unknown as KokonutCoreActor;
    expect(await listProposals(actor, "org-1")).toHaveLength(1);
    const decisions = await listDecisions(actor, "org-1", "p1");
    expect(decisions[0]?.decision_type).toEqual({ Created: null });
    expect(decisions[0]?.reason).toBe("created");
    expect(decisions[0]?.evidence).toEqual(["evidence-1"]);
    expect(decisions[0]?.occurred_at_ns).toBe(1n);
    expect(decisions[0]?.actor).toEqual(actor1);
  });
});

describe("approval gates + closed-vocabulary helpers", () => {
  it("variantKey reads the raw Candid tag", () => {
    expect(variantKey({ Harm: null })).toBe("Harm");
    expect(variantKey({ MaterialHarm: null })).toBe("MaterialHarm");
    expect(variantKey({ Created: null })).toBe("Created");
    expect(variantKey("x")).toBe("x");
  });

  it("unresolvedRequiredReviews lists required types lacking a satisfied review", () => {
    const proposal = proposalFixture();
    expect(unresolvedRequiredReviews(proposal, []).map(variantKey).sort()).toEqual(["Harm", "Minority"]);
    expect(unresolvedRequiredReviews(proposal, [reviewFixture()])).toEqual([{ Minority: null }]);
    expect(
      unresolvedRequiredReviews(proposal, [
        reviewFixture(),
        reviewFixture({ review_type: { Minority: null }, review_key: "review-2" }),
      ]),
    ).toEqual([]);
    expect(unresolvedRequiredReviews(proposal, [reviewFixture({ status: { Rejected: null } })])).toEqual([
      { Harm: null },
      { Minority: null },
    ]);
  });

  it("hasOpenBlockingObjection: open material/material-harm/consent blocks; resolved/non-material/withdrawn does not", () => {
    expect(hasOpenBlockingObjection([objectionFixture()])).toBe(true); // MaterialHarm open
    expect(hasOpenBlockingObjection([objectionFixture({ objection_type: { Consent: null } })])).toBe(true);
    expect(hasOpenBlockingObjection([objectionFixture({ objection_type: { Material: null } })])).toBe(true);
    expect(hasOpenBlockingObjection([objectionFixture({ status: { Resolved: null } })])).toBe(false);
    expect(hasOpenBlockingObjection([objectionFixture({ objection_type: { Clarity: null } })])).toBe(false);
    expect(hasOpenBlockingObjection([objectionFixture({ objection_type: { MaterialHarm: null }, status: { Withdrawn: null } })])).toBe(false);
  });

  it("proposalCanApprove requires InReview + no blocking objections + required reviews", () => {
    const reviews = [reviewFixture(), reviewFixture({ review_type: { Minority: null }, review_key: "review-2" })];
    expect(proposalCanApprove(proposalFixture(), [], reviews)).toBe(true);
    expect(proposalCanApprove(proposalFixture(), [objectionFixture()], reviews)).toBe(false);
    expect(proposalCanApprove(proposalFixture(), [], [reviewFixture()])).toBe(false);
    expect(proposalCanApprove(proposalFixture({ status: { Approved: null } }), [], reviews)).toBe(false);
  });
});

describe("governance screen wiring", () => {
  const root = join(process.cwd(), "apps/control-plane/src/modules/general-operations");
  const screenSource = readFileSync(join(root, "GovernanceScreen.tsx"), "utf8");
  const moduleSource = readFileSync(join(root, "GeneralOperationsModule.tsx"), "utf8");

  it("registers /ops/governance in the General Operations shell", () => {
    expect(moduleSource).toContain('to: "/ops/governance"');
    expect(moduleSource).toContain('path="governance"');
    expect(moduleSource).toContain("<GovernanceScreen />");
  });

  it("renders circle/role registry + assignment + authority-domain views", () => {
    expect(screenSource).toContain("Circles");
    expect(screenSource).toContain("Roles");
    expect(screenSource).toContain("Assignments");
    expect(screenSource).toContain("Authority domains");
    expect(screenSource).toContain("circle.circle_key");
  });

  it("renders tension submission + triage with role-aware controls", () => {
    expect(screenSource).toContain("Tensions");
    expect(screenSource).toContain("submitTension");
    expect(screenSource).toContain("triageTension");
    expect(screenSource).toContain("canManage");
    expect(screenSource).toContain("canReview");
    expect(screenSource).toContain("disabled={!canManage");
    expect(screenSource).toContain("disabled={!canReview");
  });

  it("renders proposal review + append-only decision history + objections + reviews + implementation", () => {
    expect(screenSource).toContain("Proposals");
    expect(screenSource).toContain("Proposal review + decision history");
    expect(screenSource).toContain("Decision history (append-only)");
    expect(screenSource).toContain("Objections");
    expect(screenSource).toContain("Reviews");
    expect(screenSource).toContain("Implementation evidence");
    expect(screenSource).toContain("approveProposal");
    expect(screenSource).toContain("implementProposal");
    expect(screenSource).toContain("raiseObjection");
    expect(screenSource).toContain("resolveObjection");
    expect(screenSource).toContain("recordReview");
    expect(screenSource).toContain("listDecisions");
  });

  it("renders safe denials + no capability claims + no out-of-scope protocols", () => {
    expect(screenSource).toContain("backend authority is checked on every call");
    expect(screenSource).toContain("Records grant no capability");
    expect(screenSource).not.toContain("Baal");
    expect(screenSource).not.toContain("Moloch");
  });
});
