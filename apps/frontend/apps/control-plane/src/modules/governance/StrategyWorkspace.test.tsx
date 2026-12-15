import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";

import {
  AdvisoryStatus,
  DelphiFacilitatorType,
  DelphiStudyStatus,
  DelphiVariation,
  StrategyObjectiveStatus,
  type MinorityReportRecord,
  type ObjectiveRecord,
  type RecommendationRecord,
  type StudyRecord,
} from "@kokonut/icp-client";

import {
  MinorityCardView,
  ObjectiveCardView,
  RecommendationCardView,
  StrategyRoleSummary,
  StudyCardView,
} from "./StrategyWorkspace";

const caller = "reviewer-principal";
const creator = "creator-principal";
const submitter = "submitter-principal";

const study: StudyRecord = {
  organization_id: "org-1",
  study: {
    study_key: "study-1",
    location_id: "location-1",
    title: "Soil health priorities",
    description: "Advisory study",
    variation: DelphiVariation.Policy,
    facilitator_type: DelphiFacilitatorType.Hybrid,
    status: DelphiStudyStatus.Draft,
    created_by: creator,
    opened_at_ns: undefined,
    closed_at_ns: undefined,
    created_at_ns: 1n,
    updated_at_ns: 1n,
  },
};

function recommendation(status: AdvisoryStatus): RecommendationRecord {
  return {
    organization_id: "org-1",
    recommendation: {
      study_key: "study-1",
      recommendation_key: "recommendation-1",
      title: "Increase cover crops",
      summary: "Plant cover crops on the demonstration plots.",
      evidence_refs: ["evidence-1"],
      status,
      created_by: creator,
      submitted_by: submitter,
      reviewed_by: status === AdvisoryStatus.Verified ? caller : undefined,
      review_reason: status === AdvisoryStatus.Verified ? "Evidence reviewed" : undefined,
      created_at_ns: 1n,
      updated_at_ns: 2n,
    },
  };
}

function minority(status: AdvisoryStatus): MinorityReportRecord {
  return {
    organization_id: "org-1",
    report: {
      study_key: "study-1",
      report_key: "minority-1",
      title: "Preserve the minority position",
      position_summary: "A slower transition may reduce risk.",
      rationale: "Evidence is still incomplete.",
      evidence_refs: ["evidence-2"],
      implications: "Review again after the next harvest.",
      status,
      created_by: creator,
      submitted_at_ns: 2n,
      verified_by: status === AdvisoryStatus.Verified ? caller : undefined,
      verified_at_ns: status === AdvisoryStatus.Verified ? 3n : undefined,
      verification_notes: status === AdvisoryStatus.Verified ? "Checked" : undefined,
      created_at_ns: 1n,
      updated_at_ns: 2n,
    },
  };
}

function objective(status: StrategyObjectiveStatus): ObjectiveRecord {
  return {
    organization_id: "org-1",
    location_id: "location-1",
    objective: {
      objective_key: "objective-1",
      title: "Improve soil health",
      description: "Track the advisory objective.",
      owner_role_key: "steward",
      evidence_refs: ["evidence-3"],
      status,
      created_by: creator,
      submitted_by: submitter,
      approved_by: status === StrategyObjectiveStatus.Approved ? caller : undefined,
      reviewed_by: status === StrategyObjectiveStatus.Approved ? caller : undefined,
      review_reason: status === StrategyObjectiveStatus.Approved ? "Approved" : undefined,
      created_at_ns: 1n,
      updated_at_ns: 2n,
    },
  };
}

const noop = () => {};

describe("strategy workflow rendering", () => {
  it("states owner, member, and read-only role boundaries", () => {
    expect(
      renderToString(<StrategyRoleSummary canManage={true} canReview={true} />),
    ).toContain("Owner access");
    const member = renderToString(
      <StrategyRoleSummary canManage={false} canReview={true} />,
    );
    expect(member).toContain("Member access");
    expect(member).toContain("Create and submit controls are hidden");
    const readOnly = renderToString(
      <StrategyRoleSummary canManage={false} canReview={false} />,
    );
    expect(readOnly).toContain("Read-only access");
  });

  it("renders study metadata and owner lifecycle controls", () => {
    const html = renderToString(
      <StudyCardView
        record={study}
        canManage={true}
        selected={false}
        pending={false}
        onSelect={noop}
        onTransition={noop}
      />,
    );
    for (const text of [
      "Soil health priorities",
      "study-1",
      "Policy",
      "Hybrid",
      "Open study",
      "Open study records",
    ]) {
      expect(html).toContain(text);
    }
  });

  it("shows submit only to a manager while the recommendation is draft", () => {
    const manager = renderToString(
      <RecommendationCardView
        record={recommendation(AdvisoryStatus.Draft)}
        caller={creator}
        canManage={true}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(manager).toContain("Submit draft");
    const member = renderToString(
      <RecommendationCardView
        record={recommendation(AdvisoryStatus.Draft)}
        caller={caller}
        canManage={false}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(member).not.toContain("Submit draft");
  });

  it("enforces independent recommendation review in the rendered controls", () => {
    const independent = renderToString(
      <RecommendationCardView
        record={recommendation(AdvisoryStatus.Submitted)}
        caller={caller}
        canManage={false}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(independent).toContain("Verify independently");
    expect(independent).toContain("Reject");

    const selfReview = renderToString(
      <RecommendationCardView
        record={recommendation(AdvisoryStatus.Submitted)}
        caller={submitter}
        canManage={false}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(selfReview).not.toContain("Verify independently");
    expect(selfReview).toContain("cannot verify or reject");
  });

  it("publishes only verified recommendations and keeps minority dissent visible", () => {
    const published = renderToString(
      <RecommendationCardView
        record={recommendation(AdvisoryStatus.Verified)}
        caller={caller}
        canManage={false}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(published).toContain("Publish verified recommendation");

    const minorityHtml = renderToString(
      <MinorityCardView
        record={minority(AdvisoryStatus.Submitted)}
        caller={caller}
        canManage={false}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    for (const text of [
      "Preserve the minority position",
      "A slower transition may reduce risk.",
      "Evidence is still incomplete.",
      "Verify independently",
    ]) {
      expect(minorityHtml).toContain(text);
    }
  });

  it("renders objective approval and later lifecycle controls", () => {
    const submitted = renderToString(
      <ObjectiveCardView
        record={objective(StrategyObjectiveStatus.Submitted)}
        caller={caller}
        canManage={false}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(submitted).toContain("Approve independently");

    const approved = renderToString(
      <ObjectiveCardView
        record={objective(StrategyObjectiveStatus.Approved)}
        caller={caller}
        canManage={true}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(approved).toContain("Activate objective");

    const active = renderToString(
      <ObjectiveCardView
        record={objective(StrategyObjectiveStatus.Active)}
        caller={caller}
        canManage={true}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(active).toContain("Complete objective");
  });
});