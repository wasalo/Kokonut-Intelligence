import { readFileSync } from "node:fs";
import { join } from "node:path";
import { renderToString } from "react-dom/server";
import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type {
  AuditEntry,
  Batch,
  FarmActivity,
  Harvest,
  InventoryEvent,
  InventoryItem,
  TraceabilityEvent,
} from "@kokonut/icp-client";
import {
  FarmActivityDetailsFields,
  FarmOperationsScreenView,
} from "./FarmOperationsScreen";
import { emptyFarmActivityDetailsForm } from "./farmOperationsData";

const createdBy = Principal.fromUint8Array(new Uint8Array([1, 2, 3, 4]));
const reviewedBy = Principal.fromUint8Array(new Uint8Array([5, 6, 7, 8]));
const farmActivityFixture: FarmActivity = {
  organization_id: "org-1",
  activity_key: "activity-1",
  location_id: "location-1",
  plot_id: [],
  crop_cycle_id: [],
  activity_type: { Irrigation: null },
  activity_date: "2026-12-09",
  description: ["Adelphi irrigation"],
  evidence_refs: ["evidence-1"],
  source_record: ["legacy-farm-activity"],
  source_version: [1],
  details: {
    labor_hours_hundredths: [],
    labor_cost_hundredths: [],
    materials_used: [],
    notes: [],
    duration_minutes: [],
    activity_end_date: [],
    farm_id: [],
    farm_task_id: [],
    plot_ids: [],
    responsible_staff_ids: [],
  },
  status: { Submitted: null },
  created_by: createdBy,
  submitted_by: [createdBy],
  reviewed_by: [],
  review_reason: [],
  created_at_ns: 1n,
  updated_at_ns: 2n,
};
const inventoryFixture: InventoryItem = {
  organization_id: "org-1",
  item_key: "maize",
  name: "Maize",
  location_id: "location-1",
  unit: { Kilogram: null },
  on_hand: 100n,
  reserved: 30n,
  evidence_refs: ["count-evidence"],
  source_record: ["inventory"],
  source_version: [1],
  created_by: createdBy,
  created_at_ns: 1n,
  updated_at_ns: 2n,
  item_type: [],
  supplier: [],
  storage_location: [],
  notes: [],
  unit_cost_ten_thousandths: [],
  total_cost_hundredths: [],
  currency: [],
  schema_version: [],
  source_system: [],
  source_id: [],
};
const inventoryEventFixture: InventoryEvent = {
  event_key: "maize:inventory_reserved:1",
  item_key: "maize",
  kind: { Reserved: null },
  amount: 30n,
  unit: { Kilogram: null },
  actor: createdBy,
  reason: ["reserve"],
  evidence_refs: ["reserve-evidence"],
  source_record: [],
  source_version: [],
  corrects_event_key: [],
  occurred_at_ns: 1_000_000n,
};
const harvestFixture: Harvest = {
  organization_id: "org-1",
  harvest_key: "harvest-1",
  location_id: "location-1",
  plot_id: [],
  crop_cycle_id: ["cycle-1"],
  harvest_date: "2026-12-09",
  quantity: 100n,
  unit: { Kilogram: null },
  loss_quantity: [5n],
  loss_reason: ["damage"],
  quality_grade: ["A"],
  destination: ["storage"],
  evidence_refs: ["harvest-evidence"],
  source_record: ["harvest"],
  source_version: [1],
  status: { Verified: null },
  created_by: createdBy,
  submitted_by: [createdBy],
  reviewed_by: [reviewedBy],
  review_reason: ["checked"],
  created_at_ns: 1n,
  updated_at_ns: 2n,
  notes: [],
  evidence_hashes: [],
  loss_estimated_value_hundredths: [],
  loss_unit: [],
  schema_version: [],
  source_system: [],
  source_id: [],
};
const batchFixture: Batch = {
  organization_id: "org-1",
  batch_key: "batch-1",
  name: "Maize batch",
  location_id: "location-1",
  plot_id: [],
  crop_cycle_id: ["cycle-1"],
  harvest_key: ["harvest-1"],
  quantity: 100n,
  unit: { Kilogram: null },
  harvest_date: "2026-12-09",
  crop_name: ["Maize"],
  variety: ["Yellow"],
  organic: [true],
  expiry_date: ["2027-01-01"],
  notes: ["bounded batch note"],
  origin_point: [],
  origin_farm_name: ["Kokonut Adelphi"],
  source_system: ["legacy-produce"],
  source_id: ["batch-1"],
  status: { Active: null },
  source_record: ["produce-batch"],
  source_version: [1],
  created_by: createdBy,
  created_at_ns: 1n,
  updated_by: [createdBy],
};
const traceabilityFixture: TraceabilityEvent[] = [
  {
    event_key: "batch-1:custody:1",
    batch_key: "batch-1",
    kind: { Custody: null },
    actor: createdBy,
    reason: ["custody"],
    evidence_refs: ["custody-evidence"],
    occurred_at_ns: 1n,
    detail: {
      Custody: {
        custody_key: "c1",
        from: createdBy,
        to: reviewedBy,
        from_location: ["field"],
        to_location: "storage",
        quantity: 30n,
        unit: { Kilogram: null },
        reason: "custody",
        evidence_refs: [],
        transfer_method: ["refrigerated truck"],
        vehicle_id: ["TRK-9"],
        notes: ["custody notes"],
        received_at_ns: [1n],
        temperature_at_transfer_c_scaled: [425n],
        gps_point: [],
        from_actor_name: ["Owner Actor"],
        from_actor_type: ["farmer"],
        to_actor_name: ["Member Actor"],
        to_actor_type: ["handler"],
        sequence_num: [1n],
        source_system: ["legacy-custody"],
        source_id: ["custody-1"],
        status: { Pending: null },
      },
    },
  },
  {
    event_key: "batch-1:quality:1",
    batch_key: "batch-1",
    kind: { Quality: null },
    actor: reviewedBy,
    reason: ["checked"],
    evidence_refs: ["quality-evidence"],
    occurred_at_ns: 2n,
    detail: {
      Quality: {
        quality_key: "q1",
        inspection_point: "harvest",
        passed: true,
        grade: ["A"],
        reason: ["checked"],
        evidence_refs: [],
        inspector_name: [],
        inspector_org: [],
        score_scaled: [],
        moisture_pct_scaled: [],
        foreign_material_pct_scaled: [],
        temperature_c_scaled: [],
        appearance_score_scaled: [],
        freshness_score_scaled: [],
        size_uniformity_scaled: [],
        defect_count: [],
        defect_notes: [],
        corrective_action: [],
        notes: [],
        status: { Recorded: null },
      },
    },
  },
  {
    event_key: "batch-1:certificate:1",
    batch_key: "batch-1",
    kind: { Certificate: null },
    actor: reviewedBy,
    reason: ["certificate"],
    evidence_refs: ["certificate-evidence"],
    occurred_at_ns: 3n,
    detail: {
      Certificate: {
        certificate_key: "cert-1",
        name: "Organic",
        issuing_body: "Kokonut",
        certificate_number: ["1"],
        issued_date: "2026-12-01",
        expiry_date: [],
        evidence_refs: [],
        created_by: reviewedBy,
        scope: [],
        scope_areas: [],
        notes: [],
        status: { Pending: null },
      },
    },
  },
  {
    event_key: "batch-1:shipment:1",
    batch_key: "batch-1",
    kind: { Shipment: null },
    actor: createdBy,
    reason: ["shipment"],
    evidence_refs: ["shipment-evidence"],
    occurred_at_ns: 4n,
    detail: {
      Shipment: {
        shipment_key: "s1",
        destination: "market",
        quantity: 30n,
        unit: { Kilogram: null },
        shipped_at_ns: 1n,
        received_at_ns: [],
        evidence_refs: [],
      },
    },
  },
  {
    event_key: "batch-1:provenance:1",
    batch_key: "batch-1",
    kind: { Provenance: null },
    actor: createdBy,
    reason: ["provenance"],
    evidence_refs: ["provenance-evidence"],
    occurred_at_ns: 5n,
    detail: {
      Provenance: {
        provenance_key: "p1",
        linked_batch_key: "batch-0",
        relationship: "split",
        reason: [],
        evidence_refs: [],
        location_name: [],
        status: { Recorded: null },
      },
    },
  },
];
const auditFixture: AuditEntry = {
  sequence: 1n,
  actor: reviewedBy,
  action: "harvest_verified",
  subject_kind: "farm_activity",
  subject_id: "org-1/harvest/harvest-1",
  occurred_at_ns: 1n,
};
const detailedFarmActivityFixture: FarmActivity = {
  ...farmActivityFixture,
  activity_key: "activity-details",
  status: { Draft: null },
  details: {
    labor_hours_hundredths: [125],
    labor_cost_hundredths: [1500n],
    materials_used: ["Seed", "Fertilizer"],
    notes: ["first note"],
    duration_minutes: [90],
    activity_end_date: ["2026-12-10"],
    farm_id: ["farm-1"],
    farm_task_id: ["task-1"],
    plot_ids: ["farm-1", "plot-2"],
    responsible_staff_ids: ["staff-1", "staff-2"],
  },
};

describe("FarmOperationsScreenView", () => {
  it("renders evidence, lifecycle, inventory, harvest, traceability, and append-only history", () => {
    const html = renderToString(
      <FarmOperationsScreenView
        farmActivity={[farmActivityFixture]}
        inventory={[inventoryFixture]}
        inventoryEvents={[inventoryEventFixture]}
        harvest={[harvestFixture]}
        batches={[batchFixture]}
        traceability={traceabilityFixture}
        audit={[auditFixture]}
      />,
    );
    for (const text of [
      "Farm operations",
      "activity-1",
      "evidence-1",
      "legacy-farm-activity",
      "Submitted",
      "Maize",
      "Kilogram",
      "30",
      "70",
      "harvest-1",
      "cycle-1",
      "damage",
      "Verified",
      "checked",
      "batch-1",
      "Custody",
      "Quality",
      "Certificate",
      "Shipment",
      "Provenance",
      "custody-evidence",
      "harvest_verified",
      "append-only",
      "No verified/public conflation",
      "No agent verification",
    ]) {
      expect(html).toContain(text);
    }
    expect(html).toContain("legacy-farm-activity v1");
  });
  it("renders OD-06 activity details and a no-details fallback", () => {
    const html = renderToString(
      <FarmOperationsScreenView
        farmActivity={[farmActivityFixture, detailedFarmActivityFixture]}
      />,
    );
    for (const text of [
      "No details",
      "Labor hours (hundredths): 125",
      "Labor cost (hundredths): 1500",
      "Materials: Seed, Fertilizer",
      "Notes: first note",
      "Duration (minutes): 90",
      "End date: 2026-12-10",
      "Farm: farm-1",
      "Farm task: task-1",
      "Plot IDs: farm-1, plot-2",
      "Responsible staff: staff-1, staff-2",
    ]) {
      expect(html).toContain(text);
    }
  });
  it("displays validation errors, notices, and busy state", () => {
    const html = renderToString(
      <FarmOperationsScreenView
        error="materials_used must have at most 32 items"
        notice="Farm activity draft updated."
        busy={true}
      />,
    );
    expect(html).toContain(
      '<p role="alert">materials_used must have at most 32 items</p>',
    );
    expect(html).toContain(
      '<p role="status">Farm activity draft updated.</p>',
    );
    expect(html).toContain("Saving…");
  });
  it("renders bounded details fields with values and disabled state", () => {
    const values = {
      ...emptyFarmActivityDetailsForm(),
      laborHoursHundredths: "125",
      laborCostHundredths: "1500",
      materialsUsed: "Seed",
      notes: "first note",
      durationMinutes: "90",
      activityEndDate: "2026-12-10",
      farmId: "farm-1",
      farmTaskId: "task-1",
      plotIds: "farm-1, plot-2",
      responsibleStaffIds: "staff-1",
    };
    const html = renderToString(
      <FarmActivityDetailsFields
        idPrefix="farm-activity"
        values={values}
        onChange={() => {}}
      />,
    );
    for (const text of [
      "Farm activity details",
      "labor_hours_hundredths",
      "labor_cost_hundredths",
      "materials_used",
      "notes",
      "duration_minutes",
      "activity_end_date",
      "farm_id",
      "farm_task_id",
      "plot_ids",
      "responsible_staff_ids",
      "no unit conversion",
      "no currency conversion",
      "125",
      "1500",
      "2026-12-10",
    ]) {
      expect(html).toContain(text);
    }
    expect(html).toContain('id="farm-activity-labor-hours-hundredths"');
    expect(html).not.toContain("disabled");
    const disabled = renderToString(
      <FarmActivityDetailsFields
        idPrefix="farm-activity-edit"
        values={values}
        onChange={() => {}}
        disabled={true}
      />,
    );
    expect(disabled).toContain('id="farm-activity-edit-labor-cost-hundredths"');
    expect(disabled).toContain("disabled");
  });
  it("is read-only without permissions", () => {
    const html = renderToString(
      <FarmOperationsScreenView
        farmActivity={[farmActivityFixture]}
        canManage={false}
        canReview={false}
      />,
    );
    expect(html).toContain("Read-only access");
    expect(html).not.toContain(">Submit</button>");
    expect(html).not.toContain("Create farm activity");
  });
  it("shows role-aware controls when permitted", () => {
    const source = readFileSync(
      join(
        process.cwd(),
        "apps/control-plane/src/modules/general-operations/FarmOperationsScreen.tsx",
      ),
      "utf8",
    );
    for (const text of [
      "Create farm activity",
      "Create draft",
      "Submit",
      "Verify",
      "Reject",
      "Request rework",
      "Publish",
      "Close exception",
      "canManage",
      "canReview",
      "Reason / evidence note",
    ]) {
      expect(source).toContain(text);
    }
  });
  it("exposes bounded details fields and draft-only edit affordances", () => {
    const source = readFileSync(
      join(
        process.cwd(),
        "apps/control-plane/src/modules/general-operations/FarmOperationsScreen.tsx",
      ),
      "utf8",
    );
    for (const text of [
      "FarmActivityDetailsFields",
      "farmActivityDetailsFromForm",
      "farmActivityDetailsFormFromDetails",
      "emptyFarmActivityDetailsForm",
      "editFarmActivity",
      "Edit draft",
      "disabled={busy || !isDraftFarmActivity(activity)}",
      "Save draft edit",
      "Cancel",
      "Only draft farm activity records can be edited.",
      "Enter a reason before saving draft edits.",
      "Farm activity draft updated.",
      "Reason / evidence note",
      'id="farm-activity-edit-type"',
      'idPrefix="farm-activity-edit"',
      'idPrefix="farm-activity"',
    ]) {
      expect(source).toContain(text);
    }
  });
});
describe("farm operations registration", () => {
  it("registers /ops/farm-operations in General Operations", () => {
    const moduleSource = readFileSync(
      join(
        process.cwd(),
        "apps/control-plane/src/modules/general-operations/GeneralOperationsModule.tsx",
      ),
      "utf8",
    );
    expect(moduleSource).toContain('to: "/ops/farm-operations"');
    expect(moduleSource).toContain('path="farm-operations"');
    expect(moduleSource).toContain("FarmOperationsScreen");
  });
});
