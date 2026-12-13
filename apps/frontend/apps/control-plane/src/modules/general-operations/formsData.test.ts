import { readFileSync } from "node:fs";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import type {
  CapitalCapacityAssessmentInput,
  CapitalCapacityRecord,
  CapitalCaptureRiskInput,
  CapitalCaptureRiskRecord,
  CapitalDiversionObservationInput,
  CapitalDiversionRecord,
  CapitalFormDefinition,
  CapitalValuationInput,
  CapitalValuationRecord,
  FormsDomainExportInput,
  FormsDomainExportManifest,
  FormsDomainExportPage,
  FormsExportManifest,
  KokonutFormsActor,
} from "@kokonut/icp-client";

import {
  FormsErrorFailure,
  createCapacityAssessment,
  createCaptureRisk,
  createDiversionObservation,
  createDomainExportManifest,
  createValuation,
  listCapacityAssessments,
  listCapitalForms,
  listCaptureRisks,
  listDiversionObservations,
  listDomainExportManifests,
  listExportManifests,
  transitionValuation,
} from "./formsData";

const forms: CapitalFormDefinition[] = [
  { key: "natural", name: "Natural", sort_order: 1 },
  { key: "social", name: "Social", sort_order: 2 },
];

function valuationRecord(): CapitalValuationRecord {
  return {
    organization_id: "org-1",
    valuation: {
      valuation_key: "valuation-1",
      form: "Natural" as CapitalValuationRecord["valuation"]["form"],
      location_id: "loc-1",
      period_start_ns: 1n,
      period_end_ns: 2n,
      quantity_scaled: 3n,
      unit: "kg",
      total_value: [4n],
      valuation_method: "MarketPrice" as CapitalValuationRecord["valuation"]["valuation_method"],
      source_record: undefined,
      source_version: undefined,
      evidence_refs: [],
      status: "Draft" as CapitalValuationRecord["valuation"]["status"],
      created_by: "owner",
      reviewed_by: undefined,
      review_reason: undefined,
      created_at_ns: 1n,
      updated_at_ns: 1n,
    },
  };
}

function actorWith(overrides: Record<string, unknown>): KokonutFormsActor {
  return overrides as unknown as KokonutFormsActor;
}

describe("Forms data", () => {
  it("loads the canonical Forms dictionary", async () => {
    const actor = actorWith({
      forms_list_capital_forms: async () => forms,
    });
    await expect(listCapitalForms(actor)).resolves.toEqual(forms);
  });

  it("creates a valuation with the supplied idempotency key", async () => {
    const created = valuationRecord();
    let captured: { input: CapitalValuationInput; key: string } | null = null;
    const actor = actorWith({
      forms_create_valuation: async (input: CapitalValuationInput, key: string) => {
        captured = { input, key };
        return { Ok: created };
      },
    });
    const input: CapitalValuationInput = {
      organization_id: "org-1",
      valuation_key: "valuation-1",
      form: "Natural" as CapitalValuationInput["form"],
      location_id: "loc-1",
      period_start_ns: 1n,
      period_end_ns: 2n,
      quantity_scaled: 3n,
      unit: "kg",
      total_value: [4n],
      valuation_method: "MarketPrice" as CapitalValuationInput["valuation_method"],
      evidence_refs: [],
    };

    await expect(createValuation(actor, input, "forms-key-1")).resolves.toEqual(created);
    expect(captured).toEqual({ input, key: "forms-key-1" });
  });

  it("routes lifecycle transitions to the matching canister method", async () => {
    const record = valuationRecord();
    const calls: string[] = [];
    const actor = actorWith({
      forms_verify_valuation: async () => {
        calls.push("verify");
        return { Ok: record };
      },
      forms_reject_valuation: async () => {
        calls.push("reject");
        return { Ok: record };
      },
      forms_rework_valuation: async () => {
        calls.push("rework");
        return { Ok: record };
      },
      forms_publish_valuation: async () => {
        calls.push("publish");
        return { Ok: record };
      },
    });
    const input = {
      organization_id: "org-1",
      location_id: "loc-1",
      valuation_key: "valuation-1",
      reason: "independent review",
    };

    await transitionValuation(actor, "verify", input, "forms-verify-1");
    await transitionValuation(actor, "reject", input, "forms-reject-1");
    await transitionValuation(actor, "rework", input, "forms-rework-1");
    await transitionValuation(actor, "publish", input, "forms-publish-1");

    expect(calls).toEqual(["verify", "reject", "rework", "publish"]);
  });

  it("delegates domain export to the Forms canister", async () => {
    const input: FormsDomainExportInput = {
      manifest_key: "domain-export-1",
      organization_id: "org-1",
      location_id: "loc-1",
      limit: 25,
    };
    const page = {
      manifest: { manifest_key: input.manifest_key },
      payload: "{}",
    } as FormsDomainExportPage;
    let captured: { input: FormsDomainExportInput; key: string } | null = null;
    const actor = actorWith({
      forms_create_domain_export_manifest: async (
        received: FormsDomainExportInput,
        key: string,
      ) => {
        captured = { input: received, key };
        return { Ok: page };
      },
    });

    await expect(
      createDomainExportManifest(actor, input, "domain-export-key-1"),
    ).resolves.toBe(page);
    expect(captured).toEqual({ input, key: "domain-export-key-1" });
  });

  it("lists valuation-only and all-record export manifests", async () => {
    const valuation = { manifest_key: "valuation-export-1" } as FormsExportManifest;
    const domain = { manifest_key: "domain-export-1" } as FormsDomainExportManifest;
    const actor = actorWith({
      forms_list_export_manifests: async () => ({ Ok: [valuation] }),
      forms_list_domain_export_manifests: async () => ({ Ok: [domain] }),
    });

    await expect(
      listExportManifests(actor, "org-1", "loc-1", null, 25),
    ).resolves.toEqual([valuation]);
    await expect(
      listDomainExportManifests(actor, "org-1", "loc-1", null, 25),
    ).resolves.toEqual([domain]);
  });

  it("delegates capacity, diversion, and capture-risk records", async () => {
    const capacity = { organization_id: "org-1" } as CapitalCapacityRecord;
    const diversion = { organization_id: "org-1" } as CapitalDiversionRecord;
    const risk = { organization_id: "org-1" } as CapitalCaptureRiskRecord;
    const calls: string[] = [];
    const actor = actorWith({
      forms_create_capacity_assessment: async () => {
        calls.push("create-capacity");
        return { Ok: capacity };
      },
      forms_list_capacity_assessments: async () => {
        calls.push("list-capacity");
        return { Ok: [capacity] };
      },
      forms_create_diversion_observation: async () => {
        calls.push("create-diversion");
        return { Ok: diversion };
      },
      forms_list_diversion_observations: async () => {
        calls.push("list-diversion");
        return { Ok: [diversion] };
      },
      forms_create_capture_risk: async () => {
        calls.push("create-risk");
        return { Ok: risk };
      },
      forms_list_capture_risks: async () => {
        calls.push("list-risk");
        return { Ok: [risk] };
      },
    });
    const capacityInput = {} as CapitalCapacityAssessmentInput;
    const diversionInput = {} as CapitalDiversionObservationInput;
    const riskInput = {} as CapitalCaptureRiskInput;

    await expect(
      createCapacityAssessment(actor, capacityInput, "forms-capacity-1"),
    ).resolves.toBe(capacity);
    await expect(
      listCapacityAssessments(actor, "org-1", "loc-1", null, 25),
    ).resolves.toEqual([capacity]);
    await expect(
      createDiversionObservation(actor, diversionInput, "forms-diversion-1"),
    ).resolves.toBe(diversion);
    await expect(
      listDiversionObservations(actor, "org-1", "loc-1", null, 25),
    ).resolves.toEqual([diversion]);
    await expect(
      createCaptureRisk(actor, riskInput, "forms-risk-1"),
    ).resolves.toBe(risk);
    await expect(
      listCaptureRisks(actor, "org-1", "loc-1", null, 25),
    ).resolves.toEqual([risk]);
    expect(calls).toEqual([
      "create-capacity",
      "list-capacity",
      "create-diversion",
      "list-diversion",
      "create-risk",
      "list-risk",
    ]);
  });

  it("surfaces canister errors as typed failures", async () => {
    const actor = actorWith({
      forms_create_valuation: async () => ({ Err: { NotFound: null } }),
    });
    await expect(
      createValuation(
        actor,
        {
          organization_id: "org-1",
          valuation_key: "valuation-1",
          form: "Natural" as CapitalValuationInput["form"],
          location_id: "loc-1",
          period_start_ns: 1n,
          period_end_ns: 2n,
          quantity_scaled: 3n,
          unit: "kg",
          total_value: [4n],
          valuation_method: "MarketPrice" as CapitalValuationInput["valuation_method"],
          evidence_refs: [],
        },
        "forms-key-1",
      ),
    ).rejects.toBeInstanceOf(FormsErrorFailure);
  });

  it("registers /ops/forms in General Operations", () => {
    const moduleSource = readFileSync(
      join(process.cwd(), "apps/control-plane/src/modules/general-operations/GeneralOperationsModule.tsx"),
      "utf8",
    );
    expect(moduleSource).toContain('to: "/ops/forms"');
  });
});