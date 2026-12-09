import { useEffect, useState, type FormEvent } from "react";

import { Principal } from "@icp-sdk/core/principal";
import type { Membership, Organization } from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { CoreErrorFailure } from "./locationSetupData";
import { listOrganizations } from "./locationSetupData";
import { getMyMembership, isOwner } from "./organizationAdminData";
import {
  AGENT_CAPABILITIES,
  acceptAgentTask,
  agentCapabilityKey,
  agentCapabilityLabel,
  delegationExpired,
  delegationIsActive,
  delegationRevoked,
  explicitGovernanceGates,
  grantAgentCapabilities,
  listAgentActions,
  listAgentDelegations,
  listAgentTasks,
  listRegisteredAgents,
  newIdempotencyKey,
  registrationIsActive,
  registerAgent,
  rejectAgentTask,
  revokeAgentDelegation,
  revokeAgentRegistration,
  statusLabel,
  taskCanReview,
  taskReviewState,
  type AgentAction,
  type AgentCapability,
  type AgentDelegation,
  type AgentRegistration,
  type AgentTask,
} from "./agentData";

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

export function AgentScreen() {
  const { state: sessionState, actor, restoring, configured } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const callerText = sessionState.status === "signed-in" ? sessionState.principal : "";

  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [membership, setMembership] = useState<Membership | null>(null);
  const [registrations, setRegistrations] = useState<AgentRegistration[]>([]);
  const [delegations, setDelegations] = useState<AgentDelegation[]>([]);
  const [tasks, setTasks] = useState<AgentTask[]>([]);
  const [actions, setActions] = useState<AgentAction[]>([]);
  const [selectedTaskId, setSelectedTaskId] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [busy, setBusy] = useState(false);

  const selectedOrganization = organizations.find((organization) => organization.id === organizationId) ?? null;
  const callerIsOwner =
    selectedOrganization !== null &&
    (selectedOrganization.owner.toText() === callerText || (membership !== null && isOwner(membership.role)));
  const canRead = signedIn && organizationId !== "" && actor !== null;
  const canManage = canRead && callerIsOwner;
  const canReview = canRead && (callerIsOwner || membership !== null);
  const canManageRegistration = signedIn && actor !== null;

  const [agentPrincipalInput, setAgentPrincipalInput] = useState("");
  const [delegationKey, setDelegationKey] = useState("");
  const [delegationAgent, setDelegationAgent] = useState("");
  const [expiresAtIso, setExpiresAtIso] = useState("");
  const [selectedCapabilities, setSelectedCapabilities] = useState<AgentCapability[]>([]);
  const [reviewReason, setReviewReason] = useState("");

  const selectedTask = tasks.find((task) => task.task_id === selectedTaskId) ?? null;
  const agentReviewEnabled = selectedTask !== null && taskCanReview(selectedTask, callerText, canReview);
  const callerIsAgent = selectedTask !== null && selectedTask.agent_identity.toText() === callerText;

  // Load organizations.
  useEffect(() => {
    if (!actor || !signedIn) { setOrganizations([]); setOrganizationId(""); return; }
    let active = true;
    void listOrganizations(actor)
      .then((loaded) => { if (active) { setOrganizations(loaded); setOrganizationId((s) => s || loaded[0]?.id || ""); } })
      .catch((caught: unknown) => { if (active) setError(errorMessage(caught)); });
    return () => { active = false; };
  }, [actor, signedIn]);

  async function reload() {
    if (!actor || organizationId === "") return;
    try {
      const [loadedRegistrations, loadedDelegations, loadedTasks] = await Promise.all([
        listRegisteredAgents(actor).catch(() => [] as AgentRegistration[]),
        listAgentDelegations(actor, organizationId).catch(() => [] as AgentDelegation[]),
        listAgentTasks(actor, organizationId).catch(() => [] as AgentTask[]),
      ]);
      setRegistrations(loadedRegistrations);
      setDelegations(loadedDelegations);
      setTasks(loadedTasks);
      const firstTaskId = loadedTasks[0]?.task_id ?? "";
      if (selectedTaskId === "" || !loadedTasks.some((task) => task.task_id === selectedTaskId)) setSelectedTaskId(firstTaskId);
    } catch (caught: unknown) { setError(errorMessage(caught)); }
  }

  useEffect(() => {
    if (!actor || !signedIn || organizationId === "") { setDelegations([]); setTasks([]); return; }
    let active = true;
    void (async () => {
      const loadedMembership = await getMyMembership(actor, organizationId).catch(() => null);
      if (!active) return;
      setMembership(loadedMembership);
      await reload();
    })().catch((caught: unknown) => { if (active) setError(errorMessage(caught)); });
    return () => { active = false; };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [actor, signedIn, organizationId]);

  // Load append-only action history for selected task.
  useEffect(() => {
    if (!actor || !signedIn || organizationId === "" || selectedTaskId === "") { setActions([]); return; }
    let active = true;
    void listAgentActions(actor, organizationId, selectedTaskId)
      .then((loaded) => { if (active) setActions(loaded); })
      .catch(() => { if (active) setActions([]); });
    return () => { active = false; };
  }, [actor, signedIn, organizationId, selectedTaskId]);

  async function run(action: () => Promise<unknown>, success: string): Promise<boolean> {
    setBusy(true); setError(""); setNotice("");
    try { await action(); setNotice(success); await reload(); 
      if (actor && organizationId !== "" && selectedTaskId !== "") setActions(await listAgentActions(actor, organizationId, selectedTaskId));
      return true; 
    } catch (caught: unknown) { setError(errorMessage(caught)); return false; } 
    finally { setBusy(false); }
  }

  async function onRegisterAgent(event: FormEvent) {
    event.preventDefault();
    if (!actor || !canManageRegistration || agentPrincipalInput.trim() === "") return;
    let principal: Principal;
    try { principal = Principal.fromText(agentPrincipalInput.trim()); } catch { setError("Enter a valid agent principal."); return; }
    const ok = await run(
      () => registerAgent(actor, principal, AGENT_CAPABILITIES, newIdempotencyKey()),
      "Agent registered.",
    );
    if (ok) setAgentPrincipalInput("");
  }

  async function onGrantDelegation(event: FormEvent) {
    event.preventDefault();
    if (!actor || !canManage) return;
    let principal: Principal;
    try { principal = Principal.fromText(delegationAgent.trim()); } catch { setError("Enter a valid agent principal."); return; }
    const expiresAtNs = expiresAtIso.trim() === "" ? BigInt(Date.now() + 86_400_000) * 1_000_000n : BigInt(Date.parse(expiresAtIso)) * 1_000_000n;
    if (!Number.isFinite(Date.parse(expiresAtIso)) && expiresAtIso.trim() !== "") { setError("Enter a valid expiry."); return; }
    const capabilities = selectedCapabilities.length === 0 ? AGENT_CAPABILITIES : selectedCapabilities;
    const key = delegationKey.trim() === "" ? `delegation-${Date.now()}` : delegationKey.trim();
    const ok = await run(
      () => grantAgentCapabilities(actor, organizationId, key, principal, capabilities, expiresAtNs, newIdempotencyKey()),
      "Delegation granted.",
    );
    if (ok) { setDelegationKey(""); setDelegationAgent(""); setSelectedCapabilities([]); }
  }

  return (
    <section aria-labelledby="agents-heading" className="agents-screen">
      <p className="eyebrow">Supervised agents</p>
      <h2 id="agents-heading">Agents</h2>
      <p className="lead">
        Registry, scoped revocable delegation, deterministic draft tasks, action history + human gates.
        <strong> Records grant no external effects.</strong>
      </p>

      {restoring ? <p role="status">Restoring session…</p> : null}
      {!configured ? <p role="note">ICP is not configured; connect a signed-in session with agent registry access.</p> : null}
      {!signedIn ? <p role="note">Sign in to read or operate agents.</p> : null}
      {error ? <p className="location-setup__alert" role="alert">{error}</p> : null}
      {notice ? <p className="migration-note" role="status">{notice}</p> : null}

      <label className="field"><span>Organization</span>
        <select value={organizationId} onChange={(e) => setOrganizationId(e.target.value)} disabled={!signedIn || organizations.length === 0}>
          {organizations.length === 0 ? <option value="">No organizations</option> : null}
          {organizations.map((organization) => <option key={organization.id} value={organization.id}>{organization.name}</option>)}
        </select>
      </label>

      <p data-testid="role-summary">Access: {canRead ? "read" : "none"} · {canManage ? "organization owner" : "not owner"} · {canReview ? "human review" : "no review"} · {callerIsAgent ? "agent" : "not selected agent"}</p>

      {/* Explicit gate display */}
      <article className="workflow-card" aria-labelledby="gates-heading">
        <h3 id="gates-heading">Explicit gates</h3>
        <ul>
          {explicitGovernanceGates().map((gate) => <li key={gate}>{gate}</li>)}
        </ul>
        <p>Capability vocabulary only: {AGENT_CAPABILITIES.map(agentCapabilityLabel).join(", ")}.</p>
        <p><strong>Forbidden:</strong> verify, publish, attest, approve, spend, external action, elevate, widen, renew, self-grant, agent-as-approver.</p>
        <p><strong>Human accept/reject</strong> only after `Submitted`; agent itself cannot approve; `ReviewGovernance`; separate append-only decision history.</p>
      </article>

      {/* Registry */}
      <article className="workflow-card" aria-labelledby="registry-heading">
        <h3 id="registry-heading">Registry</h3>
        {registrations.length === 0 ? <p>No registered agents visible.</p> : (
          <ul>
            {registrations.map((registration) => (
              <li key={registration.agent_principal.toText()}>
                <code>{shortPrincipal(registration.agent_principal)}</code> · controller {shortPrincipal(registration.controller)} ·{" "}
                {registrationIsActive(registration) ? "active" : statusLabel(registration.status)} · manifest v{registration.manifest_version} ·{" "}
                <code>{registration.manifest_hash}</code> · created {timestamp(registration.created_at_ns)}
                <div>
                  <button type="button" disabled={!canManageRegistration || busy || registration.controller.toText() !== callerText} onClick={() => void run(() => revokeAgentRegistration(actor!, registration.agent_principal, newIdempotencyKey()), "Agent revoked.")}>
                    Revoke registration
                  </button>
                </div>
              </li>
            ))}
          </ul>
        )}
        <form onSubmit={(event) => void onRegisterAgent(event)} aria-label="Register agent">
          <label className="field"><span>Agent principal</span><input value={agentPrincipalInput} onChange={(e) => setAgentPrincipalInput(e.target.value)} required /></label>
          <button type="submit" disabled={!canManageRegistration || busy}>Register agent</button>
        </form>
      </article>

      {/* Delegation */}
      <article className="workflow-card" aria-labelledby="delegation-heading">
        <h3 id="delegation-heading">Delegation</h3>
        {delegations.length === 0 ? <p>No delegations recorded.</p> : (
          <ul>
            {delegations.map((delegation) => (
              <li key={delegation.delegation_key}>
                <code>{delegation.delegation_key}</code> · agent {shortPrincipal(delegation.agent_principal)} · granted by {shortPrincipal(delegation.granted_by)} ·{" "}
                {delegationIsActive(delegation) ? "active" : "inactive"}
                {delegationExpired(delegation) ? " · expired" : ""}{delegationRevoked(delegation) ? " · revoked" : ""} · expires {timestamp(delegation.expires_at_ns)}
                <div>Capabilities: {delegation.capabilities.map(agentCapabilityLabel).join(", ") || "none"}</div>
                <button type="button" disabled={!canManage || busy} onClick={() => void run(() => revokeAgentDelegation(actor!, organizationId, delegation.delegation_key, newIdempotencyKey()), "Delegation revoked.")}>
                  Revoke
                </button>
              </li>
            ))}
          </ul>
        )}
        <form onSubmit={(event) => void onGrantDelegation(event)} aria-label="Grant agent delegation">
          <label className="field"><span>Delegation key</span><input value={delegationKey} onChange={(e) => setDelegationKey(e.target.value)} /></label>
          <label className="field"><span>Agent principal</span><input value={delegationAgent} onChange={(e) => setDelegationAgent(e.target.value)} required /></label>
          <label className="field"><span>Expiry (ISO)</span><input value={expiresAtIso} onChange={(e) => setExpiresAtIso(e.target.value)} /></label>
          <fieldset>
            <legend>Capabilities (subset of agent manifest)</legend>
            {AGENT_CAPABILITIES.map((capability) => (
              <label key={agentCapabilityKey(capability)}>
                <input
                  type="checkbox"
                  checked={selectedCapabilities.some((selected) => agentCapabilityKey(selected) === agentCapabilityKey(capability))}
                  onChange={(e) => {
                    const key = agentCapabilityKey(capability);
                    setSelectedCapabilities((current) =>
                      e.target.checked
                        ? [...current, capability]
                        : current.filter((selected) => agentCapabilityKey(selected) !== key),
                    );
                  }}
                />{" "}
                {agentCapabilityLabel(capability)}
              </label>
            ))}
          </fieldset>
          <button type="submit" disabled={!canManage || busy}>Grant scoped capability</button>
        </form>
      </article>

      {/* Tasks + actions + human gates */}
      <article className="workflow-card" aria-labelledby="tasks-heading">
        <h3 id="tasks-heading">Tasks</h3>
        {tasks.length === 0 ? <p>No agent tasks.</p> : (
          <ul>
            {tasks.map((task) => (
              <li key={task.task_id}>
                <button type="button" className="secondary-action" onClick={() => setSelectedTaskId(task.task_id)}>{task.output.title}</button>{" "}
                <code>{task.task_id}</code> · {statusLabel(task.status)} · agent {shortPrincipal(task.agent_identity)} · {taskReviewState(task)}
                <div>{task.task_definition}</div>
              </li>
            ))}
          </ul>
        )}
      </article>

      {selectedTask === null ? <p>Select a task to view output, provenance, action history + human gates.</p> : (
        <article className="workflow-card" aria-labelledby="task-detail-heading">
          <h3 id="task-detail-heading">Task review + append-only action history</h3>
          <p><strong>{selectedTask.output.title}</strong> · {statusLabel(selectedTask.status)} · {taskReviewState(selectedTask)}</p>
          <h4>Output</h4>
          <pre className="agent-output">{selectedTask.output.body}</pre>
          <h4>Provenance + digests</h4>
          <ul>
            <li>task_id: <code>{selectedTask.task_id}</code></li>
            <li>agent_identity: <code>{selectedTask.agent_identity.toText()}</code></li>
            <li>originating_workflow: <code>{selectedTask.originating_workflow}</code></li>
            <li>input_digest: <code>{selectedTask.input_digest}</code></li>
            <li>output_digest: <code>{selectedTask.output_digest}</code></li>
            <li>snapshot_digest: <code>{selectedTask.provenance.snapshot_digest}</code></li>
            <li>source_records: {selectedTask.provenance.source_records.length}</li>
            <li>source_version: {selectedTask.provenance.source_version}</li>
            <li>created_at: {timestamp(selectedTask.created_at_ns)}</li>
          </ul>
          <h4>Human gates</h4>
          <ul>
            <li>Capabilities checked: {[AGENT_CAPABILITIES[0]].map(agentCapabilityLabel).join(", ")} + GovernanceDraft + GovernanceDraftSubmit for agent; `ReviewGovernance` for human.</li>
            <li>Agent cannot accept/reject; human cannot be agent; `Submitted` required.</li>
            <li>Accepted/rejected outcome does not verify, publish, attest, approve a governance outcome, or spend.</li>
            <li>Cannot verify, publish, attest, approve a governance outcome, or spend.</li>
            <li>Revocation + expiry rechecked; no external effects.</li>
          </ul>

          {fromHumanReview(selectedTask)}

          {/* Review form */}
          <form
            onSubmit={(event) => {
              event.preventDefault();
              if (!actor || !agentReviewEnabled || reviewReason.trim() === "") return;
              void run(() => acceptAgentTask(actor, organizationId, selectedTask.task_id, reviewReason, newIdempotencyKey()), "Agent output accepted (no external effect).").then((ok) => { if (ok) setReviewReason(""); });
            }}
            aria-label="Accept agent task"
          >
            <label className="field"><span>Accept reason</span><input value={reviewReason} onChange={(e) => setReviewReason(e.target.value)} /></label>
            <button type="submit" disabled={!agentReviewEnabled || busy || reviewReason.trim() === ""}>Accept</button>{" "}
            <button
              type="button"
              disabled={!agentReviewEnabled || busy || reviewReason.trim() === ""}
              onClick={() => { if (!actor) return; void run(() => rejectAgentTask(actor, organizationId, selectedTask.task_id, reviewReason || "rejected", newIdempotencyKey()), "Agent output rejected.").then((ok) => { if (ok) setReviewReason(""); }); }}
            >
              Reject
            </button>
          </form>

          <h4>Action history (append-only)</h4>
          {actions.length === 0 ? <p>No actions.</p> : (
            <ol>
              {actions.map((action) => (
                <li key={action.action_key}>
                  <strong>{statusLabel(action.kind)}</strong> · {shortPrincipal(action.actor)} · {timestamp(action.occurred_at_ns)}
                  {action.reason ? ` · ${action.reason}` : ""}
                  {action.input_digest ? ` · in ${action.input_digest}` : ""}{action.output_digest ? ` · out ${action.output_digest}` : ""}
                </li>
              ))}
            </ol>
          )}
        </article>
      )}
    </section>
  );
}

function fromHumanReview(task: AgentTask) {
  const review = task.human_review[0];
  if (review === undefined) return null;
  return (
    <p>
      Human review: <strong>{review.accepted ? "accepted" : "rejected"}</strong> · {shortPrincipal(review.actor)} · {review.reason} · {timestamp(review.timestamp_ns)}
    </p>
  );
}
