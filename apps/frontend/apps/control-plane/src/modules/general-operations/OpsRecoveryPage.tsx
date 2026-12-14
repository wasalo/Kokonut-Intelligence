import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import { Actor } from "@icp-sdk/core/agent";
import { Principal } from "@icp-sdk/core/principal";

import {
  createKokonutOpsActor,
  RecoveryAction,
  RecoveryRequestStatus,
  type BreakGlassRecord,
  type ControllerPolicy,
  type KokonutOpsActor,
  type OpsAuditEntry,
  type OwnershipTransferRecord,
} from "@kokonut/icp-client";

import { configurationFromEnvironment } from "../auth/SignInPanel";
import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import {
  createBreakGlass,
  createControllerPolicy,
  createOwnershipTransfer,
  decideBreakGlass,
  decideOwnershipTransfer,
  digestInput,
  isReasonDigest,
  listBreakGlass,
  listControllerPolicies,
  listOpsAudit,
  listOwnershipTransfers,
  OpsErrorFailure,
  opsIdempotencyKey,
  parsePrincipals,
  recoveryActionLabel,
  revokeControllerPolicy,
  type OpsAttempt,
} from "./opsRecoveryData";

function errorMessage(error: unknown): string {
  if (error instanceof OpsErrorFailure) return error.message;
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function timestamp(value: bigint | undefined): string {
  if (value === undefined) return "not recorded";
  const milliseconds = Number(value / 1_000_000n);
  if (!Number.isFinite(milliseconds) || milliseconds <= 0) return "not recorded";
  return new Date(milliseconds).toISOString();
}

function parseExpiry(value: string): bigint {
  const milliseconds = Date.parse(value);
  if (!Number.isFinite(milliseconds)) {
    throw new Error("Enter a valid expiry date and time.");
  }
  return BigInt(milliseconds) * 1_000_000n;
}

function principalText(principal: Principal): string {
  return principal.toText();
}

export function RecoveryBoundaryNote() {
  return (
    <p className="migration-note" role="note">
      These are controller-gated records only. They do not hold private keys,
      execute recovery, transfer canister control, release evidence keys, or
      change organization ownership. Independent controller thresholds and
      human approval remain required; production recovery is an owner-gated
      procedure.
    </p>
  );
}

export function ControllerPolicyCardView({
  policy,
  pending,
  onRevoke,
}: {
  policy: ControllerPolicy;
  pending: boolean;
  onRevoke: () => void;
}) {
  const active = policy.revoked_at_ns === undefined;
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{policy.policy_id}</h4>
          <p>organization <code>{policy.organization_id}</code></p>
        </div>
        <strong>{active ? "Active record" : "Revoked"}</strong>
      </header>
      <dl>
        <div><dt>Threshold</dt><dd>{policy.threshold} of {policy.controllers.length}</dd></div>
        <div><dt>Controllers</dt><dd>{policy.controllers.map(principalText).join(", ")}</dd></div>
        <div><dt>Recovery principal</dt><dd><code>{principalText(policy.recovery_principal)}</code></dd></div>
        <div><dt>Reason digest</dt><dd><code>{policy.reason_digest}</code></dd></div>
        <div><dt>Configured by</dt><dd><code>{principalText(policy.configured_by)}</code></dd></div>
        <div><dt>Configured</dt><dd>{timestamp(policy.configured_at_ns)}</dd></div>
        <div><dt>Expires</dt><dd>{timestamp(policy.expires_at_ns)}</dd></div>
        <div><dt>Revoked</dt><dd>{timestamp(policy.revoked_at_ns)}</dd></div>
      </dl>
      {active && (
        <button type="button" className="secondary-action" onClick={onRevoke} disabled={pending}>
          Revoke policy record
        </button>
      )}
    </article>
  );
}

export function BreakGlassCardView({
  record,
  caller,
  pending,
  onApprove,
  onReject,
  onRevoke,
}: {
  record: BreakGlassRecord;
  caller: string;
  pending: boolean;
  onApprove: () => void;
  onReject: () => void;
  onRevoke: () => void;
}) {
  const request = record.request;
  const requester = request.requested_by.toText();
  const alreadyApproved = request.approvals.some(
    (principal) => principal.toText() === caller,
  );
  const canDecide =
    request.status === RecoveryRequestStatus.Requested &&
    requester !== caller &&
    !alreadyApproved;
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{request.request_id}</h4>
          <p>policy <code>{record.policy_id}</code> · organization <code>{request.organization_id}</code></p>
        </div>
        <strong>{request.status}</strong>
      </header>
      <dl>
        <div><dt>Case digest</dt><dd><code>{request.case_digest}</code></dd></div>
        <div><dt>Requested by</dt><dd><code>{requester}</code></dd></div>
        <div><dt>Allowed actions</dt><dd>{request.allowed_actions.map(recoveryActionLabel).join(", ")}</dd></div>
        <div><dt>Approvals</dt><dd>{request.approvals.length} ({request.approvals.map(principalText).join(", ") || "none"})</dd></div>
        <div><dt>Expires</dt><dd>{timestamp(request.expires_at_ns)}</dd></div>
        <div><dt>Created</dt><dd>{timestamp(request.created_at_ns)}</dd></div>
        <div><dt>Decided</dt><dd>{timestamp(request.decided_at_ns)}</dd></div>
        <div><dt>Revoked</dt><dd>{timestamp(request.revoked_at_ns)}</dd></div>
      </dl>
      <div className="farm-activity-form-actions">
        {canDecide && (
          <>
            <button type="button" className="primary-action" onClick={onApprove} disabled={pending}>
              Approve independently
            </button>
            <button type="button" className="secondary-action" onClick={onReject} disabled={pending}>
              Reject
            </button>
          </>
        )}
        {request.status === RecoveryRequestStatus.Approved && (
          <button type="button" className="secondary-action" onClick={onRevoke} disabled={pending}>
            Revoke approved request
          </button>
        )}
      </div>
      {request.status === RecoveryRequestStatus.Requested && requester === caller && (
        <p className="migration-note" role="note">
          The requester cannot approve their own break-glass request.
        </p>
      )}
      {request.status === RecoveryRequestStatus.Approved && (
        <p className="migration-note" role="note">
          Approved means the threshold was met. It does not mean a recovery
          action was executed.
        </p>
      )}
    </article>
  );
}

export function OwnershipTransferCardView({
  record,
  caller,
  pending,
  onApprove,
  onReject,
}: {
  record: OwnershipTransferRecord;
  caller: string;
  pending: boolean;
  onApprove: () => void;
  onReject: () => void;
}) {
  const request = record.request;
  const requester = request.requested_by.toText();
  const alreadyApproved = request.approvals.some(
    (principal) => principal.toText() === caller,
  );
  const canDecide =
    request.status === RecoveryRequestStatus.Requested &&
    requester !== caller &&
    !alreadyApproved;
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{request.transfer_id}</h4>
          <p>policy <code>{record.policy_id}</code> · organization <code>{request.organization_id}</code></p>
        </div>
        <strong>{request.status}</strong>
      </header>
      <dl>
        <div><dt>Current owner</dt><dd><code>{principalText(request.current_owner)}</code></dd></div>
        <div><dt>New owner</dt><dd><code>{principalText(request.new_owner)}</code></dd></div>
        <div><dt>Reason digest</dt><dd><code>{request.reason_digest}</code></dd></div>
        <div><dt>Requested by</dt><dd><code>{requester}</code></dd></div>
        <div><dt>Approvals</dt><dd>{request.approvals.length} ({request.approvals.map(principalText).join(", ") || "none"})</dd></div>
        <div><dt>Expires</dt><dd>{timestamp(request.expires_at_ns)}</dd></div>
        <div><dt>Created</dt><dd>{timestamp(request.created_at_ns)}</dd></div>
        <div><dt>Decided</dt><dd>{timestamp(request.decided_at_ns)}</dd></div>
      </dl>
      <div className="farm-activity-form-actions">
        {canDecide && (
          <>
            <button type="button" className="primary-action" onClick={onApprove} disabled={pending}>
              Approve independently
            </button>
            <button type="button" className="secondary-action" onClick={onReject} disabled={pending}>
              Reject
            </button>
          </>
        )}
      </div>
      {request.status === RecoveryRequestStatus.Requested && requester === caller && (
        <p className="migration-note" role="note">
          The requester cannot approve their own ownership-transfer request.
        </p>
      )}
      <p className="migration-note" role="note">
        This record never transfers organization or canister ownership.
      </p>
    </article>
  );
}

export function OpsRecoveryPage() {
  const { actor: coreActor, state } = useIcpSessionContext();
  const signedIn = state.status === "signed-in";
  const caller = state.status === "signed-in" ? state.principal : "";
  const opsCanisterId = (
    configurationFromEnvironment().opsCanisterId ?? ""
  ).trim();
  const opsActor: KokonutOpsActor | null = useMemo(() => {
    if (!coreActor || opsCanisterId === "") return null;
    const agent = Actor.agentOf(coreActor);
    if (!agent) return null;
    return createKokonutOpsActor(opsCanisterId, { agent });
  }, [coreActor, opsCanisterId]);

  const [policies, setPolicies] = useState<ControllerPolicy[]>([]);
  const [breakGlass, setBreakGlass] = useState<BreakGlassRecord[]>([]);
  const [transfers, setTransfers] = useState<OwnershipTransferRecord[]>([]);
  const [audit, setAudit] = useState<OpsAuditEntry[]>([]);
  const [loading, setLoading] = useState(false);
  const [pending, setPending] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const attempts = useRef(new Map<string, OpsAttempt>());

  async function refresh() {
    if (!opsActor) return;
    setLoading(true);
    setError("");
    try {
      const [loadedPolicies, loadedBreakGlass, loadedTransfers, loadedAudit] =
        await Promise.all([
          listControllerPolicies(opsActor),
          listBreakGlass(opsActor),
          listOwnershipTransfers(opsActor),
          listOpsAudit(opsActor),
        ]);
      setPolicies(loadedPolicies);
      setBreakGlass(loadedBreakGlass);
      setTransfers(loadedTransfers);
      setAudit(loadedAudit.entries);
    } catch (caught) {
      setError(errorMessage(caught));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void refresh();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [opsActor]);

  async function run(
    tag: string,
    action: string,
    scope: string,
    payload: unknown,
    operation: (idempotencyKey: string) => Promise<void>,
  ) {
    if (!opsActor) return;
    const attemptKey = `${action}:${scope}`;
    const attempt = opsIdempotencyKey(
      attempts.current.get(attemptKey) ?? null,
      action,
      payload,
    );
    attempts.current.set(attemptKey, attempt);
    setPending(tag);
    setError("");
    setNotice("");
    try {
      await operation(attempt.key);
      attempts.current.delete(attemptKey);
    } catch (caught) {
      setError(errorMessage(caught));
    } finally {
      setPending("");
    }
  }

  async function handleCreatePolicy(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!opsActor) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const reasonDigest = digestInput(String(values.get("reasonDigest") ?? ""));
    if (!isReasonDigest(reasonDigest)) {
      setError("Reason digest must be 64 hexadecimal characters.");
      return;
    }
    let controllers: Principal[];
    let recoveryPrincipal: Principal;
    try {
      controllers = parsePrincipals(String(values.get("controllers") ?? "")).map(
        (value) => Principal.fromText(value),
      );
      recoveryPrincipal = Principal.fromText(
        String(values.get("recoveryPrincipal") ?? "").trim(),
      );
    } catch {
      setError("Enter valid controller and recovery principals.");
      return;
    }
    const threshold = Number(values.get("threshold") ?? "0");
    if (!Number.isInteger(threshold) || threshold < 1 || threshold > 255) {
      setError("Threshold must be an integer from 1 to 255.");
      return;
    }
    let expiresAt: bigint | undefined;
    const expiryText = String(values.get("expiresAt") ?? "").trim();
    if (expiryText !== "") {
      try {
        expiresAt = parseExpiry(expiryText);
      } catch (caught) {
        setError(errorMessage(caught));
        return;
      }
    }
    const input = {
      policy_id: String(values.get("policyId") ?? "").trim(),
      organization_id: String(values.get("organizationId") ?? "").trim(),
      controllers,
      threshold,
      recovery_principal: recoveryPrincipal,
      reason_digest: reasonDigest,
      expires_at_ns: expiresAt,
    };
    await run("policy-create", "policy-create", input.policy_id, input, async (key) => {
      await createControllerPolicy(opsActor, input, key);
      await refresh();
      form.reset();
      setNotice("Controller policy record created. It does not custody keys or execute recovery.");
    });
  }

  async function handleRevokePolicy(policy: ControllerPolicy) {
    if (!opsActor) return;
    await run(
      `policy-revoke-${policy.policy_id}`,
      "policy-revoke",
      policy.policy_id,
      { policyId: policy.policy_id },
      async (key) => {
        await revokeControllerPolicy(opsActor, policy.policy_id, key);
        await refresh();
        setNotice("Controller policy revoked.");
      },
    );
  }

  async function handleCreateBreakGlass(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!opsActor) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const caseDigest = digestInput(String(values.get("caseDigest") ?? ""));
    if (!isReasonDigest(caseDigest)) {
      setError("Case digest must be 64 hexadecimal characters.");
      return;
    }
    const allowedActions = values.getAll("actions").map(String) as RecoveryAction[];
    if (allowedActions.length === 0) {
      setError("Select at least one allowed recovery action.");
      return;
    }
    let expiresAt: bigint;
    try {
      expiresAt = parseExpiry(String(values.get("expiresAt") ?? ""));
    } catch (caught) {
      setError(errorMessage(caught));
      return;
    }
    const input = {
      request_id: String(values.get("requestId") ?? "").trim(),
      organization_id: String(values.get("organizationId") ?? "").trim(),
      policy_id: String(values.get("policyId") ?? "").trim(),
      case_digest: caseDigest,
      allowed_actions: allowedActions,
      expires_at_ns: expiresAt,
    };
    await run("break-create", "break-create", input.request_id, input, async (key) => {
      await createBreakGlass(opsActor, input, key);
      await refresh();
      form.reset();
      setNotice("Break-glass request recorded. Threshold approval is still required.");
    });
  }

  async function handleBreakGlassDecision(
    record: BreakGlassRecord,
    action: "approve" | "reject" | "revoke",
  ) {
    if (!opsActor) return;
    const requestId = record.request.request_id;
    await run(
      `break-${action}-${requestId}`,
      `break-${action}`,
      requestId,
      { requestId },
      async (key) => {
        await decideBreakGlass(opsActor, requestId, action, key);
        await refresh();
        setNotice(`Break-glass ${action} recorded.`);
      },
    );
  }

  async function handleCreateTransfer(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!opsActor) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const reasonDigest = digestInput(String(values.get("reasonDigest") ?? ""));
    if (!isReasonDigest(reasonDigest)) {
      setError("Reason digest must be 64 hexadecimal characters.");
      return;
    }
    let currentOwner: Principal;
    let newOwner: Principal;
    try {
      currentOwner = Principal.fromText(String(values.get("currentOwner") ?? "").trim());
      newOwner = Principal.fromText(String(values.get("newOwner") ?? "").trim());
    } catch {
      setError("Enter valid current and new owner principals.");
      return;
    }
    let expiresAt: bigint;
    try {
      expiresAt = parseExpiry(String(values.get("expiresAt") ?? ""));
    } catch (caught) {
      setError(errorMessage(caught));
      return;
    }
    const input = {
      transfer_id: String(values.get("transferId") ?? "").trim(),
      organization_id: String(values.get("organizationId") ?? "").trim(),
      policy_id: String(values.get("policyId") ?? "").trim(),
      current_owner: currentOwner,
      new_owner: newOwner,
      reason_digest: reasonDigest,
      expires_at_ns: expiresAt,
    };
    await run("transfer-create", "transfer-create", input.transfer_id, input, async (key) => {
      await createOwnershipTransfer(opsActor, input, key);
      await refresh();
      form.reset();
      setNotice("Ownership-transfer request recorded. No ownership was transferred.");
    });
  }

  async function handleTransferDecision(
    record: OwnershipTransferRecord,
    action: "approve" | "reject",
  ) {
    if (!opsActor) return;
    const transferId = record.request.transfer_id;
    await run(
      `transfer-${action}-${transferId}`,
      `transfer-${action}`,
      transferId,
      { transferId },
      async (key) => {
        await decideOwnershipTransfer(opsActor, transferId, action, key);
        await refresh();
        setNotice(`Ownership-transfer ${action} recorded. No ownership was transferred.`);
      },
    );
  }

  if (!signedIn) {
    return (
      <section aria-labelledby="ops-recovery-heading">
        <p className="eyebrow">Operations · controller recovery</p>
        <h2 id="ops-recovery-heading">Sign in to view controller recovery records</h2>
        <p className="lead">These records are controller-only and use the same Internet Identity session as the control plane.</p>
        <a className="primary-action" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (!opsCanisterId) {
    return (
      <section aria-labelledby="ops-recovery-heading">
        <p className="eyebrow">Operations · controller recovery</p>
        <h2 id="ops-recovery-heading">Ops canister not configured</h2>
        <p className="lead">
          Set <code>VITE_KOKONUT_OPS_CANISTER_ID</code> to the deployed ops
          canister id.
        </p>
      </section>
    );
  }

  return (
    <section aria-labelledby="ops-recovery-heading">
      <p className="eyebrow">Operations · controller recovery</p>
      <h2 id="ops-recovery-heading">Controller policy, break-glass, and transfer records</h2>
      <p className="lead">
        Review controller policy and independent approval records. This page
        never holds keys, executes recovery, or transfers control.
      </p>
      <RecoveryBoundaryNote />
      {error && <p role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      {loading && <p role="status">Loading recovery records…</p>}
      {pending && <p role="status">Recording {pending}…</p>}

      <section aria-labelledby="controller-policies-heading">
        <h3 id="controller-policies-heading">Controller policies</h3>
        <form onSubmit={(event) => void handleCreatePolicy(event)}>
          <div className="farm-activity-form-grid">
            <div className="farm-activity-field">
              <label htmlFor="policy-id">Policy id</label>
              <input id="policy-id" name="policyId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="policy-org">Organization id</label>
              <input id="policy-org" name="organizationId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="policy-threshold">Threshold (1–255)</label>
              <input id="policy-threshold" name="threshold" type="number" min="1" max="255" required defaultValue="1" />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="policy-recovery">Recovery principal</label>
              <input id="policy-recovery" name="recoveryPrincipal" required />
            </div>
            <div className="farm-activity-field farm-activity-field-wide">
              <label htmlFor="policy-controllers">Controller principals (one per line or comma-separated)</label>
              <textarea id="policy-controllers" name="controllers" required rows={3} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="policy-reason">Reason digest (64 hex)</label>
              <input id="policy-reason" name="reasonDigest" required pattern="[0-9a-fA-F]{64}" />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="policy-expiry">Expiry (optional)</label>
              <input id="policy-expiry" name="expiresAt" type="datetime-local" />
            </div>
          </div>
          <div className="farm-activity-form-actions">
            <button type="submit" className="primary-action" disabled={pending !== ""}>
              Create policy record
            </button>
          </div>
        </form>
        {policies.length === 0 ? <p>No controller policy records.</p> : (
          <div className="farm-activity-list">
            {policies.map((policy) => (
              <ControllerPolicyCardView
                key={policy.policy_id}
                policy={policy}
                pending={pending !== ""}
                onRevoke={() => void handleRevokePolicy(policy)}
              />
            ))}
          </div>
        )}
      </section>

      <section aria-labelledby="break-glass-heading">
        <h3 id="break-glass-heading">Break-glass requests</h3>
        <form onSubmit={(event) => void handleCreateBreakGlass(event)}>
          <div className="farm-activity-form-grid">
            <div className="farm-activity-field">
              <label htmlFor="break-id">Request id</label>
              <input id="break-id" name="requestId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="break-org">Organization id</label>
              <input id="break-org" name="organizationId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="break-policy">Policy id</label>
              <input id="break-policy" name="policyId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="break-case">Case digest (64 hex)</label>
              <input id="break-case" name="caseDigest" required pattern="[0-9a-fA-F]{64}" />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="break-expiry">Expiry</label>
              <input id="break-expiry" name="expiresAt" type="datetime-local" required />
            </div>
            <fieldset>
              <legend>Allowed recovery actions</legend>
              {Object.values(RecoveryAction).map((action) => (
                <label key={action}>
                  <input type="checkbox" name="actions" value={action} /> {recoveryActionLabel(action)}
                </label>
              ))}
            </fieldset>
          </div>
          <div className="farm-activity-form-actions">
            <button type="submit" className="primary-action" disabled={pending !== ""}>
              Request break-glass
            </button>
          </div>
        </form>
        {breakGlass.length === 0 ? <p>No break-glass requests.</p> : (
          <div className="farm-activity-list">
            {breakGlass.map((record) => (
              <BreakGlassCardView
                key={record.request.request_id}
                record={record}
                caller={caller}
                pending={pending !== ""}
                onApprove={() => void handleBreakGlassDecision(record, "approve")}
                onReject={() => void handleBreakGlassDecision(record, "reject")}
                onRevoke={() => void handleBreakGlassDecision(record, "revoke")}
              />
            ))}
          </div>
        )}
      </section>

      <section aria-labelledby="transfer-heading">
        <h3 id="transfer-heading">Ownership-transfer requests</h3>
        <form onSubmit={(event) => void handleCreateTransfer(event)}>
          <div className="farm-activity-form-grid">
            <div className="farm-activity-field">
              <label htmlFor="transfer-id">Transfer id</label>
              <input id="transfer-id" name="transferId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="transfer-org">Organization id</label>
              <input id="transfer-org" name="organizationId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="transfer-policy">Policy id</label>
              <input id="transfer-policy" name="policyId" required maxLength={120} />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="transfer-current">Current owner principal</label>
              <input id="transfer-current" name="currentOwner" required />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="transfer-new">New owner principal</label>
              <input id="transfer-new" name="newOwner" required />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="transfer-reason">Reason digest (64 hex)</label>
              <input id="transfer-reason" name="reasonDigest" required pattern="[0-9a-fA-F]{64}" />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="transfer-expiry">Expiry</label>
              <input id="transfer-expiry" name="expiresAt" type="datetime-local" required />
            </div>
          </div>
          <div className="farm-activity-form-actions">
            <button type="submit" className="primary-action" disabled={pending !== ""}>
              Record transfer request
            </button>
          </div>
        </form>
        {transfers.length === 0 ? <p>No ownership-transfer requests.</p> : (
          <div className="farm-activity-list">
            {transfers.map((record) => (
              <OwnershipTransferCardView
                key={record.request.transfer_id}
                record={record}
                caller={caller}
                pending={pending !== ""}
                onApprove={() => void handleTransferDecision(record, "approve")}
                onReject={() => void handleTransferDecision(record, "reject")}
              />
            ))}
          </div>
        )}
      </section>

      <section aria-labelledby="ops-audit-heading">
        <h3 id="ops-audit-heading">Append-only ops audit</h3>
        {audit.length === 0 ? <p>No audit entries returned.</p> : (
          <ul>
            {audit.map((entry) => (
              <li key={String(entry.sequence)}>
                #{String(entry.sequence)} · {entry.action} · <code>{entry.subject_id}</code> · {timestamp(entry.occurred_at_ns)}
              </li>
            ))}
          </ul>
        )}
      </section>
    </section>
  );
}
