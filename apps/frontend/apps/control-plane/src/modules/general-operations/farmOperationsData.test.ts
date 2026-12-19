import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type {
  FarmActivity,
  FarmActivityDetails,
  KokonutCoreActor,
} from "@kokonut/icp-client";

import {
  createFarmActivity,
  editFarmActivity,
  emptyFarmActivityDetails,
  emptyFarmActivityDetailsForm,
  farmActivityDetailsFormFromDetails,
  farmActivityDetailsFromForm,
  isDraftFarmActivity,
  type FarmActivityDetailsForm,
  type FarmActivityEditFields,
} from "./farmOperationsData";
import { CoreErrorFailure } from "./locationSetupData";

const creator = Principal.fromUint8Array(new Uint8Array([1, 2, 3, 4]));

function detailsForm(
  overrides: Partial<FarmActivityDetailsForm> = {},
): FarmActivityDetailsForm {
  return { ...emptyFarmActivityDetailsForm(), ...overrides };
}

function farmActivity(
  status: FarmActivity["status"],
  details: FarmActivityDetails = emptyFarmActivityDetails(),
): FarmActivity {
  return {
    organization_id: "org-1",
    activity_key: "activity-1",
    location_id: "loc-1",
    plot_id: [],
    crop_cycle_id: [],
    activity_type: { Irrigation: null },
    activity_date: "2026-12-09",
    description: ["Adelphi irrigation"],
    evidence_refs: ["evidence-1"],
    source_record: [],
    source_version: [],
    details,
    status,
    created_by: creator,
    submitted_by: [],
    reviewed_by: [],
    review_reason: [],
    created_at_ns: 1n,
    updated_at_ns: 2n,
  };
}

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

describe("farm activity details form", () => {
  it("builds confirmed OD-06 details with integer hundredths and no unit conversion", () => {
    const details = farmActivityDetailsFromForm(
      detailsForm({
        laborHoursHundredths: " 125 ",
        laborCostHundredths: " 1500 ",
        materialsUsed: " Seed, Fertilizer , ",
        notes: " first note ",
        durationMinutes: "90",
        activityEndDate: "2026-12-10",
        farmId: " farm-1 ",
        farmTaskId: " task-1 ",
        plotIds: " farm-1, plot-2 ",
        responsibleStaffIds: " staff-1, staff-2 ",
      }),
      "2026-12-09",
    );
    expect(details).toEqual({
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
    });
  });

  it("keeps blank optional fields empty and preserves max u64 hundredths", () => {
    expect(
      farmActivityDetailsFromForm(emptyFarmActivityDetailsForm(), "2026-12-09"),
    ).toEqual(emptyFarmActivityDetails());
    expect(
      farmActivityDetailsFromForm(
        detailsForm({ laborCostHundredths: "18446744073709551615" }),
        "2026-12-09",
      ).labor_cost_hundredths,
    ).toEqual([18446744073709551615n]);
  });

  it("round-trips existing details into editable form values", () => {
    const details: FarmActivityDetails = {
      ...emptyFarmActivityDetails(),
      labor_hours_hundredths: [125],
      labor_cost_hundredths: [1500n],
      materials_used: ["Seed", "Fertilizer"],
      notes: ["first note"],
      duration_minutes: [90],
      activity_end_date: ["2026-12-10"],
      farm_id: ["farm-1"],
      farm_task_id: ["task-1"],
      plot_ids: ["farm-1", "plot-2"],
      responsible_staff_ids: ["staff-1"],
    };
    expect(farmActivityDetailsFormFromDetails(details)).toEqual({
      laborHoursHundredths: "125",
      laborCostHundredths: "1500",
      materialsUsed: "Seed, Fertilizer",
      notes: "first note",
      durationMinutes: "90",
      activityEndDate: "2026-12-10",
      farmId: "farm-1",
      farmTaskId: "task-1",
      plotIds: "farm-1, plot-2",
      responsibleStaffIds: "staff-1",
    });
    expect(farmActivityDetailsFormFromDetails(emptyFarmActivityDetails())).toEqual(
      emptyFarmActivityDetailsForm(),
    );
  });

  it("rejects non-integer, negative, or out-of-range hundredths and minutes", () => {
    for (const [value, message] of [
      ["1.25", "labor_hours_hundredths must be a non-negative whole number."],
      ["-1", "labor_hours_hundredths must be a non-negative whole number."],
      ["4294967296", "labor_hours_hundredths must be at most 4294967295."],
    ] as const) {
      expect(() =>
        farmActivityDetailsFromForm(
          detailsForm({ laborHoursHundredths: value }),
          "2026-12-09",
        ),
      ).toThrow(message);
    }
    for (const [value, message] of [
      ["1.5", "labor_cost_hundredths must be a non-negative whole number."],
      [
        "18446744073709551616",
        "labor_cost_hundredths must be at most 18446744073709551615.",
      ],
    ] as const) {
      expect(() =>
        farmActivityDetailsFromForm(
          detailsForm({ laborCostHundredths: value }),
          "2026-12-09",
        ),
      ).toThrow(message);
    }
    for (const [value, message] of [
      ["1.5", "duration_minutes must be a non-negative whole number."],
      ["-5", "duration_minutes must be a non-negative whole number."],
      ["4294967296", "duration_minutes must be at most 4294967295."],
    ] as const) {
      expect(() =>
        farmActivityDetailsFromForm(
          detailsForm({ durationMinutes: value }),
          "2026-12-09",
        ),
      ).toThrow(message);
    }
  });

  it("validates activity end date shape and order", () => {
    expect(() =>
      farmActivityDetailsFromForm(
        detailsForm({ activityEndDate: "10/12/2026" }),
        "2026-12-09",
      ),
    ).toThrow("activity_end_date must be YYYY-MM-DD");
    expect(() =>
      farmActivityDetailsFromForm(
        detailsForm({ activityEndDate: "2026-12-08" }),
        "2026-12-09",
      ),
    ).toThrow("activity_end_date must not precede activity_date");
    expect(
      farmActivityDetailsFromForm(
        detailsForm({ activityEndDate: "2026-12-09" }),
        "2026-12-09",
      ).activity_end_date,
    ).toEqual(["2026-12-09"]);
  });

  it("enforces 32-item and UTF-8 byte bounds for materials, notes, and IDs", () => {
    const many = Array.from(
      { length: 33 },
      (_, index) => `item-${index}`,
    ).join(", ");
    expect(() =>
      farmActivityDetailsFromForm(
        detailsForm({ materialsUsed: many }),
        "2026-12-09",
      ),
    ).toThrow("materials_used must have at most 32 items");
    expect(() =>
      farmActivityDetailsFromForm(detailsForm({ plotIds: many }), "2026-12-09"),
    ).toThrow("plot_ids must have at most 32 items");
    expect(() =>
      farmActivityDetailsFromForm(
        detailsForm({ responsibleStaffIds: many }),
        "2026-12-09",
      ),
    ).toThrow("responsible_staff_ids must have at most 32 items");
    expect(() =>
      farmActivityDetailsFromForm(
        detailsForm({ materialsUsed: "x".repeat(4097) }),
        "2026-12-09",
      ),
    ).toThrow("materials_used must be at most 4096 bytes");
    expect(() =>
      farmActivityDetailsFromForm(
        detailsForm({ notes: "x".repeat(4097) }),
        "2026-12-09",
      ),
    ).toThrow("notes must be at most 4096 bytes");
    expect(() =>
      farmActivityDetailsFromForm(
        detailsForm({ farmId: "é".repeat(61) }),
        "2026-12-09",
      ),
    ).toThrow("farm_id must be at most 120 bytes");
    expect(() =>
      farmActivityDetailsFromForm(
        detailsForm({ farmTaskId: "x".repeat(121) }),
        "2026-12-09",
      ),
    ).toThrow("farm_task_id must be at most 120 bytes");
    expect(() =>
      farmActivityDetailsFromForm(
        detailsForm({ plotIds: "x".repeat(121) }),
        "2026-12-09",
      ),
    ).toThrow("plot_ids must be at most 120 bytes");
    expect(() =>
      farmActivityDetailsFromForm(
        detailsForm({ responsibleStaffIds: "x".repeat(121) }),
        "2026-12-09",
      ),
    ).toThrow("responsible_staff_ids must be at most 120 bytes");
    expect(
      farmActivityDetailsFromForm(
        detailsForm({
          materialsUsed: "x".repeat(4096),
          notes: "y".repeat(4096),
          farmId: "z".repeat(120),
        }),
        "2026-12-09",
      ),
    ).toMatchObject({
      materials_used: ["x".repeat(4096)],
      notes: ["y".repeat(4096)],
      farm_id: ["z".repeat(120)],
    });
  });
});

describe("farm activity data operations", () => {
  it("sends details on create with trimmed core fields and the supplied key", async () => {
    const created = farmActivity({ Draft: null });
    const details = farmActivityDetailsFromForm(
      detailsForm({
        laborHoursHundredths: "125",
        laborCostHundredths: "1500",
        materialsUsed: "Seed",
        notes: "first note",
        durationMinutes: "90",
        activityEndDate: "2026-12-10",
        farmId: "farm-1",
        farmTaskId: "task-1",
        plotIds: "farm-1",
        responsibleStaffIds: "staff-1",
      }),
      "2026-12-09",
    );
    let captured: { input: unknown; key: string } | null = null;
    const actor = actorWith({
      create_farm_activity: async (input: unknown, key: string) => {
        captured = { input, key };
        return { Ok: created };
      },
    });

    await expect(
      createFarmActivity(
        actor,
        "org-1",
        "loc-1",
        " activity-1 ",
        { Irrigation: null },
        "2026-12-09",
        " Adelphi irrigation ",
        [" evidence-1 ", "", "evidence-2"],
        "create-key-1",
        details,
      ),
    ).resolves.toEqual(created);

    expect(captured).toEqual({
      input: {
        organization_id: "org-1",
        activity_key: "activity-1",
        location_id: "loc-1",
        plot_id: [],
        crop_cycle_id: [],
        activity_type: { Irrigation: null },
        activity_date: "2026-12-09",
        description: ["Adelphi irrigation"],
        evidence_refs: ["evidence-1", "evidence-2"],
        source_record: [],
        source_version: [],
        details,
      },
      key: "create-key-1",
    });
  });

  it("defaults create details to the empty snapshot and surfaces canister errors", async () => {
    let capturedInput: { details: FarmActivityDetails } | null = null;
    const actor = actorWith({
      create_farm_activity: async (input: { details: FarmActivityDetails }) => {
        capturedInput = input;
        return { Ok: farmActivity({ Draft: null }) };
      },
    });
    await createFarmActivity(
      actor,
      "org-1",
      "loc-1",
      "activity-1",
      { Irrigation: null },
      "2026-12-09",
      "",
      [],
      "create-key-2",
    );
    expect(capturedInput).not.toBeNull();
    expect(capturedInput!.details).toEqual(emptyFarmActivityDetails());

    const failing = actorWith({
      create_farm_activity: async () => ({
        Err: {
          InvalidInput: "activity_end_date must not precede activity_date",
        },
      }),
    });
    await expect(
      createFarmActivity(
        failing,
        "org-1",
        "loc-1",
        "activity-1",
        { Irrigation: null },
        "2026-12-09",
        "",
        [],
        "create-key-3",
      ),
    ).rejects.toBeInstanceOf(CoreErrorFailure);
    await expect(
      createFarmActivity(
        failing,
        "org-1",
        "loc-1",
        "activity-1",
        { Irrigation: null },
        "2026-12-09",
        "",
        [],
        "create-key-4",
      ),
    ).rejects.toThrow("activity_end_date must not precede activity_date");
  });

  it("sends draft edit fields, details snapshot, reason, and key through edit_farm_activity", async () => {
    const edited = farmActivity({ Draft: null });
    const details: FarmActivityDetails = {
      ...emptyFarmActivityDetails(),
      labor_hours_hundredths: [125],
      notes: ["updated note"],
    };
    let captured: unknown[] | null = null;
    const actor = actorWith({
      edit_farm_activity: async (...args: unknown[]) => {
        captured = args;
        return { Ok: edited };
      },
    });
    const input: FarmActivityEditFields = {
      plotId: "plot-1",
      cropCycleId: null,
      activityType: { Harvesting: null },
      activityDate: "2026-12-10",
      description: "updated description",
      evidenceRefs: ["evidence-1", "evidence-2"],
    };

    await expect(
      editFarmActivity(
        actor,
        "org-1",
        "activity-1",
        input,
        details,
        "update details",
        "edit-key-1",
      ),
    ).resolves.toEqual(edited);

    expect(captured).toEqual([
      "org-1",
      "activity-1",
      ["plot-1"],
      [],
      { Harvesting: null },
      "2026-12-10",
      ["updated description"],
      ["evidence-1", "evidence-2"],
      [details],
      "update details",
      "edit-key-1",
    ]);
  });

  it("omits details when null and surfaces edit validation errors", async () => {
    let captured: unknown[] | null = null;
    const actor = actorWith({
      edit_farm_activity: async (...args: unknown[]) => {
        captured = args;
        return { Ok: farmActivity({ Draft: null }) };
      },
    });
    const input: FarmActivityEditFields = {
      plotId: null,
      cropCycleId: "cycle-1",
      activityType: { Irrigation: null },
      activityDate: "2026-12-09",
      description: null,
      evidenceRefs: [],
    };
    await editFarmActivity(
      actor,
      "org-1",
      "activity-1",
      input,
      null,
      "keep details",
      "edit-key-2",
    );
    expect(captured).toEqual([
      "org-1",
      "activity-1",
      [],
      ["cycle-1"],
      { Irrigation: null },
      "2026-12-09",
      [],
      [],
      [],
      "keep details",
      "edit-key-2",
    ]);

    const failing = actorWith({
      edit_farm_activity: async () => ({
        Err: { InvalidInput: "draft edit must change at least one field" },
      }),
    });
    await expect(
      editFarmActivity(
        failing,
        "org-1",
        "activity-1",
        input,
        null,
        "reason",
        "edit-key-3",
      ),
    ).rejects.toThrow("draft edit must change at least one field");
  });

  it("identifies draft farm activity records for edit affordances", () => {
    expect(isDraftFarmActivity(farmActivity({ Draft: null }))).toBe(true);
    expect(isDraftFarmActivity(farmActivity({ Submitted: null }))).toBe(false);
    expect(isDraftFarmActivity(farmActivity({ Rejected: null }))).toBe(false);
  });
});
