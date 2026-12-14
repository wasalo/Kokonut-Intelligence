import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";

import {
  ImportApprovalStatus,
  ImportRecordStatus,
  type ImportDryRunRecord,
  type ImportExecutionRecord,
  type ImportPlanRecord,
} from "@kokonut/icp-client";

import {
  DryRunCardView,
  ExecutionCardView,
  ImportPlanCardView,
  ImportRoleSummary,
  reconciliationMatches,
} from "./ImportPage";

const HASH_A = "a".repeat(64);
const HASH_B = "b".repeat(64);
const caller = "reviewer-principal";

function plan(overrides: Partial<ImportPlanRecord["plan"]["approval"]> = {}): ImportPlanRecord {
  return {
    organization_id: "org-1",
    location_id: "location-1",
    plan: {
      plan_key: "plan-1",
      source: {
        source_id: "legacy-pg",
        source_version: 1,
        checksum: HASH_A,
        tenant_scope: "org-1",
        row_count: 10n,
        private: true,
      },
      mappings: [
        {
          mapping_key: "mapping-1",
          source_kind: "farm",
          source_id: "source-1",
          target_kind: "farm_activity",
          target_id: "target-1",
        },
      ],
      records: [
        {
          record_key: "record-1",
          source_kind: "farm",
          source_id: "source-1",
          target_kind: "farm_activity",
          payload_digest: HASH_B,
          source_version: 1,
        },
      ],
      created_by: "creator-principal",
      created_at_ns: 1n,
      approval: {
        plan_key: "plan-1",
        requested_by: "creator-principal",
        approved_by: undefined,
        status: ImportApprovalStatus.Requested,
        reason: undefined,
        approved_at_ns: undefined,
        ...overrides,
      },
    },
  };
}

function dryRun(overrides: Partial<ImportDryRunRecord["dry_run"]> = {}): ImportDryRunRecord {
  return {
    organization_id: "org-1",
    location_id: "location-1",
    dry_run: {
      plan_key: "plan-1",
      source: plan().plan.source,
      results: [
        {
          record_key: "record-1",
          source_kind: "farm",
          source_id: "source-1",
          target_kind: "farm_activity",
          target_id: "target-1",
          status: ImportRecordStatus.Pending,
          reason: undefined,
          payload_digest: HASH_B,
        },
      ],
      accepted: 1n,
      rejected: 0n,
      conflicts: 0n,
      replay_keys: ["replay-1"],
      ...overrides,
    },
  };
}

function execution(): ImportExecutionRecord {
  const dry = dryRun().dry_run;
  return {
    organization_id: "org-1",
    location_id: "location-1",
    plan_key: "plan-1",
    reconciliation: {
      dry_run: dry,
      approval: {
        plan_key: "plan-1",
        requested_by: "creator-principal",
        approved_by: caller,
        status: ImportApprovalStatus.Approved,
        reason: "checked",
        approved_at_ns: 2n,
      },
      applied: 1n,
      rolled_back: 0n,
      replay_keys: ["replay-1"],
    },
    target_receipts: [
      {
        record_key: "record-1",
        target_kind: "farm_activity",
        target_id: "target-1",
        payload_digest: HASH_B,
        idempotency_key: "target-apply-1",
      },
    ],
    executed_by: "creator-principal",
    executed_at_ns: 3n,
    rollback_receipts: [],
    rollback_reason: undefined,
    rolled_back_by: undefined,
    rolled_back_at_ns: undefined,
  };
}

const noop = () => {};

describe("import workflow rendering", () => {
  it("states owner, member, and read-only boundaries", () => {
    expect(
      renderToString(<ImportRoleSummary canManage={true} canReview={true} />),
    ).toContain("Owner access");
    const member = renderToString(
      <ImportRoleSummary canManage={false} canReview={true} />,
    );
    expect(member).toContain("Member access");
    expect(member).toContain("Create, dry-run, and apply controls are hidden");
    expect(
      renderToString(<ImportRoleSummary canManage={false} canReview={false} />),
    ).toContain("Read-only access");
  });

  it("hides self-approval and shows independent review", () => {
    const self = renderToString(
      <ImportPlanCardView
        record={plan()}
        caller="creator-principal"
        canManage={true}
        canReview={true}
        pending={false}
        onSelect={noop}
        onDryRun={noop}
        onApprove={noop}
        onReject={noop}
      />,
    );
    expect(self).not.toContain("Approve independently");
    expect(self).toContain("cannot approve or reject their own");

    const independent = renderToString(
      <ImportPlanCardView
        record={plan()}
        caller={caller}
        canManage={false}
        canReview={true}
        pending={false}
        onSelect={noop}
        onDryRun={noop}
        onApprove={noop}
        onReject={noop}
      />,
    );
    expect(independent).toContain("Approve independently");
    expect(independent).toContain("Reject");
    expect(independent).not.toContain("Run dry-run");
  });

  it("renders dry-run conflicts as non-applicable", () => {
    const clean = renderToString(<DryRunCardView record={dryRun()} />);
    expect(clean).toContain("Accepted");
    expect(clean).toContain("No rejects or conflicts");

    const conflict = renderToString(
      <DryRunCardView
        record={dryRun({
          accepted: 0n,
          conflicts: 1n,
          results: [
            {
              record_key: "record-1",
              source_kind: "farm",
              source_id: "source-1",
              target_kind: "farm_activity",
              target_id: "target-1",
              status: ImportRecordStatus.Conflict,
              reason: "target already exists",
              payload_digest: HASH_B,
            },
          ],
        })}
      />,
    );
    expect(conflict).toContain("cannot be applied");
    expect(conflict).toContain("target already exists");
  });

  it("renders execution reconciliation and tombstones", () => {
    const record = execution();
    expect(reconciliationMatches(record)).toBe(true);
    const html = renderToString(
      <ExecutionCardView
        record={record}
        tombstones={[
          {
            organization_id: "org-1",
            location_id: "location-1",
            plan_key: "plan-1",
            record_key: "record-1",
            target_kind: "farm_activity",
            target_id: "target-1",
            payload_digest: HASH_B,
            reason: "source rollback",
            rolled_back_by: caller,
            rolled_back_at_ns: 4n,
            idempotency_key: "rollback-1",
          },
        ]}
      />,
    );
    expect(html).toContain("Reconciles");
    expect(html).toContain("target-apply-1");
    expect(html).toContain("replay-1");
    expect(html).toContain("source rollback");
  });
});
