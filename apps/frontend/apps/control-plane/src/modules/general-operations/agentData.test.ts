import { readFileSync } from "node:fs";
import { join } from "node:path";

import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type {
  AgentAction,
  AgentDelegation,
  AgentManifest,
  AgentRegistration,
  AgentTask,
  KokonutCoreActor,
} from "@kokonut/icp-client";

import {
  AGENT_CAPABILITIES,
  acceptAgentTask,
  agentCapabilityKey,
  delegationExpired,
  delegationGrants,
  delegationIsActive,
  delegationRevoked,
  explicitGovernanceGates,
  findActiveDelegation,
  grantAgentCapabilities,
  listAgentActions,
  listAgentDelegations,
  listAgentTasks,
  listRegisteredAgents,
  registerAgent,
  rejectAgentTask,
  registrationIsActive,
  revokeAgentDelegation,
  revokeAgentRegistration,
  statusLabel,
  taskCanReview,
  taskCanSubmit,
  taskReviewState,
} from "./agentData";

const agent = Principal.fromUint8Array(new Uint8Array([2, 3, 4, 5]));
const controller = Principal.fromUint8Array(new Uint8Array([1, 3, 4, 5]));
const human = Principal.fromUint8Array(new Uint8Array([9, 3, 4, 5]));

function ok<T>(value: T): { Ok: T } { return { Ok: value }; }

const manifest: AgentManifest = {
  version: 1,
  capabilities: AGENT_CAPABILITIES,
  input_schema: { name: "governance_snapshot", version: 1, digest: "in" },
  output_schema: { name: "governance_draft", version: 1, digest: "out" },
  max_resource_limits: { max_instructions: 1n, max_cycles: 1n, max_output_bytes: 1, max_tool_calls: 0 },
};

const registration: AgentRegistration = {
  agent_principal: agent,
  controller,
  manifest_version: 1,
  manifest_hash: "hash",
  manifest,
  status: { Active: null },
  created_at_ns: 1n,
};

const delegation: AgentDelegation = {
  delegation_key: "d1",
  organization_id: "org-1",
  agent_principal: agent,
  granted_by: controller,
  capabilities: [{ GovernanceDraft: null }],
  created_at_ns: 1n,
  expires_at_ns: 10_000_000_000n,
  revoked_at_ns: [],
  status: { Active: null },
};

const task: AgentTask = {
  task_id: "task-1",
  organization_id: "org-1",
  agent_identity: agent,
  task_definition: "Draft.",
  originating_workflow: "wf",
  status: { Submitted: null },
  input_digest: "in",
  output_digest: "out",
  output: { title: "Draft for task-1", body: "Deterministic local draft" },
  provenance: {
    task_id: "task-1",
    agent_identity: agent,
    originating_workflow: "wf",
    source_records: ["circle"],
    source_version: 1,
    snapshot_digest: "snap",
    created_at_ns: 1n,
  },
  created_at_ns: 1n,
  updated_at_ns: 1n,
  human_review: [],
};

describe("agentData typed client", () => {
  it("lists registry + delegation + tasks + actions with paging + bounded limits", async () => {
    const calls: string[] = [];
    const actor = {
      list_agents: (cursor: [] | [string], _limit: [] | [number]) => { calls.push(`agents:${cursor.length}`); return Promise.resolve(ok({ entries: [registration], next_after_agent_principal: [], scanned: 1 })); },
      list_agent_delegations: () => Promise.resolve(ok({ entries: [delegation], next_after_delegation_key: [], scanned: 1 })),
      list_agent_tasks: () => Promise.resolve(ok({ entries: [task], next_after_task_id: [], scanned: 1 })),
      list_agent_actions: () => Promise.resolve(ok({ entries: [] as AgentAction[], next_after_action_key: [], scanned: 0 })),
    } as unknown as KokonutCoreActor;
    expect(await listRegisteredAgents(actor)).toHaveLength(1);
    expect(await listAgentDelegations(actor, "org-1")).toHaveLength(1);
    expect(await listAgentTasks(actor, "org-1")).toHaveLength(1);
    expect(await listAgentActions(actor, "org-1", "task-1")).toEqual([]);
  });

  it("registers agent + grants scoped expiring revocable delegation + revokes + reviews", async () => {
    const calls: Array<{ method: string; args: unknown[] }> = [];
    const recorder = (method: string, result: unknown) => (...args: unknown[]) => { calls.push({ method, args }); return Promise.resolve(ok(result)); };
    const actor = {
      register_agent: recorder("register_agent", registration),
      revoke_agent_registration: recorder("revoke_agent_registration", registration),
      delegate_agent_capabilities: recorder("delegate_agent_capabilities", delegation),
      revoke_agent_delegation: recorder("revoke_agent_delegation", delegation),
      accept_agent_task: recorder("accept_agent_task", task),
      reject_agent_task: recorder("reject_agent_task", task),
    } as unknown as KokonutCoreActor;

    await registerAgent(actor, agent, [{ GovernanceDraft: null }], "key-00000001");
    expect(calls[0]?.method).toBe("register_agent");
    expect(calls[0]?.args[0]).toEqual(agent);
    expect(calls[0]?.args[1]).toMatchObject({ version: 1, capabilities: [{ GovernanceDraft: null }] });
    // No arbitrary URLs/tools/code/credentials in manifest.
    expect(JSON.stringify(calls[0]?.args[1], (_k, v: unknown) => typeof v === "bigint" ? v.toString() : v)).not.toContain("http");
    expect(JSON.stringify(calls[0]?.args[1], (_k, v: unknown) => typeof v === "bigint" ? v.toString() : v)).not.toContain("credential");

    await revokeAgentRegistration(actor, agent, "key-00000002");
    await grantAgentCapabilities(actor, "org-1", "d1", agent, [{ GovernanceDraft: null }], 1_000n, "key-00000003");
    expect(calls.at(-1)?.args.slice(0, 5)).toEqual(["org-1", "d1", agent, [{ GovernanceDraft: null }], 1_000n]);
    await revokeAgentDelegation(actor, "org-1", "d1", "key-00000004");
    await acceptAgentTask(actor, "org-1", "task-1", "accurate", "key-00000005");
    await rejectAgentTask(actor, "org-1", "task-1", "no", "key-00000006");
  });
});

describe("role-aware + explicit governance gates", () => {
  it("registrationIsActive", () => { expect(registrationIsActive(registration)).toBe(true); expect(registrationIsActive(null)).toBe(false); });
  it("statusLabel reads raw Candid variant", () => { expect(statusLabel({ Draft: null })).toBe("Draft"); });
  it("delegation active + expired + revoked + grants + find", () => {
    const now = 1n;
    expect(delegationIsActive(delegation, now)).toBe(true);
    expect(delegationGrants(delegation, { GovernanceDraft: null })).toBe(true);
    expect(delegationGrants(delegation, { GovernanceDraftSubmit: null })).toBe(false);
    expect(findActiveDelegation([delegation], "org-1", agent.toText(), { GovernanceDraft: null }, now)).toEqual(delegation);
    expect(findActiveDelegation([delegation], "org-1", agent.toText(), { GovernanceDraftSubmit: null }, now)).toBeNull();

    const expired = { ...delegation, expires_at_ns: 0n };
    expect(delegationExpired(expired, now)).toBe(true);
    expect(delegationIsActive(expired, now)).toBe(false);
    const revoked = { ...delegation, status: { Revoked: null } as AgentDelegation["status"], revoked_at_ns: [1n] as [] | [bigint] };
    expect(delegationRevoked(revoked)).toBe(true);
    expect(delegationIsActive(revoked, now)).toBe(false);
  });
  it("task submit + review + review state", () => {
    expect(taskCanSubmit({ ...task, status: { Draft: null } }, agent.toText())).toBe(true);
    expect(taskCanSubmit({ ...task, status: { Draft: null } }, human.toText())).toBe(false);
    expect(taskCanReview(task, human.toText(), true)).toBe(true);
    expect(taskCanReview(task, agent.toText(), true)).toBe(false);
    expect(taskCanReview(task, human.toText(), false)).toBe(false);
    expect(taskReviewState(task)).toBe("awaiting human review");
    expect(taskReviewState({ ...task, status: { Accepted: null }, human_review: [{ accepted: true, actor: human, reason: "ok", timestamp_ns: 1n }] })).toBe("human accepted");
  });
  it("capability keys + explicit `Cannot verify/publish/attest/approve/spend` + no external effects", () => {
    expect(AGENT_CAPABILITIES.map(agentCapabilityKey)).toEqual(["GovernanceSnapshotRead", "GovernanceDraft", "GovernanceDraftSubmit"]);
    const gates = explicitGovernanceGates().join("\n");
    expect(gates).toContain("Cannot verify, publish, attest, approve governance outcomes or spend.");
    expect(gates).toContain("Cannot elevate permissions");
    expect(gates).toContain("No external model/provider calls");
    expect(gates).toContain("Delegation scoped");
    expect(gates).toContain("Required objections + harm/minority reviews");
    expect(gates).toContain("Decision history");
    expect(gates).toContain("Human ReviewGovernance required");
  });
});

describe("agent screen wiring", () => {
  const root = join(process.cwd(), "apps/control-plane/src/modules/general-operations");
  const screenSource = readFileSync(join(root, "AgentScreen.tsx"), "utf8");
  const moduleSource = readFileSync(join(root, "GeneralOperationsModule.tsx"), "utf8");

  it("registers `/ops/agents` in the General Operations shell", () => {
    expect(moduleSource).toContain('to: "/ops/agents"');
    expect(moduleSource).toContain('path="agents"');
    expect(moduleSource).toContain("<AgentScreen />");
  });
  it("renders registry + delegation + tasks + actions + explicit gates", () => {
    expect(screenSource).toContain("Registry");
    expect(screenSource).toContain("Delegation");
    expect(screenSource).toContain("Tasks");
    expect(screenSource).toContain("Task review + append-only action history");
    expect(screenSource).toContain("Action history (append-only)");
    expect(screenSource).toContain("Explicit gates");
    expect(screenSource).toContain("canManage");
    expect(screenSource).toContain("canReview");
    expect(screenSource).toContain("agentReviewEnabled");
    expect(screenSource).toContain("disabled={!agentReviewEnabled");
    expect(screenSource).toContain("provenance");
    expect(screenSource).toContain("input_digest");
    expect(screenSource).toContain("output_digest");
    expect(screenSource).toContain("originating_workflow");
  });
  it("rendered hard lines + no out-of-scope powers", () => {
    expect(screenSource).toContain("Cannot verify, publish, attest, approve a governance outcome, or spend.");
    expect(screenSource).toContain("Agent cannot accept/reject; human cannot be agent; `Submitted` required.");
    expect(screenSource).toContain("no external effects");
    expect(screenSource).not.toContain("Baal");
    expect(screenSource).not.toContain("Moloch");
    expect(screenSource).not.toContain("@SyntropicAgent"); // not protocol; repo reviewer not runtime
  });
});
