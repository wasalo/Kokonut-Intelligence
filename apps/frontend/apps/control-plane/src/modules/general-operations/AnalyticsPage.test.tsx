import { renderToString } from "react-dom/server";
import { describe, expect, it } from "vitest";

import {
  ProjectionKind,
  ProjectionStatus,
  ProjectionVisibility,
  type Projection,
  type PublicProjection,
} from "@kokonut/icp-client";

import {
  AnalyticsRoleSummary,
  ProjectionCardView,
  PublicProjectionCardView,
} from "./AnalyticsPage";

const HASH_A = "a".repeat(64);
const HASH_B = "b".repeat(64);
const creator = "creator-principal";
const reviewer = "reviewer-principal";

function projection(overrides: Partial<Projection> = {}): Projection {
  return {
    projection_key: "projection-1",
    organization_id: "org-1",
    location_id: "location-1",
    kind: ProjectionKind.ImpactSummary,
    visibility: ProjectionVisibility.Private,
    source_digest: HASH_A,
    payload_digest: HASH_B,
    public_summary: undefined,
    public_consent: false,
    status: ProjectionStatus.Draft,
    created_by: creator,
    reviewed_by: undefined,
    review_reason: undefined,
    created_at_ns: 1n,
    updated_at_ns: 2n,
    ...overrides,
  };
}

const publicProjection: PublicProjection = {
  projection_key: "projection-1",
  organization_id: "org-1",
  location_id: "location-1",
  kind: ProjectionKind.ImpactSummary,
  source_digest: HASH_A,
  payload_digest: HASH_B,
  public_summary: "Only the consented public summary.",
  published_at_ns: 2n,
};

const noop = () => {};

describe("analytics workflow rendering", () => {
  it("states owner, member, and read-only boundaries", () => {
    expect(
      renderToString(<AnalyticsRoleSummary canManage={true} canReview={true} />),
    ).toContain("Owner access");
    const member = renderToString(
      <AnalyticsRoleSummary canManage={false} canReview={true} />,
    );
    expect(member).toContain("Member access");
    expect(member).toContain("Create controls are hidden");
    expect(
      renderToString(<AnalyticsRoleSummary canManage={false} canReview={false} />),
    ).toContain("Read-only access");
  });

  it("shows independent verification only to a non-creator", () => {
    const independent = renderToString(
      <ProjectionCardView
        projection={projection()}
        caller={reviewer}
        canManage={false}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(independent).toContain("Verify independently");
    expect(independent).toContain("Reject");

    const selfReview = renderToString(
      <ProjectionCardView
        projection={projection()}
        caller={creator}
        canManage={true}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(selfReview).not.toContain("Verify independently");
    expect(selfReview).toContain("The creator cannot verify");
  });

  it("blocks public publication until consent and summary exist", () => {
    const blocked = renderToString(
      <ProjectionCardView
        projection={projection({
          status: ProjectionStatus.Verified,
          visibility: ProjectionVisibility.Public,
          public_consent: false,
          public_summary: undefined,
        })}
        caller={reviewer}
        canManage={false}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(blocked).toContain("Public publication requires explicit public consent");
    expect(blocked).toContain("disabled");

    const ready = renderToString(
      <ProjectionCardView
        projection={projection({
          status: ProjectionStatus.Verified,
          visibility: ProjectionVisibility.Public,
          public_consent: true,
          public_summary: "Consented summary",
        })}
        caller={reviewer}
        canManage={false}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(ready).toContain("Publish verified projection");
  });

  it("offers published summary retraction only to owners", () => {
    const publishedSummary = projection({
      kind: ProjectionKind.FormsCapitalSummary,
      status: ProjectionStatus.Published,
      visibility: ProjectionVisibility.Public,
      public_consent: true,
      public_summary: "Consented summary",
    });
    const owner = renderToString(
      <ProjectionCardView
        projection={publishedSummary}
        caller={creator}
        canManage={true}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(owner).toContain("Retract published summary");
    expect(owner).toContain("removes it from the public allowlist immediately");

    const member = renderToString(
      <ProjectionCardView
        projection={publishedSummary}
        caller={reviewer}
        canManage={false}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(member).not.toContain("Retract published summary");

    const generic = renderToString(
      <ProjectionCardView
        projection={projection({
          kind: ProjectionKind.ImpactSummary,
          status: ProjectionStatus.Published,
          visibility: ProjectionVisibility.Public,
          public_consent: true,
          public_summary: "Consented summary",
        })}
        caller={creator}
        canManage={true}
        canReview={true}
        pending={false}
        onAction={noop}
      />,
    );
    expect(generic).not.toContain("Retract published summary");
  });

  it("renders only allowlisted public fields", () => {
    const html = renderToString(
      <PublicProjectionCardView projection={publicProjection} />,
    );
    expect(html).toContain("Only the consented public summary.");
    expect(html).toContain(HASH_A);
    expect(html).toContain(HASH_B);
    expect(html).not.toContain("created_by");
    expect(html).not.toContain("reviewed_by");
    expect(html).not.toContain("public_consent");
  });
});
