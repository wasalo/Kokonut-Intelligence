import type { Principal } from "@icp-sdk/core/principal";

import type {
  Assignment,
  AssignmentType,
  AuthorityDomain,
  Circle,
  GovernanceAssignmentInput,
  GovernanceAuthorityDomainInput,
  GovernanceCircleInput,
  GovernanceObjectionInput,
  GovernanceProposalInput,
  GovernanceReviewInput,
  GovernanceRoleInput,
  GovernanceTensionInput,
  KokonutCoreActor,
  ObjectionType,
  Proposal,
  ProposalDecision,
  ProposalDecisionType,
  ProposalObjection,
  ProposalReview,
  ProposalType,
  RecusalStatus,
  ReviewStatus,
  ReviewType,
  Role,
  Tension,
  TensionLink,
  TensionType,
} from "@kokonut/icp-client";

import {
  collectPages,
  fromCandidOpt,
  REGISTRY_PAGE_SIZE,
  toCandidOpt,
  unwrap,
} from "./locationSetupData";

export type {
  Assignment,
  AuthorityDomain,
  Circle,
  Proposal,
  ProposalDecision,
  ProposalObjection,
  ProposalReview,
  Role,
  Tension,
};

// ---------------------------------------------------------------------------
// Circles + roles registry
// ---------------------------------------------------------------------------

export async function listCircles(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Circle[]> {
  return collectPages<Circle, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_governance_circles(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_circle_key),
    };
  });
}

export async function createCircle(
  actor: KokonutCoreActor,
  organizationId: string,
  circleKey: string,
  name: string,
  purpose: string,
  idempotencyKey: string,
): Promise<Circle> {
  const input: GovernanceCircleInput = {
    organization_id: organizationId,
    circle_key: circleKey.trim(),
    name: name.trim(),
    purpose: purpose.trim(),
    description: [],
    parent_circle_key: [],
    scope_type: { Organization: null },
    scope_id: [],
  };
  return unwrap(await actor.create_governance_circle(input, idempotencyKey));
}

export async function listRoles(
  actor: KokonutCoreActor,
  organizationId: string,
  circleKey: string,
): Promise<Role[]> {
  return collectPages<Role, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_governance_roles(
        organizationId,
        circleKey,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_role_key),
    };
  });
}

export async function createRole(
  actor: KokonutCoreActor,
  organizationId: string,
  circleKey: string,
  roleKey: string,
  name: string,
  purpose: string,
  idempotencyKey: string,
): Promise<Role> {
  const input: GovernanceRoleInput = {
    organization_id: organizationId,
    circle_key: circleKey,
    role_key: roleKey.trim(),
    name: name.trim(),
    purpose: purpose.trim(),
    effective_from_ns: [],
    effective_until_ns: [],
  };
  return unwrap(await actor.create_governance_role(input, idempotencyKey));
}

// ---------------------------------------------------------------------------
// Assignments + authority domains
// ---------------------------------------------------------------------------

export async function listAssignments(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Assignment[]> {
  return collectPages<Assignment, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_governance_assignments(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_assignment_key),
    };
  });
}

export async function createAssignment(
  actor: KokonutCoreActor,
  organizationId: string,
  assignmentKey: string,
  circleKey: string,
  roleKey: string,
  principal: Principal,
  idempotencyKey: string,
): Promise<Assignment> {
  const assignmentType: AssignmentType = { Primary: null };
  const input: GovernanceAssignmentInput = {
    organization_id: organizationId,
    assignment_key: assignmentKey.trim(),
    circle_key: circleKey,
    role_key: roleKey,
    principal,
    assignment_type: assignmentType,
    mandate: [],
    effective_from_ns: [],
    effective_until_ns: [],
  };
  return unwrap(await actor.create_governance_assignment(input, idempotencyKey));
}

export async function listAuthorityDomains(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<AuthorityDomain[]> {
  return collectPages<AuthorityDomain, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_governance_authority_domains(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_domain_key),
    };
  });
}

export async function createAuthorityDomain(
  actor: KokonutCoreActor,
  organizationId: string,
  domainKey: string,
  roleKey: string,
  domainType: string,
  idempotencyKey: string,
): Promise<AuthorityDomain> {
  const input: GovernanceAuthorityDomainInput = {
    organization_id: organizationId,
    domain_key: domainKey.trim(),
    role_key: roleKey,
    domain_type: domainType.trim(),
    authority_level: { Recommend: null },
    requires_human_approval: true,
  };
  return unwrap(await actor.create_governance_authority_domain(input, idempotencyKey));
}

// ---------------------------------------------------------------------------
// Tensions
// ---------------------------------------------------------------------------

export async function listTensions(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Tension[]> {
  return collectPages<Tension, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_governance_tensions(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_tension_key),
    };
  });
}

export async function createTension(
  actor: KokonutCoreActor,
  organizationId: string,
  tensionKey: string,
  title: string,
  reason: string,
  caller: Principal,
  idempotencyKey: string,
): Promise<Tension> {
  const links: TensionLink[] = [];
  const input: GovernanceTensionInput = {
    organization_id: organizationId,
    tension_key: tensionKey.trim(),
    title: title.trim(),
    description: toCandidOpt(reason.trim() === "" ? null : reason.trim()),
    tension_type: { Operational: null },
    severity: 3,
    urgency: 3,
    owner_principal: toCandidOpt(caller),
    owner_role_key: [],
    links,
  };
  const typeCheck: TensionType | null = null;
  void typeCheck;
  return unwrap(await actor.create_governance_tension(input, idempotencyKey));
}

export async function submitTension(
  actor: KokonutCoreActor,
  organizationId: string,
  tensionKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<Tension> {
  return unwrap(
    await actor.submit_governance_tension(organizationId, tensionKey, reason, idempotencyKey),
  );
}

export async function triageTension(
  actor: KokonutCoreActor,
  organizationId: string,
  tensionKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<Tension> {
  return unwrap(
    await actor.triage_governance_tension(organizationId, tensionKey, reason, idempotencyKey),
  );
}

// ---------------------------------------------------------------------------
// Proposals, objections, reviews + append-only decision history
// ---------------------------------------------------------------------------

export async function listProposals(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Proposal[]> {
  return collectPages<Proposal, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_governance_proposals(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_proposal_key),
    };
  });
}

export async function createProposal(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
  title: string,
  description: string,
  sourceTensionKey: string | null,
  idempotencyKey: string,
): Promise<Proposal> {
  const proposalType: ProposalType = { Process: null };
  const requiredReviews: ReviewType[] = [{ Harm: null }, { Minority: null }];
  const input: GovernanceProposalInput = {
    organization_id: organizationId,
    proposal_key: proposalKey.trim(),
    title: title.trim(),
    description: toCandidOpt(description.trim() === "" ? null : description.trim()),
    proposal_type: proposalType,
    circle_key: [],
    role_key: [],
    source_tension_key: toCandidOpt(sourceTensionKey),
    required_reviews: requiredReviews,
  };
  return unwrap(await actor.create_governance_proposal(input, idempotencyKey));
}

export async function submitProposal(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<Proposal> {
  return unwrap(
    await actor.submit_governance_proposal(organizationId, proposalKey, reason, idempotencyKey),
  );
}

export async function startProposalReview(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<Proposal> {
  return unwrap(
    await actor.start_governance_proposal_review(
      organizationId,
      proposalKey,
      reason,
      idempotencyKey,
    ),
  );
}

export async function approveProposal(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
  reason: string,
  evidence: string[],
  idempotencyKey: string,
): Promise<Proposal> {
  return unwrap(
    await actor.approve_governance_proposal(
      organizationId,
      proposalKey,
      reason,
      evidence,
      idempotencyKey,
    ),
  );
}

export async function rejectProposal(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<Proposal> {
  return unwrap(
    await actor.reject_governance_proposal(organizationId, proposalKey, reason, idempotencyKey),
  );
}

export async function implementProposal(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
  implementationSummary: string,
  implementationReference: string,
  reason: string,
  idempotencyKey: string,
): Promise<Proposal> {
  return unwrap(
    await actor.implement_governance_proposal(
      organizationId,
      proposalKey,
      implementationSummary,
      implementationReference,
      reason,
      idempotencyKey,
    ),
  );
}

export async function listObjections(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
): Promise<ProposalObjection[]> {
  return collectPages<ProposalObjection, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_governance_objections(
        organizationId,
        proposalKey,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_objection_key),
    };
  });
}

export async function raiseObjection(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
  objectionKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<ProposalObjection> {
  const objectionType: ObjectionType = { MaterialHarm: null };
  const input: GovernanceObjectionInput = {
    organization_id: organizationId,
    proposal_key: proposalKey,
    objection_key: objectionKey.trim(),
    objection_type: objectionType,
    reason: reason.trim(),
    evidence: [],
  };
  return unwrap(await actor.raise_governance_objection(input, idempotencyKey));
}

export async function resolveObjection(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
  objectionKey: string,
  resolutionSummary: string,
  reason: string,
  idempotencyKey: string,
): Promise<ProposalObjection> {
  return unwrap(
    await actor.resolve_governance_objection(
      organizationId,
      proposalKey,
      objectionKey,
      resolutionSummary,
      reason,
      idempotencyKey,
    ),
  );
}

export async function listReviews(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
): Promise<ProposalReview[]> {
  return collectPages<ProposalReview, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_governance_reviews(
        organizationId,
        proposalKey,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_review_key),
    };
  });
}

export async function recordReview(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
  reviewKey: string,
  reviewType: ReviewType,
  status: ReviewStatus,
  reason: string,
  evidence: string[],
  idempotencyKey: string,
): Promise<ProposalReview> {
  const input: GovernanceReviewInput = {
    organization_id: organizationId,
    proposal_key: proposalKey,
    review_key: reviewKey.trim(),
    review_type: reviewType,
    status,
    reason: reason.trim(),
    evidence,
  };
  return unwrap(await actor.record_governance_review(input, idempotencyKey));
}

export async function listDecisions(
  actor: KokonutCoreActor,
  organizationId: string,
  proposalKey: string,
): Promise<ProposalDecision[]> {
  return collectPages<ProposalDecision, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_governance_decisions(
        organizationId,
        proposalKey,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_decision_key),
    };
  });
}

// ---------------------------------------------------------------------------
// Closed-vocabulary label helpers (rendering only; authority stays on-chain).
// ---------------------------------------------------------------------------

export function circleStatusLabel(circle: Circle): string {
  return variantKey(circle.status);
}

export function roleStatusLabel(role: Role): string {
  return variantKey(role.status);
}

export function assignmentStatusLabel(assignment: Assignment): string {
  return variantKey(assignment.status);
}

export function recusalLabel(assignment: Assignment): string {
  const recusal: RecusalStatus = assignment.recusal_status;
  return variantKey(recusal);
}

export function tensionStatusLabel(tension: Tension): string {
  return variantKey(tension.status);
}

export function proposalStatusLabel(proposal: Proposal): string {
  return variantKey(proposal.status);
}

export function objectionStatusLabel(objection: ProposalObjection): string {
  return variantKey(objection.status);
}

export function objectionBlocksApproval(objection: ProposalObjection): boolean {
  if (variantKey(objection.status) !== "Open") return false;
  const type = variantKey(objection.objection_type);
  return type === "Material" || type === "MaterialHarm" || type === "Consent";
}

export function reviewStatusLabel(review: ProposalReview): string {
  return variantKey(review.status);
}

export function decisionTypeLabel(decision: ProposalDecision): string {
  return variantKey(decision.decision_type);
}

export function decisionTypeName(type: ProposalDecisionType): string {
  return variantKey(type);
}

export function variantKey(value: unknown): string {
  if (value === null || typeof value !== "object") return String(value);
  const keys = Object.keys(value as Record<string, unknown>);
  return keys[0] ?? String(value);
}

/** Required reviews still unsatisfied for an in-review proposal. */
export function unresolvedRequiredReviews(
  proposal: Proposal,
  reviews: ProposalReview[],
): ReviewType[] {
  return proposal.required_reviews.filter((reviewType) => {
    const typeKey = variantKey(reviewType);
    return !reviews.some(
      (review) =>
        variantKey(review.review_type) === typeKey && variantKey(review.status) === "Satisfied",
    );
  });
}

export function hasOpenBlockingObjection(objections: ProposalObjection[]): boolean {
  return objections.some(objectionBlocksApproval);
}

export function proposalCanApprove(
  proposal: Proposal,
  objections: ProposalObjection[],
  reviews: ProposalReview[],
): boolean {
  return (
    variantKey(proposal.status) === "InReview" &&
    !hasOpenBlockingObjection(objections) &&
    unresolvedRequiredReviews(proposal, reviews).length === 0
  );
}
