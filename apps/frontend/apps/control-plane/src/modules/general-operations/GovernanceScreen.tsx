import { useEffect, useRef, useState, type FormEvent } from "react";

import { Principal } from "@icp-sdk/core/principal";
import type { Membership, Organization } from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { CoreErrorFailure } from "./locationSetupData";
import { listOrganizations } from "./locationSetupData";
import { getMyMembership, isOwner } from "./organizationAdminData";
import {
  approveProposal,
  assignmentStatusLabel,
  circleStatusLabel,
  createAssignment,
  createAuthorityDomain,
  createCircle,
  createProposal,
  createRole,
  createTension,
  decisionTypeLabel,
  hasOpenBlockingObjection,
  implementProposal,
  listAssignments,
  listAuthorityDomains,
  listCircles,
  listDecisions,
  listObjections,
  listProposals,
  listReviews,
  listRoles,
  listTensions,
  objectionBlocksApproval,
  objectionStatusLabel,
  proposalCanApprove,
  proposalStatusLabel,
  raiseObjection,
  recordReview,
  rejectProposal,
  resolveObjection,
  reviewStatusLabel,
  roleStatusLabel,
  startProposalReview,
  submitProposal,
  submitTension,
  triageTension,
  tensionStatusLabel,
  unresolvedRequiredReviews,
  variantKey,
  type Assignment,
  type AuthorityDomain,
  type Circle,
  type Proposal,
  type ProposalDecision,
  type ProposalObjection,
  type ProposalReview,
  type Role,
  type Tension,
} from "./governanceData";

function errorMessage(error: unknown): string {
  if (error instanceof CoreErrorFailure) return error.message;
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function shortPrincipal(principal: Principal): string {
  const text = principal.toText();
  return text.length <= 15 ? text : `${text.slice(0, 8)}…${text.slice(-5)}`;
}

function timestamp(value: bigint): string {
  const ms = Number(value / 1_000_000n);
  if (!Number.isFinite(ms) || ms <= 0) return "unknown";
  return new Date(ms).toISOString();
}

let attemptCounter = 0;
function idempotencyKey(tag: string): string {
  attemptCounter += 1;
  const random = typeof crypto !== "undefined" && "randomUUID" in crypto
    ? crypto.randomUUID()
    : `${Date.now()}-${attemptCounter}`;
  return `${tag}-${random}`.slice(0, 120);
}

export function GovernanceScreen() {
  const { state: sessionState, actor, restoring, configured } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const callerPrincipalText = sessionState.status === "signed-in" ? sessionState.principal : "";
  const callerPrincipal = callerPrincipalText === "" ? Principal.anonymous() : Principal.fromText(callerPrincipalText);

  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [membership, setMembership] = useState<Membership | null>(null);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [busy, setBusy] = useState(false);

  const selectedOrganization = organizations.find((organization) => organization.id === organizationId) ?? null;
  const callerIsOwner =
    selectedOrganization !== null &&
    (selectedOrganization.owner.toText() === callerPrincipalText ||
      (membership !== null && isOwner(membership.role)));
  const canRead = signedIn && organizationId !== "" && actor !== null;
  const canManage = canRead && callerIsOwner;
  const canReview = canRead && (callerIsOwner || membership !== null);

  // Registry
  const [circles, setCircles] = useState<Circle[]>([]);
  const [roles, setRoles] = useState<Role[]>([]);
  const [assignments, setAssignments] = useState<Assignment[]>([]);
  const [authorityDomains, setAuthorityDomains] = useState<AuthorityDomain[]>([]);
  const [selectedCircleKey, setSelectedCircleKey] = useState("");
  const [circleKey, setCircleKey] = useState("");
  const [circleName, setCircleName] = useState("");
  const [circlePurpose, setCirclePurpose] = useState("");
  const [roleKey, setRoleKey] = useState("");
  const [roleName, setRoleName] = useState("");
  const [rolePurpose, setRolePurpose] = useState("");
  const [assignmentKey, setAssignmentKey] = useState("");
  const [assignmentRoleKey, setAssignmentRoleKey] = useState("");
  const [assigneePrincipal, setAssigneePrincipal] = useState("");
  const [domainKey, setDomainKey] = useState("");
  const [domainRoleKey, setDomainRoleKey] = useState("");
  const [domainType, setDomainType] = useState("");

  // Tensions
  const [tensions, setTensions] = useState<Tension[]>([]);
  const [tensionKey, setTensionKey] = useState("");
  const [tensionTitle, setTensionTitle] = useState("");
  const [tensionDescription, setTensionDescription] = useState("");

  // Proposals
  const [proposals, setProposals] = useState<Proposal[]>([]);
  const [proposalKey, setProposalKey] = useState("");
  const [proposalTitle, setProposalTitle] = useState("");
  const [proposalDescription, setProposalDescription] = useState("");
  const [sourceTensionKey, setSourceTensionKey] = useState("");
  const [selectedProposalKey, setSelectedProposalKey] = useState("");
  const [objections, setObjections] = useState<ProposalObjection[]>([]);
  const [reviews, setReviews] = useState<ProposalReview[]>([]);
  const [decisions, setDecisions] = useState<ProposalDecision[]>([]);
  const [objectionKey, setObjectionKey] = useState("");
  const [objectionReason, setObjectionReason] = useState("");
  const [reviewReason, setReviewReason] = useState("");
  const [reviewEvidence, setReviewEvidence] = useState("");
  const [implementationSummary, setImplementationSummary] = useState("");
  const [implementationReference, setImplementationReference] = useState("");

  const refreshCounter = useRef(0);

  const reloadRegistry = async () => {
    if (!actor || organizationId === "") return;
    const organizationActor = actor;
    const [loadedCircles, loadedAssignments, loadedDomains, loadedTensions, loadedProposals] = await Promise.all([
      listCircles(organizationActor, organizationId),
      listAssignments(organizationActor, organizationId),
      listAuthorityDomains(organizationActor, organizationId),
      listTensions(organizationActor, organizationId),
      listProposals(organizationActor, organizationId),
    ]);
    setCircles(loadedCircles);
    setAssignments(loadedAssignments);
    setAuthorityDomains(loadedDomains);
    setTensions(loadedTensions);
    setProposals(loadedProposals);
    const circleKeyToLoad =
      selectedCircleKey !== "" && loadedCircles.some((circle) => circle.circle_key === selectedCircleKey)
        ? selectedCircleKey
        : loadedCircles[0]?.circle_key ?? "";
    setSelectedCircleKey(circleKeyToLoad);
    if (circleKeyToLoad !== "") {
      setRoles(await listRoles(organizationActor, organizationId, circleKeyToLoad));
    } else {
      setRoles([]);
    }
  };

  // Load organizations.
  useEffect(() => {
    if (!actor || !signedIn) {
      setOrganizations([]);
      setOrganizationId("");
      setMembership(null);
      return;
    }
    let active = true;
    void listOrganizations(actor)
      .then((loaded) => {
        if (!active) return;
        setOrganizations(loaded);
        setOrganizationId((selected) =>
          selected !== "" && loaded.some((organization) => organization.id === selected)
            ? selected
            : loaded[0]?.id ?? "",
        );
      })
      .catch((caught: unknown) => {
        if (active) setError(errorMessage(caught));
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn]);

  // Load membership + governance for the selected organization.
  useEffect(() => {
    if (!actor || !signedIn || organizationId === "") {
      setCircles([]);
      setRoles([]);
      setAssignments([]);
      setAuthorityDomains([]);
      setTensions([]);
      setProposals([]);
      setMembership(null);
      return;
    }
    let active = true;
    const ticket = ++refreshCounter.current;
    void (async () => {
      try {
        const loadedMembership = await getMyMembership(actor, organizationId).catch(() => null);
        if (!active || refreshCounter.current !== ticket) return;
        setMembership(loadedMembership);
        await reloadRegistry();
      } catch (caught: unknown) {
        if (active) setError(errorMessage(caught));
      }
    })();
    return () => {
      active = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [actor, signedIn, organizationId]);

  // Load roles for the selected circle.
  useEffect(() => {
    if (!actor || !signedIn || organizationId === "" || selectedCircleKey === "") {
      setRoles([]);
      return;
    }
    let active = true;
    void listRoles(actor, organizationId, selectedCircleKey)
      .then((loaded) => {
        if (active) setRoles(loaded);
      })
      .catch(() => {
        if (active) setRoles([]);
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, organizationId, selectedCircleKey]);

  // Load proposal objections/reviews/decision history for the selected proposal.
  useEffect(() => {
    if (!actor || !signedIn || organizationId === "" || selectedProposalKey === "") {
      setObjections([]);
      setReviews([]);
      setDecisions([]);
      return;
    }
    let active = true;
    const organizationActor = actor;
    void Promise.all([
      listObjections(organizationActor, organizationId, selectedProposalKey),
      listReviews(organizationActor, organizationId, selectedProposalKey),
      listDecisions(organizationActor, organizationId, selectedProposalKey),
    ])
      .then(([loadedObjections, loadedReviews, loadedDecisions]) => {
        if (!active) return;
        setObjections(loadedObjections);
        setReviews(loadedReviews);
        setDecisions(loadedDecisions);
      })
      .catch((caught: unknown) => {
        if (active) setError(errorMessage(caught));
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn, organizationId, selectedProposalKey]);

  async function run(action: () => Promise<unknown>, success: string): Promise<boolean> {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      await action();
      setNotice(success);
      await reloadRegistry();
      // Reload detail views for the selected proposal.
      if (actor && organizationId !== "" && selectedProposalKey !== "") {
        const [loadedObjections, loadedReviews, loadedDecisions] = await Promise.all([
          listObjections(actor, organizationId, selectedProposalKey),
          listReviews(actor, organizationId, selectedProposalKey),
          listDecisions(actor, organizationId, selectedProposalKey),
        ]);
        setObjections(loadedObjections);
        setReviews(loadedReviews);
        setDecisions(loadedDecisions);
      }
      return true;
    } catch (caught: unknown) {
      setError(errorMessage(caught));
      return false;
    } finally {
      setBusy(false);
    }
  }

  // --- Forms ---------------------------------------------------------------

  async function onCreateCircle(event: FormEvent) {
    event.preventDefault();
    if (!actor || !canManage) return;
    const ok = await run(
      () => createCircle(actor, organizationId, circleKey, circleName, circlePurpose, idempotencyKey("circle")),
      "Circle created.",
    );
    if (ok) {
      setCircleKey("");
      setCircleName("");
      setCirclePurpose("");
    }
  }

  async function onCreateRole(event: FormEvent) {
    event.preventDefault();
    if (!actor || !canManage || selectedCircleKey === "") return;
    const ok = await run(
      () => createRole(actor, organizationId, selectedCircleKey, roleKey, roleName, rolePurpose, idempotencyKey("role")),
      "Role created.",
    );
    if (ok) {
      setRoleKey("");
      setRoleName("");
      setRolePurpose("");
    }
  }

  async function onCreateAssignment(event: FormEvent) {
    event.preventDefault();
    if (!actor || !canManage || selectedCircleKey === "" || assigneePrincipal.trim() === "") return;
    let principal: Principal;
    try {
      principal = Principal.fromText(assigneePrincipal.trim());
    } catch {
      setError("Enter a valid assignee principal.");
      return;
    }
    const ok = await run(
      () =>
        createAssignment(
          actor,
          organizationId,
          assignmentKey,
          selectedCircleKey,
          assignmentRoleKey,
          principal,
          idempotencyKey("assignment"),
        ),
      "Assignment created.",
    );
    if (ok) {
      setAssignmentKey("");
      setAssignmentRoleKey("");
      setAssigneePrincipal("");
    }
  }

  async function onCreateAuthorityDomain(event: FormEvent) {
    event.preventDefault();
    if (!actor || !canManage) return;
    const ok = await run(
      () => createAuthorityDomain(actor, organizationId, domainKey, domainRoleKey, domainType, idempotencyKey("domain")),
      "Authority domain recorded.",
    );
    if (ok) {
      setDomainKey("");
      setDomainRoleKey("");
      setDomainType("");
    }
  }

  async function onCreateTension(event: FormEvent) {
    event.preventDefault();
    if (!actor || !canRead) return;
    const ok = await run(
      () => createTension(actor, organizationId, tensionKey, tensionTitle, tensionDescription, callerPrincipal, idempotencyKey("tension")),
      "Tension created.",
    );
    if (ok) {
      setTensionKey("");
      setTensionTitle("");
      setTensionDescription("");
    }
  }

  async function onCreateProposal(event: FormEvent) {
    event.preventDefault();
    if (!actor || !canManage) return;
    const ok = await run(
      () =>
        createProposal(
          actor,
          organizationId,
          proposalKey,
          proposalTitle,
          proposalDescription,
          sourceTensionKey.trim() === "" ? null : sourceTensionKey.trim(),
          idempotencyKey("proposal"),
        ),
      "Proposal created.",
    );
    if (ok) {
      setProposalKey("");
      setProposalTitle("");
      setProposalDescription("");
      setSourceTensionKey("");
    }
  }

  const selectedProposal = proposals.find((proposal) => proposal.proposal_key === selectedProposalKey) ?? null;
  const canApproveSelected = selectedProposal !== null && proposalCanApprove(selectedProposal, objections, reviews);
  const openBlockingObjections = hasOpenBlockingObjection(objections);
  const missingRequiredReviews = selectedProposal === null ? [] : unresolvedRequiredReviews(selectedProposal, reviews);

  return (
    <section aria-labelledby="governance-heading" className="governance-screen">
      <p className="eyebrow">Governance</p>
      <h2 id="governance-heading">Governance</h2>
      <p className="lead">
        Circles, roles, assignments, authority domains, tensions, proposals, objections, reviews and append-only
        decision history. Records grant no capability; backend authority is checked on every call.
      </p>

      {restoring ? <p role="status">Restoring session…</p> : null}
      {!configured ? <p role="note">ICP is not configured; connect a signed-in session with governance access.</p> : null}
      {!signedIn ? <p role="note">Sign in to read and work on organization governance.</p> : null}

      {error ? (
        <p className="location-setup__alert" role="alert">{error}</p>
      ) : null}
      {notice ? (
        <p className="migration-note" role="status">{notice}</p>
      ) : null}

      <label className="field">
        <span>Organization</span>
        <select
          value={organizationId}
          onChange={(event) => setOrganizationId(event.target.value)}
          disabled={!signedIn || organizations.length === 0}
        >
          {organizations.length === 0 ? <option value="">No organizations</option> : null}
          {organizations.map((organization) => (
            <option key={organization.id} value={organization.id}>{organization.name}</option>
          ))}
        </select>
      </label>

      <p className="migration-note" data-testid="role-summary">
        Access: {canRead ? "read" : "none"} · {canManage ? "manage" : "no manage"} · {canReview ? "review" : "no review"}
      </p>

      {/* Circles + roles registry */}
      <article className="workflow-card" aria-labelledby="circles-heading">
        <h3 id="circles-heading">Circles</h3>
        {circles.length === 0 ? <p>No circles yet.</p> : (
          <ul>
            {circles.map((circle) => (
              <li key={circle.circle_key}>
                <button type="button" className="secondary-action" onClick={() => setSelectedCircleKey(circle.circle_key)}>
                  {circle.name}
                </button>{" "}
                <code>{circle.circle_key}</code> · {circleStatusLabel(circle)} · {circle.purpose}
              </li>
            ))}
          </ul>
        )}
        <form onSubmit={(event) => void onCreateCircle(event)} aria-label="Create circle">
          <label className="field"><span>Circle key</span><input value={circleKey} onChange={(e) => setCircleKey(e.target.value)} required /></label>
          <label className="field"><span>Name</span><input value={circleName} onChange={(e) => setCircleName(e.target.value)} required /></label>
          <label className="field"><span>Purpose</span><input value={circlePurpose} onChange={(e) => setCirclePurpose(e.target.value)} required /></label>
          <button type="submit" disabled={!canManage || busy}>Create circle</button>
        </form>
      </article>

      <article className="workflow-card" aria-labelledby="roles-heading">
        <h3 id="roles-heading">Roles</h3>
        {selectedCircleKey === "" ? <p>Select a circle.</p> : (
          roles.length === 0 ? <p>No roles in this circle.</p> : (
            <ul>
              {roles.map((role) => (
                <li key={role.role_key}>
                  <strong>{role.name}</strong> <code>{role.role_key}</code> · {roleStatusLabel(role)} · {role.purpose}
                </li>
              ))}
            </ul>
          )
        )}
        <form onSubmit={(event) => void onCreateRole(event)} aria-label="Create role">
          <label className="field"><span>Role key</span><input value={roleKey} onChange={(e) => setRoleKey(e.target.value)} required /></label>
          <label className="field"><span>Name</span><input value={roleName} onChange={(e) => setRoleName(e.target.value)} required /></label>
          <label className="field"><span>Purpose</span><input value={rolePurpose} onChange={(e) => setRolePurpose(e.target.value)} required /></label>
          <button type="submit" disabled={!canManage || busy || selectedCircleKey === ""}>Create role</button>
        </form>
      </article>

      <article className="workflow-card" aria-labelledby="assignments-heading">
        <h3 id="assignments-heading">Assignments</h3>
        {assignments.length === 0 ? <p>No assignments yet.</p> : (
          <ul>
            {assignments.map((assignment) => (
              <li key={assignment.assignment_key}>
                <code>{assignment.assignment_key}</code> · <strong>{assignment.role_key}</strong> ·{" "}
                {shortPrincipal(assignment.principal)} · {assignmentStatusLabel(assignment)}
                {variantKey(assignment.recusal_status) !== "Clear" ? ` · recusal ${variantKey(assignment.recusal_status)}` : ""}
                {fromOpt(assignment.effective_from_ns) !== null ? ` · from ${timestamp(fromOpt(assignment.effective_from_ns)!)}` : ""}
                {fromOpt(assignment.effective_until_ns) !== null ? ` · until ${timestamp(fromOpt(assignment.effective_until_ns)!)}` : ""}
              </li>
            ))}
          </ul>
        )}
        <form onSubmit={(event) => void onCreateAssignment(event)} aria-label="Create assignment">
          <label className="field"><span>Assignment key</span><input value={assignmentKey} onChange={(e) => setAssignmentKey(e.target.value)} required /></label>
          <label className="field"><span>Role key</span><input value={assignmentRoleKey} onChange={(e) => setAssignmentRoleKey(e.target.value)} required /></label>
          <label className="field"><span>Assignee principal</span><input value={assigneePrincipal} onChange={(e) => setAssigneePrincipal(e.target.value)} required /></label>
          <button type="submit" disabled={!canManage || busy || selectedCircleKey === ""}>Create assignment</button>
        </form>
      </article>

      <article className="workflow-card" aria-labelledby="domains-heading">
        <h3 id="domains-heading">Authority domains</h3>
        {authorityDomains.length === 0 ? <p>No authority domains recorded.</p> : (
          <ul>
            {authorityDomains.map((domain) => (
              <li key={domain.domain_key}>
                <code>{domain.domain_key}</code> · {domain.role_key} · {domain.domain_type} ·{" "}
                {variantKey(domain.authority_level)} · {variantKey(domain.status)}
                {domain.requires_human_approval ? " · human approval" : ""}
              </li>
            ))}
          </ul>
        )}
        <form onSubmit={(event) => void onCreateAuthorityDomain(event)} aria-label="Create authority domain">
          <label className="field"><span>Domain key</span><input value={domainKey} onChange={(e) => setDomainKey(e.target.value)} required /></label>
          <label className="field"><span>Role key</span><input value={domainRoleKey} onChange={(e) => setDomainRoleKey(e.target.value)} required /></label>
          <label className="field"><span>Domain type</span><input value={domainType} onChange={(e) => setDomainType(e.target.value)} required /></label>
          <button type="submit" disabled={!canManage || busy}>Create authority domain</button>
        </form>
      </article>

      {/* Tensions */}
      <article className="workflow-card" aria-labelledby="tensions-heading">
        <h3 id="tensions-heading">Tensions</h3>
        {tensions.length === 0 ? <p>No tensions recorded.</p> : (
          <ul>
            {tensions.map((tension) => (
              <li key={tension.tension_key}>
                <code>{tension.tension_key}</code> · <strong>{tension.title}</strong> · {tensionStatusLabel(tension)} ·{" "}
                {variantKey(tension.tension_type)} · severity {tension.severity} · urgency {tension.urgency}
                {fromOpt(tension.owner_principal) !== null ? ` · owner ${shortPrincipal((fromOpt(tension.owner_principal) as Principal))}` : ""}
                {fromOpt(tension.owner_role_key) !== null ? ` · owner role ${fromOpt(tension.owner_role_key)}` : ""}
                {tension.links.length > 0 ? ` · ${tension.links.length} links` : ""}
                <div>
                  <button
                    type="button"
                    disabled={!canManage || busy || variantKey(tension.status) !== "Draft"}
                    onClick={() =>
                      void run(
                        () => submitTension(actor!, organizationId, tension.tension_key, "submit for triage", idempotencyKey("tension-submit")),
                        "Tension submitted.",
                      )
                    }
                  >
                    Submit
                  </button>{" "}
                  <button
                    type="button"
                    disabled={!canReview || busy || variantKey(tension.status) !== "Submitted"}
                    onClick={() =>
                      void run(
                        () => triageTension(actor!, organizationId, tension.tension_key, "triage complete", idempotencyKey("tension-triage")),
                        "Tension triaged.",
                      )
                    }
                  >
                    Triage
                  </button>
                </div>
              </li>
            ))}
          </ul>
        )}
        <form onSubmit={(event) => void onCreateTension(event)} aria-label="Create tension">
          <label className="field"><span>Tension key</span><input value={tensionKey} onChange={(e) => setTensionKey(e.target.value)} required /></label>
          <label className="field"><span>Title</span><input value={tensionTitle} onChange={(e) => setTensionTitle(e.target.value)} required /></label>
          <label className="field"><span>Description</span><input value={tensionDescription} onChange={(e) => setTensionDescription(e.target.value)} /></label>
          <button type="submit" disabled={!canRead || busy}>Create tension</button>
        </form>
      </article>

      {/* Proposals */}
      <article className="workflow-card" aria-labelledby="proposals-heading">
        <h3 id="proposals-heading">Proposals</h3>
        {proposals.length === 0 ? <p>No proposals recorded.</p> : (
          <ul>
            {proposals.map((proposal) => (
              <li key={proposal.proposal_key}>
                <button type="button" className="secondary-action" onClick={() => setSelectedProposalKey(proposal.proposal_key)}>
                  {proposal.title}
                </button>{" "}
                <code>{proposal.proposal_key}</code> · {proposalStatusLabel(proposal)} · {variantKey(proposal.proposal_type)}
                {fromOpt(proposal.source_tension_key) !== null ? ` · tension ${fromOpt(proposal.source_tension_key)}` : ""}
                {fromOpt(proposal.approved_by) !== null ? ` · approved by ${shortPrincipal(fromOpt(proposal.approved_by) as Principal)}` : ""}
              </li>
            ))}
          </ul>
        )}
        <form onSubmit={(event) => void onCreateProposal(event)} aria-label="Create proposal">
          <label className="field"><span>Proposal key</span><input value={proposalKey} onChange={(e) => setProposalKey(e.target.value)} required /></label>
          <label className="field"><span>Title</span><input value={proposalTitle} onChange={(e) => setProposalTitle(e.target.value)} required /></label>
          <label className="field"><span>Description</span><input value={proposalDescription} onChange={(e) => setProposalDescription(e.target.value)} /></label>
          <label className="field"><span>Source tension key</span><input value={sourceTensionKey} onChange={(e) => setSourceTensionKey(e.target.value)} /></label>
          <button type="submit" disabled={!canManage || busy}>Create proposal</button>
        </form>
      </article>

      {/* Proposal review + decision views */}
      {selectedProposalKey === "" ? <p>Select a proposal to see objections, reviews and decision history.</p> : (
        <article className="workflow-card" aria-labelledby="proposal-detail-heading">
          <h3 id="proposal-detail-heading">Proposal review + decision history</h3>
          <p>
            <strong>{selectedProposal?.title ?? selectedProposalKey}</strong> · {selectedProposal === null ? "" : proposalStatusLabel(selectedProposal)}
          </p>
          {/* Gates */}
          <ul data-testid="approval-gates">
            <li>{openBlockingObjectionLabel(openBlockingObjections)}</li>
            <li>{missingRequiredReviews.length === 0 ? "No required reviews unresolved" : `Unresolved required reviews: ${missingRequiredReviews.map(variantKey).join(", ")}`}</li>
            <li>{canApproveSelected ? "Ready for independent approval" : "Not ready for approval"}</li>
          </ul>

          {/* Objections */}
          <h4>Objections</h4>
          {objections.length === 0 ? <p>No objections.</p> : (
            <ul>
              {objections.map((objection) => (
                <li key={objection.objection_key}>
                  <code>{objection.objection_key}</code> · {variantKey(objection.objection_type)} · {objectionStatusLabel(objection)} ·{" "}
                  {objection.reason} · {shortPrincipal(objection.objector)}
                  {objectionBlocksApproval(objection) ? " · blocking" : ""}
                  {objection.evidence.length > 0 ? ` · evidence ${objection.evidence.join(", ")}` : ""}
                  {fromOpt(objection.resolution_summary) !== null ? ` · resolution ${fromOpt(objection.resolution_summary)}` : ""}
                  {objectionStatusLabel(objection) === "Open" ? (
                    <div>
                      <button
                        type="button"
                        disabled={!canReview || busy}
                        onClick={() =>
                          void run(
                            () =>
                              resolveObjection(
                                actor!,
                                organizationId,
                                selectedProposalKey,
                                objection.objection_key,
                                "addressed",
                                "resolve objection",
                                idempotencyKey("objection-resolve"),
                              ),
                            "Objection resolved.",
                          )
                        }
                      >
                        Resolve
                      </button>
                    </div>
                  ) : null}
                </li>
              ))}
            </ul>
          )}
          <form
            onSubmit={(event) => {
              event.preventDefault();
              if (!actor || !canReview || objectionKey.trim() === "") return;
              void run(
                () => raiseObjection(actor, organizationId, selectedProposalKey, objectionKey, objectionReason, idempotencyKey("objection")),
                "Objection raised.",
              ).then((ok) => {
                if (ok) {
                  setObjectionKey("");
                  setObjectionReason("");
                }
              });
            }}
            aria-label="Raise objection"
          >
            <label className="field"><span>Objection key</span><input value={objectionKey} onChange={(e) => setObjectionKey(e.target.value)} required /></label>
            <label className="field"><span>Reason</span><input value={objectionReason} onChange={(e) => setObjectionReason(e.target.value)} required /></label>
            <button type="submit" disabled={!canReview || busy}>Raise material-harm objection</button>
          </form>

          {/* Reviews */}
          <h4>Reviews</h4>
          {reviews.length === 0 ? <p>No reviews recorded.</p> : (
            <ul>
              {reviews.map((review) => (
                <li key={review.review_key}>
                  <code>{review.review_key}</code> · {variantKey(review.review_type)} · {reviewStatusLabel(review)} ·{" "}
                  {review.reason} · {shortPrincipal(review.reviewer)}
                  {review.evidence.length > 0 ? ` · evidence ${review.evidence.join(", ")}` : ""}
                </li>
              ))}
            </ul>
          )}
          <form
            onSubmit={(event) => {
              event.preventDefault();
              if (!actor || !canReview) return;
              const evidence = reviewEvidence.split(",").map((value) => value.trim()).filter((value) => value !== "");
              const firstMissingReview = missingRequiredReviews[0] ?? { Harm: null };
              const reviewKey = `review-${variantKey(firstMissingReview)}-${Date.now()}`.slice(0, 120);
              void run(
                () =>
                  recordReview(
                    actor,
                    organizationId,
                    selectedProposalKey,
                    reviewKey,
                    firstMissingReview,
                    { Satisfied: null },
                    reviewReason || "review recorded",
                    evidence,
                    idempotencyKey("review"),
                  ),
                "Review recorded.",
              ).then((ok) => {
                if (ok) setReviewReason("");
              });
            }}
            aria-label="Record review"
          >
            <label className="field"><span>Review reason</span><input value={reviewReason} onChange={(e) => setReviewReason(e.target.value)} /></label>
            <label className="field"><span>Evidence (comma-separated)</span><input value={reviewEvidence} onChange={(e) => setReviewEvidence(e.target.value)} /></label>
            <button type="submit" disabled={!canReview || busy}>Record satisfied review</button>
          </form>
          <form
            onSubmit={(event) => {
              event.preventDefault();
              if (!actor || !canReview) return;
              const key = `implementation-check-${Date.now()}`.slice(0, 120);
              void run(
                () =>
                  recordReview(
                    actor,
                    organizationId,
                    selectedProposalKey,
                    key,
                    { Harm: null },
                    { Rejected: null },
                    reviewReason || "review rejected",
                    [],
                    idempotencyKey("review-rejected"),
                  ),
                "Review recorded (rejected).",
              );
            }}
            aria-label="Record rejected review"
          >
            <button type="submit" disabled={!canReview || busy}>Record rejected review</button>
          </form>

          {/* Lifecycle actions */}
          <h4>Lifecycle</h4>
          <div className="governance-actions">
            <button
              type="button"
              disabled={!canManage || busy || variantKey(selectedProposal?.status ?? { Draft: null }) !== "Draft"}
              onClick={() =>
                void run(
                  () => submitProposal(actor!, organizationId, selectedProposalKey, "submit", idempotencyKey("proposal-submit")),
                  "Proposal submitted.",
                )
              }
            >
              Submit
            </button>
            <button
              type="button"
              disabled={!canReview || busy || variantKey(selectedProposal?.status ?? { Draft: null }) !== "Submitted"}
              onClick={() =>
                void run(
                  () => startProposalReview(actor!, organizationId, selectedProposalKey, "start review", idempotencyKey("proposal-review")),
                  "Review started.",
                )
              }
            >
              Start review
            </button>
            <button
              type="button"
              disabled={!canReview || busy || !canApproveSelected}
              onClick={() =>
                void run(
                  () =>
                    approveProposal(
                      actor!,
                      organizationId,
                      selectedProposalKey,
                      "approve",
                      [],
                      idempotencyKey("proposal-approve"),
                    ),
                  "Proposal approved.",
                )
              }
            >
              Approve
            </button>
            <button
              type="button"
              disabled={!canReview || busy || variantKey(selectedProposal?.status ?? { Draft: null }) === "Implemented" || variantKey(selectedProposal?.status ?? { Draft: null }) === "Draft"}
              onClick={() => void run(() => rejectProposal(actor!, organizationId, selectedProposalKey, "reject", idempotencyKey("proposal-reject")), "Proposal rejected.")}
            >
              Reject
            </button>
          </div>

          {/* Implementation evidence */}
          <h4>Implementation evidence</h4>
          <form
            onSubmit={(event) => {
              event.preventDefault();
              if (!actor || !canReview) return;
              void run(
                () =>
                  implementProposal(
                    actor,
                    organizationId,
                    selectedProposalKey,
                    implementationSummary,
                    implementationReference,
                    "implement",
                    idempotencyKey("proposal-implement"),
                  ),
                "Proposal implemented.",
              );
            }}
            aria-label="Implement proposal"
          >
            <label className="field"><span>Implementation summary</span><input value={implementationSummary} onChange={(e) => setImplementationSummary(e.target.value)} required /></label>
            <label className="field"><span>Implementation reference</span><input value={implementationReference} onChange={(e) => setImplementationReference(e.target.value)} required /></label>
            <button type="submit" disabled={!canReview || busy || variantKey(selectedProposal?.status ?? { Draft: null }) !== "Approved"}>Implement</button>
          </form>

          {/* Append-only decision history */}
          <h4>Decision history (append-only)</h4>
          {decisions.length === 0 ? <p>No decisions recorded.</p> : (
            <ol>
              {decisions.map((decision) => (
                <li key={decision.decision_key}>
                  <strong>{decisionTypeLabel(decision)}</strong> · {shortPrincipal(decision.actor)} · {timestamp(decision.occurred_at_ns)}
                  {decision.reason !== "" ? ` · ${decision.reason}` : ""}
                  {decision.evidence.length > 0 ? ` · evidence ${decision.evidence.join(", ")}` : ""}
                </li>
              ))}
            </ol>
          )}
        </article>
      )}
    </section>
  );
}

function fromOpt<T>(value: [] | [T]): T | null {
  return value.length === 0 ? null : value[0];
}

function openBlockingObjectionLabel(openBlockingObjections: boolean): string {
  return openBlockingObjections ? "Open material objection" : "No open material objection";
}
