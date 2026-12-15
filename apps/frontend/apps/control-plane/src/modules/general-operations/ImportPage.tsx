import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import { Actor } from "@icp-sdk/core/agent";

import {
  createKokonutImportActor,
  ImportApprovalStatus,
  type ImportDryRunRecord,
  type ImportExecutionRecord,
  type ImportPlanRecord,
  type KokonutImportActor,
  type Location,
  type Membership,
  type Organization,
} from "@kokonut/icp-client";

import { configurationFromEnvironment } from "../auth/SignInPanel";
import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { getMyMembership, isOwner } from "./organizationAdminData";
import { listLocations, listOrganizations } from "./locationSetupData";
import {
  applyImport,
  createPlan,
  decidePlan,
  dryRun,
  ImportErrorFailure,
  importIdempotencyKey,
  isDigest,
  listExecutions,
  listPlans,
  listTombstones,
  parseMappings,
  parseRecords,
  parseTargetIdentities,
  parseTargetReceipts,
  rollbackImport,
  type ImportAttempt,
  type ImportTombstone,
} from "./importData";

function errorMessage(error: unknown): string {
  if (error instanceof ImportErrorFailure) return error.message;
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function timestamp(value: bigint | undefined): string {
  if (value === undefined) return "not recorded";
  const milliseconds = Number(value / 1_000_000n);
  if (!Number.isFinite(milliseconds) || milliseconds <= 0) return "not recorded";
  return new Date(milliseconds).toISOString();
}

export function ImportRoleSummary({
  canManage,
  canReview,
}: {
  canManage: boolean;
  canReview: boolean;
}) {
  return (
    <p className="migration-note" role="note">
      {canManage
        ? "Owner access: create plans, record dry-runs, and record complete client-receipt apply sets."
        : canReview
          ? "Member access: read plans and independently approve/reject or roll back as the original approver. Create, dry-run, and apply controls are hidden."
          : "Read-only access: no import write or review capability is available for this principal."}
      {" "}The canister re-checks current delegation, requester/approver
      separation, and the original independent approver for rollback.
    </p>
  );
}

export function ImportPlanCardView({
  record,
  caller,
  canManage,
  canReview,
  pending,
  onSelect,
  onDryRun,
  onApprove,
  onReject,
}: {
  record: ImportPlanRecord;
  caller: string;
  canManage: boolean;
  canReview: boolean;
  pending: boolean;
  onSelect: () => void;
  onDryRun: () => void;
  onApprove: () => void;
  onReject: () => void;
}) {
  const plan = record.plan;
  const requester = plan.approval.requested_by;
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{plan.plan_key}</h4>
          <p>source <code>{plan.source.source_id}</code> v{plan.source.source_version}</p>
        </div>
        <strong>{plan.approval.status}</strong>
      </header>
      <dl>
        <div><dt>Location</dt><dd><code>{record.location_id}</code></dd></div>
        <div><dt>Tenant scope</dt><dd><code>{plan.source.tenant_scope}</code></dd></div>
        <div><dt>Checksum</dt><dd><code>{plan.source.checksum}</code></dd></div>
        <div><dt>Rows declared</dt><dd>{String(plan.source.row_count)}</dd></div>
        <div><dt>Mappings</dt><dd>{plan.mappings.length}</dd></div>
        <div><dt>Records</dt><dd>{plan.records.length}</dd></div>
        <div><dt>Created by</dt><dd><code>{plan.created_by}</code></dd></div>
        <div><dt>Approved by</dt><dd><code>{plan.approval.approved_by ?? "not recorded"}</code></dd></div>
        <div><dt>Review reason</dt><dd>{plan.approval.reason ?? "none"}</dd></div>
      </dl>
      <div className="farm-activity-form-actions">
        <button type="button" className="secondary-action" onClick={onSelect} disabled={pending}>
          Select plan
        </button>
        {canManage && (
          <button type="button" className="secondary-action" onClick={onDryRun} disabled={pending}>
            Run dry-run
          </button>
        )}
        {canReview && plan.approval.status === ImportApprovalStatus.Requested && requester !== caller && (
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
      {canReview && plan.approval.status === ImportApprovalStatus.Requested && requester === caller && (
        <p className="migration-note" role="note">
          The requester cannot approve or reject their own import plan.
        </p>
      )}
    </article>
  );
}

export function DryRunCardView({ record }: { record: ImportDryRunRecord }) {
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>Dry-run · {record.dry_run.plan_key}</h4>
          <p>source <code>{record.dry_run.source.source_id}</code> v{record.dry_run.source.source_version}</p>
        </div>
      </header>
      <dl>
        <div><dt>Accepted</dt><dd>{String(record.dry_run.accepted)}</dd></div>
        <div><dt>Rejected</dt><dd>{String(record.dry_run.rejected)}</dd></div>
        <div><dt>Conflicts</dt><dd>{String(record.dry_run.conflicts)}</dd></div>
      </dl>
      <ul>
        {record.dry_run.results.map((result) => (
          <li key={result.record_key}>
            <code>{result.record_key}</code> · {result.status} · target {result.target_id ?? "none"} · {result.reason ?? "no reason"}
          </li>
        ))}
      </ul>
      {record.dry_run.rejected > 0 || record.dry_run.conflicts > 0 ? (
        <p className="migration-note" role="alert">
          This dry-run cannot be applied. Resolve missing mappings and target
          conflicts, then create a new plan/dry-run.
        </p>
      ) : (
        <p className="migration-note" role="status">
          No rejects or conflicts. Apply remains blocked until independent
          approval and complete client target receipts.
        </p>
      )}
    </article>
  );
}

export function reconciliationMatches(record: ImportExecutionRecord): boolean {
  return (
    record.reconciliation.approval.status === ImportApprovalStatus.Approved &&
    record.reconciliation.applied + record.reconciliation.rolled_back ===
      record.reconciliation.dry_run.accepted &&
    record.reconciliation.dry_run.rejected === 0n &&
    record.reconciliation.dry_run.conflicts === 0n
  );
}

export function ExecutionCardView({
  record,
  tombstones,
}: {
  record: ImportExecutionRecord;
  tombstones: ImportTombstone[];
}) {
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>Execution · {record.plan_key}</h4>
          <p>executed by <code>{record.executed_by}</code></p>
        </div>
        <strong>{record.rolled_back_at_ns === undefined ? "Recorded" : "Rolled back"}</strong>
      </header>
      <dl>
        <div><dt>Applied</dt><dd>{String(record.reconciliation.applied)}</dd></div>
        <div><dt>Rolled back</dt><dd>{String(record.reconciliation.rolled_back)}</dd></div>
        <div><dt>Reconciles</dt><dd>{reconciliationMatches(record) ? "yes" : "no"}</dd></div>
        <div><dt>Executed</dt><dd>{timestamp(record.executed_at_ns)}</dd></div>
        <div><dt>Rollback reason</dt><dd>{record.rollback_reason ?? "none"}</dd></div>
        <div><dt>Rolled back by</dt><dd><code>{record.rolled_back_by ?? "not recorded"}</code></dd></div>
        <div><dt>Rolled back at</dt><dd>{timestamp(record.rolled_back_at_ns)}</dd></div>
      </dl>
      <h5>Target receipts</h5>
      <ul>
        {record.target_receipts.map((receipt) => (
          <li key={receipt.record_key}>
            <code>{receipt.record_key}</code> · {receipt.target_kind}/{receipt.target_id} · {receipt.payload_digest} · key <code>{receipt.idempotency_key}</code>
          </li>
        ))}
      </ul>
      <h5>Replay keys</h5>
      <ul>
        {record.reconciliation.replay_keys.map((key) => (
          <li key={key}><code>{key}</code></li>
        ))}
      </ul>
      <h5>Tombstones</h5>
      {tombstones.length === 0 ? <p>No tombstones recorded.</p> : (
        <ul>
          {tombstones.map((tombstone) => (
            <li key={tombstone.record_key}>
              <code>{tombstone.record_key}</code> · {tombstone.target_kind}/{tombstone.target_id} · {tombstone.reason} · <code>{tombstone.rolled_back_by}</code>
            </li>
          ))}
        </ul>
      )}
    </article>
  );
}

export function ImportPage() {
  const { actor: coreActor, state } = useIcpSessionContext();
  const signedIn = state.status === "signed-in";
  const caller = state.status === "signed-in" ? state.principal : "";
  const importCanisterId = (
    configurationFromEnvironment().importCanisterId ?? ""
  ).trim();
  const importActor: KokonutImportActor | null = useMemo(() => {
    if (!coreActor || importCanisterId === "") return null;
    const agent = Actor.agentOf(coreActor);
    if (!agent) return null;
    return createKokonutImportActor(importCanisterId, { agent });
  }, [coreActor, importCanisterId]);

  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [locations, setLocations] = useState<Location[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [locationId, setLocationId] = useState("");
  const [membership, setMembership] = useState<Membership | null>(null);
  const [plans, setPlans] = useState<ImportPlanRecord[]>([]);
  const [selectedPlanKey, setSelectedPlanKey] = useState("");
  const [dryRuns, setDryRuns] = useState<Record<string, ImportDryRunRecord>>({});
  const [executions, setExecutions] = useState<ImportExecutionRecord[]>([]);
  const [tombstones, setTombstones] = useState<ImportTombstone[]>([]);
  const [loading, setLoading] = useState(false);
  const [pending, setPending] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [reviewReason, setReviewReason] = useState("");
  const attempts = useRef(new Map<string, ImportAttempt>());
  const requestVersion = useRef(0);

  const selectedOrganization = organizations.find(
    (organization) => organization.id === organizationId,
  );
  const canManage =
    signedIn &&
    ((selectedOrganization?.owner.toText() === caller) ||
      (membership !== null && isOwner(membership.role)));
  const canReview = signedIn && (canManage || membership !== null);
  const selectedPlan = plans.find(
    (record) => record.plan.plan_key === selectedPlanKey,
  ) ?? null;
  const selectedDryRun = selectedPlanKey === ""
    ? undefined
    : dryRuns[selectedPlanKey];
  const selectedExecution = executions.find(
    (record) => record.plan_key === selectedPlanKey,
  ) ?? null;

  async function run(
    tag: string,
    action: string,
    scope: string,
    payload: unknown,
    operation: (idempotencyKey: string) => Promise<void>,
  ) {
    if (!importActor) return;
    const attemptKey = `${action}:${scope}`;
    const attempt = importIdempotencyKey(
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

  async function refresh() {
    const request = ++requestVersion.current;
    if (!coreActor || !importActor || !organizationId || !locationId) {
      setPlans([]);
      setExecutions([]);
      setMembership(null);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const [loadedMembership, loadedPlans, loadedExecutions] = await Promise.all([
        getMyMembership(coreActor, organizationId).catch(() => null),
        listPlans(importActor, organizationId, locationId),
        listExecutions(importActor, organizationId, locationId),
      ]);
      if (request !== requestVersion.current) return;
      setMembership(loadedMembership);
      setPlans(loadedPlans);
      setExecutions(loadedExecutions);
      setSelectedPlanKey((current) =>
        loadedPlans.some((record) => record.plan.plan_key === current)
          ? current
          : loadedPlans[0]?.plan.plan_key ?? "",
      );
    } catch (caught) {
      if (request !== requestVersion.current) return;
      setError(errorMessage(caught));
      setPlans([]);
      setExecutions([]);
    } finally {
      if (request === requestVersion.current) setLoading(false);
    }
  }

  useEffect(() => {
    if (!coreActor || !signedIn) {
      setOrganizations([]);
      setOrganizationId("");
      return;
    }
    let active = true;
    void listOrganizations(coreActor)
      .then((loaded) => {
        if (!active) return;
        setOrganizations(loaded);
        setOrganizationId((current) =>
          loaded.some((organization) => organization.id === current)
            ? current
            : loaded[0]?.id ?? "",
        );
      })
      .catch((caught: unknown) => {
        if (active) setError(errorMessage(caught));
      });
    return () => {
      active = false;
    };
  }, [coreActor, signedIn]);

  useEffect(() => {
    if (!coreActor || !signedIn || !organizationId) {
      setLocations([]);
      setLocationId("");
      return;
    }
    let active = true;
    void listLocations(coreActor, organizationId)
      .then((loaded) => {
        if (!active) return;
        setLocations(loaded);
        setLocationId((current) =>
          loaded.some((location) => location.id === current)
            ? current
            : loaded[0]?.id ?? "",
        );
      })
      .catch((caught: unknown) => {
        if (active) setError(errorMessage(caught));
      });
    return () => {
      active = false;
    };
  }, [coreActor, signedIn, organizationId]);

  useEffect(() => {
    void refresh();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [coreActor, importActor, organizationId, locationId]);

  useEffect(() => {
    if (!importActor || !organizationId || !locationId || !selectedPlanKey) {
      setTombstones([]);
      return;
    }
    let active = true;
    void listTombstones(importActor, organizationId, locationId, selectedPlanKey)
      .then((loaded) => {
        if (active) setTombstones(loaded);
      })
      .catch(() => {
        if (active) setTombstones([]);
      });
    return () => {
      active = false;
    };
  }, [importActor, organizationId, locationId, selectedPlanKey]);

  async function handleCreatePlan(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!importActor || !organizationId || !locationId) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const checksum = String(values.get("checksum") ?? "").trim().toLowerCase();
    if (!isDigest(checksum)) {
      setError("Source checksum must be 64 hexadecimal characters.");
      return;
    }
    let sourceVersion: number;
    let rowCount: bigint;
    let mappings;
    let records;
    try {
      sourceVersion = Number(values.get("sourceVersion") ?? "1");
      rowCount = BigInt(String(values.get("rowCount") ?? "0"));
      if (!Number.isInteger(sourceVersion) || sourceVersion < 1 || rowCount < 1n) {
        throw new Error("invalid source bounds");
      }
      mappings = parseMappings(String(values.get("mappings") ?? ""));
      records = parseRecords(String(values.get("records") ?? ""));
    } catch (caught) {
      setError(errorMessage(caught));
      return;
    }
    const input = {
      organization_id: organizationId,
      location_id: locationId,
      plan_key: String(values.get("planKey") ?? "").trim(),
      source: {
        source_id: String(values.get("sourceId") ?? "").trim(),
        source_version: sourceVersion,
        checksum,
        tenant_scope: organizationId,
        row_count: rowCount,
        private: values.get("private") === "on",
      },
      mappings,
      records,
    };
    await run("plan-create", "plan-create", input.plan_key, input, async (key) => {
      await createPlan(importActor, input, key);
      await refresh();
      form.reset();
      setNotice("Import plan created. Run a dry-run before independent approval.");
    });
  }

  async function handleDryRun(record: ImportPlanRecord, targetText = "") {
    if (!importActor) return;
    let existingTargets;
    try {
      existingTargets = parseTargetIdentities(targetText);
    } catch (caught) {
      setError(errorMessage(caught));
      return;
    }
    const input = {
      organization_id: record.organization_id,
      location_id: record.location_id,
      plan_key: record.plan.plan_key,
      existing_target_ids: existingTargets,
    };
    await run(
      `dry-run-${record.plan.plan_key}`,
      "dry-run",
      record.plan.plan_key,
      input,
      async (key) => {
        const result = await dryRun(importActor, input, key);
        setDryRuns((current) => ({ ...current, [result.dry_run.plan_key]: result }));
        setNotice("Dry-run recorded. No source or target writes occurred.");
      },
    );
  }

  async function handleDryRunWithTargets(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!selectedPlan) return;
    const values = new FormData(event.currentTarget);
    await handleDryRun(selectedPlan, String(values.get("existingTargets") ?? ""));
  }

  async function handleDecision(
    record: ImportPlanRecord,
    action: "approve" | "reject",
  ) {
    if (!importActor) return;
    if (reviewReason.trim() === "") {
      setError("Enter a review reason before recording this decision.");
      return;
    }
    const input = {
      organization_id: record.organization_id,
      location_id: record.location_id,
      plan_key: record.plan.plan_key,
      reason: reviewReason.trim(),
    };
    await run(
      `plan-${action}-${record.plan.plan_key}`,
      `plan-${action}`,
      record.plan.plan_key,
      input,
      async (key) => {
        await decidePlan(importActor, input, action, key);
        await refresh();
        setNotice(`Import plan ${action} recorded.`);
      },
    );
  }

  async function handleApply(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!importActor || !selectedPlan) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    let receipts;
    try {
      receipts = parseTargetReceipts(String(values.get("receipts") ?? ""));
    } catch (caught) {
      setError(errorMessage(caught));
      return;
    }
    const input = {
      organization_id: selectedPlan.organization_id,
      location_id: selectedPlan.location_id,
      plan_key: selectedPlan.plan.plan_key,
      target_receipts: receipts,
    };
    await run(
      `apply-${selectedPlan.plan.plan_key}`,
      "apply",
      selectedPlan.plan.plan_key,
      input,
      async (key) => {
        const result = await applyImport(importActor, input, key);
        await refresh();
        form.reset();
        setNotice(
          `Execution recorded for ${result.reconciliation.applied} target receipt(s). No target was written by this page.`,
        );
      },
    );
  }

  async function handleRollback(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!importActor || !selectedPlan) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const reason = String(values.get("reason") ?? "").trim();
    if (reason === "") {
      setError("Enter a rollback reason.");
      return;
    }
    let receipts;
    try {
      receipts = parseTargetReceipts(String(values.get("receipts") ?? ""));
    } catch (caught) {
      setError(errorMessage(caught));
      return;
    }
    const input = {
      organization_id: selectedPlan.organization_id,
      location_id: selectedPlan.location_id,
      plan_key: selectedPlan.plan.plan_key,
      reason,
      target_receipts: receipts,
    };
    await run(
      `rollback-${selectedPlan.plan.plan_key}`,
      "rollback",
      selectedPlan.plan.plan_key,
      input,
      async (key) => {
        await rollbackImport(importActor, input, key);
        await refresh();
        form.reset();
        setNotice("Rollback and tombstones recorded. No target was changed by this page.");
      },
    );
  }

  if (!signedIn) {
    return (
      <section aria-labelledby="import-heading">
        <p className="eyebrow">Operations · candidate import</p>
        <h2 id="import-heading">Sign in to use candidate import</h2>
        <p className="lead">Import plans and approvals require the same Internet Identity session as the control plane.</p>
        <a className="primary-action" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (!importCanisterId) {
    return (
      <section aria-labelledby="import-heading">
        <p className="eyebrow">Operations · candidate import</p>
        <h2 id="import-heading">Import canister not configured</h2>
        <p className="lead">
          Set <code>VITE_KOKONUT_IMPORT_CANISTER_ID</code> to the deployed
          import canister id.
        </p>
      </section>
    );
  }

  return (
    <section aria-labelledby="import-heading">
      <p className="eyebrow">Operations · candidate import</p>
      <h2 id="import-heading">Import plans, approval, and reconciliation</h2>
      <p className="lead">
        Create a source-agnostic plan, dry-run it against caller-supplied target
        identities, obtain independent approval, and record client-mediated
        apply/rollback receipts. This page never connects to a source, runs
        SQL, opens a URL, writes a target, or switches authority.
      </p>
      <ImportRoleSummary canManage={canManage} canReview={canReview} />
      {error && <p role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      {loading && <p role="status">Loading import records…</p>}
      {pending && <p role="status">Recording {pending}…</p>}

      <div className="farm-activity-form-grid">
        <div className="farm-activity-field">
          <label htmlFor="import-organization">Organization</label>
          <select id="import-organization" value={organizationId} onChange={(event) => setOrganizationId(event.target.value)}>
            {organizations.map((organization) => (
              <option key={organization.id} value={organization.id}>
                {organization.name} · {organization.id}
              </option>
            ))}
          </select>
        </div>
        <div className="farm-activity-field">
          <label htmlFor="import-location">Location</label>
          <select id="import-location" value={locationId} onChange={(event) => setLocationId(event.target.value)}>
            {locations.map((location) => (
              <option key={location.id} value={location.id}>
                {location.name} · {location.id}
              </option>
            ))}
          </select>
        </div>
      </div>

      {canManage && (
        <section aria-labelledby="plan-create-heading">
          <h3 id="plan-create-heading">Create an import plan</h3>
          <form onSubmit={(event) => void handleCreatePlan(event)}>
            <div className="farm-activity-form-grid">
              <div className="farm-activity-field">
                <label htmlFor="plan-key">Plan key</label>
                <input id="plan-key" name="planKey" required maxLength={120} />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="source-id">Source id</label>
                <input id="source-id" name="sourceId" required maxLength={120} />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="source-version">Source version</label>
                <input id="source-version" name="sourceVersion" type="number" min="1" defaultValue="1" required />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="source-checksum">Source checksum (64 hex)</label>
                <input id="source-checksum" name="checksum" required pattern="[0-9a-fA-F]{64}" />
              </div>
              <div className="farm-activity-field">
                <label htmlFor="source-rows">Declared row count</label>
                <input id="source-rows" name="rowCount" type="number" min="1" required />
              </div>
              <label className="farm-activity-field">
                <input type="checkbox" name="private" defaultChecked /> Private source marker
              </label>
              <div className="farm-activity-field farm-activity-field-wide">
                <label htmlFor="plan-mappings">
                  Mappings: mapping_key|source_kind|source_id|target_kind|target_id (one per line)
                </label>
                <textarea id="plan-mappings" name="mappings" required rows={4} />
              </div>
              <div className="farm-activity-field farm-activity-field-wide">
                <label htmlFor="plan-records">
                  Records: record_key|source_kind|source_id|target_kind|payload_digest|source_version (one per line)
                </label>
                <textarea id="plan-records" name="records" required rows={5} />
              </div>
            </div>
            <div className="farm-activity-form-actions">
              <button type="submit" className="primary-action" disabled={pending !== ""}>
                Create plan
              </button>
            </div>
          </form>
        </section>
      )}

      <section aria-labelledby="plans-heading">
        <h3 id="plans-heading">Plans</h3>
        <label htmlFor="import-review-reason">Review reason for the next decision</label>
        <textarea id="import-review-reason" value={reviewReason} onChange={(event) => setReviewReason(event.target.value)} maxLength={4096} />
        {plans.length === 0 ? <p>No import plans exist for this location.</p> : (
          <div className="farm-activity-list">
            {plans.map((record) => (
              <ImportPlanCardView
                key={record.plan.plan_key}
                record={record}
                caller={caller}
                canManage={canManage}
                canReview={canReview}
                pending={pending !== ""}
                onSelect={() => setSelectedPlanKey(record.plan.plan_key)}
                onDryRun={() => void handleDryRun(record)}
                onApprove={() => void handleDecision(record, "approve")}
                onReject={() => void handleDecision(record, "reject")}
              />
            ))}
          </div>
        )}
      </section>

      {selectedPlan && (
        <section aria-labelledby="dry-run-heading">
          <h3 id="dry-run-heading">Dry-run and apply · {selectedPlan.plan.plan_key}</h3>
          <p>
            Dry-runs use caller-supplied existing target identities. The page
            does not query target canisters or source systems.
          </p>
          {selectedDryRun ? <DryRunCardView record={selectedDryRun} /> : (
            <p>No dry-run has been recorded in this browser session for the selected plan.</p>
          )}
          {canManage && (
            <form onSubmit={(event) => void handleDryRunWithTargets(event)}>
              <label htmlFor="existing-targets">
                Existing target identities: target_kind|target_id (one per line, optional)
              </label>
              <textarea id="existing-targets" name="existingTargets" rows={3} />
              <div className="farm-activity-form-actions">
                <button type="submit" className="secondary-action" disabled={pending !== ""}>
                  Run dry-run with these targets
                </button>
              </div>
            </form>
          )}
          {canManage && selectedPlan.plan.approval.status === ImportApprovalStatus.Approved && (
            <form onSubmit={(event) => void handleApply(event)}>
              <h4>Record client target receipts</h4>
              <p>
                Apply the accepted records to their target canisters with their
                own idempotent methods first. Then paste one receipt per
                accepted record. This page only records the complete set.
              </p>
              <label htmlFor="apply-receipts">
                Receipts: record_key|target_kind|target_id|payload_digest|idempotency_key (one per line)
              </label>
              <textarea id="apply-receipts" name="receipts" required rows={5} />
              <div className="farm-activity-form-actions">
                <button type="submit" className="primary-action" disabled={pending !== ""}>
                  Record apply
                </button>
              </div>
            </form>
          )}
        </section>
      )}

      {selectedExecution && (
        <section aria-labelledby="execution-heading">
          <h3 id="execution-heading">Execution and reconciliation</h3>
          <ExecutionCardView record={selectedExecution} tombstones={tombstones} />
          {selectedPlan && selectedExecution.rolled_back_at_ns === undefined &&
            selectedPlan.plan.approval.approved_by === caller && (
            <form onSubmit={(event) => void handleRollback(event)}>
              <h4>Record rollback as original independent approver</h4>
              <p>
                Compensate/delete the target records first with their own
                idempotent methods, then record the complete tombstone receipt
                set and a reason. This page does not change targets.
              </p>
              <label htmlFor="rollback-reason">Rollback reason</label>
              <textarea id="rollback-reason" name="reason" required maxLength={4096} />
              <label htmlFor="rollback-receipts">
                Tombstone receipts: record_key|target_kind|target_id|payload_digest|idempotency_key (one per line)
              </label>
              <textarea id="rollback-receipts" name="receipts" required rows={5} />
              <div className="farm-activity-form-actions">
                <button type="submit" className="primary-action" disabled={pending !== ""}>
                  Record rollback
                </button>
              </div>
            </form>
          )}
        </section>
      )}
    </section>
  );
}
