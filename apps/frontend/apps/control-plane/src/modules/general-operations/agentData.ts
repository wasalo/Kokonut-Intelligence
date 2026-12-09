import type { Principal } from "@icp-sdk/core/principal";

import type {
  AgentAction,
  AgentActionPage,
  AgentCapability,
  AgentDelegation,
  AgentDelegationPage,
  AgentManifest,
  AgentRegistration,
  AgentRegistrationPage,
  AgentTask,
  AgentTaskPage,
  KokonutCoreActor,
  SchemaRef,
} from "@kokonut/icp-client";

import { fromCandidOpt, toCandidOpt, unwrap } from "./locationSetupData";
export { newIdempotencyKey } from "./locationSetupData";

export type { AgentAction, AgentCapability, AgentDelegation, AgentManifest, AgentRegistration, AgentTask };

export const AGENT_CAPABILITIES: AgentCapability[] = [
  { GovernanceSnapshotRead: null },
  { GovernanceDraft: null },
  { GovernanceDraftSubmit: null },
];

export function agentCapabilityKey(capability: AgentCapability): string {
  return Object.keys(capability)[0] ?? "Unknown";
}

export function agentCapabilityLabel(capability: AgentCapability): string {
  switch (agentCapabilityKey(capability)) {
    case "GovernanceSnapshotRead": return "Governance snapshot read";
    case "GovernanceDraft": return "Governance draft";
    case "GovernanceDraftSubmit": return "Draft submit";
    default: return agentCapabilityKey(capability);
  }
}

export function statusLabel(value: unknown): string {
  if (value === null || typeof value !== "object") return String(value);
  return Object.keys(value as Record<string, unknown>)[0] ?? String(value);
}

export function registrationIsActive(registration: AgentRegistration | null): boolean {
  return registration !== null && statusLabel(registration.status) === "Active";
}

export function delegationIsActive(delegation: AgentDelegation, nowNs: bigint = BigInt(Date.now()) * 1_000_000n): boolean {
  return (
    statusLabel(delegation.status) === "Active" &&
    fromCandidOpt(delegation.revoked_at_ns) === null &&
    delegation.expires_at_ns > nowNs
  );
}

export function delegationGrants(delegation: AgentDelegation, capability: AgentCapability): boolean {
  const wanted = agentCapabilityKey(capability);
  return delegation.capabilities.some((granted) => agentCapabilityKey(granted) === wanted);
}

export function delegationExpired(delegation: AgentDelegation, nowNs: bigint = BigInt(Date.now()) * 1_000_000n): boolean {
  return delegation.expires_at_ns <= nowNs;
}

export function delegationRevoked(delegation: AgentDelegation): boolean {
  return statusLabel(delegation.status) === "Revoked" || fromCandidOpt(delegation.revoked_at_ns) !== null;
}

export function findActiveDelegation(
  delegations: AgentDelegation[],
  organizationId: string,
  agentPrincipalText: string,
  capability: AgentCapability,
  nowNs: bigint = BigInt(Date.now()) * 1_000_000n,
): AgentDelegation | null {
  return (
    delegations.find(
      (delegation) =>
        delegation.organization_id === organizationId &&
        delegation.agent_principal.toText() === agentPrincipalText &&
        delegationIsActive(delegation, nowNs) &&
        delegationGrants(delegation, capability),
    ) ?? null
  );
}

export function taskCanSubmit(task: AgentTask, callerText: string): boolean {
  return task.agent_identity.toText() === callerText && statusLabel(task.status) === "Draft";
}

export function taskCanReview(task: AgentTask, callerText: string, canReview: boolean): boolean {
  return canReview && task.agent_identity.toText() !== callerText && statusLabel(task.status) === "Submitted";
}

export function taskReviewState(task: AgentTask): string {
  const humanReview = fromCandidOpt(task.human_review);
  if (humanReview === null) return "awaiting human review";
  return humanReview.accepted ? "human accepted" : "human rejected";
}

export function explicitGovernanceGates(): string[] {
  return [
    "Human ReviewGovernance required; human cannot be the agent.",
    "Draft/submitted outputs only; no direct governance mutation.",
    "Cannot verify, publish, attest, approve governance outcomes or spend.",
    "Cannot elevate permissions, widen/renew/revoke own capability, or self-approve.",
    "Delegation scoped to organization + agent + capability + bounded expiry; revocation + expiry rechecked.",
    "Required objections + harm/minority reviews still block proposal approval; agent output is not human approval.",
    "No external model/provider calls; no arbitrary URLs, tools, code, credentials; no live external effects.",
    "Decision history + proposal objections/reviews remain separate append-only governance records.",
  ];
}

export async function listRegisteredAgents(actor: KokonutCoreActor): Promise<AgentRegistration[]> {
  const out: AgentRegistration[] = [];
  let cursor: string | null = null;
  for (;;) {
    const page: AgentRegistrationPage = unwrap(await actor.list_agents(toCandidOpt(cursor), toCandidOpt(50)));
    out.push(...page.entries);
    const next: string | null = fromCandidOpt(page.next_after_agent_principal);
    if (next === null) return out;
    cursor = next;
  }
}

export async function getAgent(actor: KokonutCoreActor, agentPrincipal: Principal): Promise<AgentRegistration> {
  return unwrap(await actor.get_agent(agentPrincipal));
}

function schemaRef(name: string, version: number, digest: string): SchemaRef {
  return { name, version, digest };
}

export async function registerAgent(
  actor: KokonutCoreActor,
  agentPrincipal: Principal,
  capabilities: AgentCapability[] = AGENT_CAPABILITIES,
  idempotencyKey: string,
): Promise<AgentRegistration> {
  const manifest: AgentManifest = {
    version: 1,
    capabilities,
    input_schema: schemaRef("governance_snapshot", 1, "in-digest"),
    output_schema: schemaRef("governance_draft", 1, "out-digest"),
    max_resource_limits: {
      max_instructions: 1_000_000n,
      max_cycles: 1_000_000n,
      max_output_bytes: 65_536,
      max_tool_calls: 0,
    },
  };
  return unwrap(await actor.register_agent(agentPrincipal, manifest, idempotencyKey));
}

export async function revokeAgentRegistration(
  actor: KokonutCoreActor,
  agentPrincipal: Principal,
  idempotencyKey: string,
): Promise<AgentRegistration> {
  return unwrap(await actor.revoke_agent_registration(agentPrincipal, idempotencyKey));
}

export async function listAgentDelegations(actor: KokonutCoreActor, organizationId: string): Promise<AgentDelegation[]> {
  const out: AgentDelegation[] = [];
  let cursor: string | null = null;
  for (;;) {
    const page: AgentDelegationPage = unwrap(await actor.list_agent_delegations(organizationId, toCandidOpt(cursor), toCandidOpt(50)));
    out.push(...page.entries);
    const next: string | null = fromCandidOpt(page.next_after_delegation_key);
    if (next === null) return out;
    cursor = next;
  }
}

export async function grantAgentCapabilities(
  actor: KokonutCoreActor,
  organizationId: string,
  delegationKey: string,
  agentPrincipal: Principal,
  capabilities: AgentCapability[],
  expiresAtNs: bigint,
  idempotencyKey: string,
): Promise<AgentDelegation> {
  return unwrap(
    await actor.delegate_agent_capabilities(
      organizationId,
      delegationKey,
      agentPrincipal,
      capabilities,
      expiresAtNs,
      idempotencyKey,
    ),
  );
}

export async function revokeAgentDelegation(
  actor: KokonutCoreActor,
  organizationId: string,
  delegationKey: string,
  idempotencyKey: string,
): Promise<AgentDelegation> {
  return unwrap(await actor.revoke_agent_delegation(organizationId, delegationKey, idempotencyKey));
}

export async function listAgentTasks(actor: KokonutCoreActor, organizationId: string): Promise<AgentTask[]> {
  const out: AgentTask[] = [];
  let cursor: string | null = null;
  for (;;) {
    const page: AgentTaskPage = unwrap(await actor.list_agent_tasks(organizationId, toCandidOpt(cursor), toCandidOpt(50)));
    out.push(...page.entries);
    const next: string | null = fromCandidOpt(page.next_after_task_id);
    if (next === null) return out;
    cursor = next;
  }
}

export async function getAgentTask(actor: KokonutCoreActor, organizationId: string, taskId: string): Promise<AgentTask> {
  return unwrap(await actor.get_agent_task(organizationId, taskId));
}

export async function listAgentActions(actor: KokonutCoreActor, organizationId: string, taskId: string): Promise<AgentAction[]> {
  const out: AgentAction[] = [];
  let cursor: string | null = null;
  for (;;) {
    const page: AgentActionPage = unwrap(await actor.list_agent_actions(organizationId, taskId, toCandidOpt(cursor), toCandidOpt(50)));
    out.push(...page.entries);
    const next: string | null = fromCandidOpt(page.next_after_action_key);
    if (next === null) return out;
    cursor = next;
  }
}

export async function acceptAgentTask(
  actor: KokonutCoreActor,
  organizationId: string,
  taskId: string,
  reason: string,
  idempotencyKey: string,
): Promise<AgentTask> {
  return unwrap(await actor.accept_agent_task(organizationId, taskId, reason, idempotencyKey));
}

export async function rejectAgentTask(
  actor: KokonutCoreActor,
  organizationId: string,
  taskId: string,
  reason: string,
  idempotencyKey: string,
): Promise<AgentTask> {
  return unwrap(await actor.reject_agent_task(organizationId, taskId, reason, idempotencyKey));
}
