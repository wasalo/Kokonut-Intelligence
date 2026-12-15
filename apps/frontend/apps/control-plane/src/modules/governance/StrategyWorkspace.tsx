import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import { Actor } from "@icp-sdk/core/agent";

import {
  AdvisoryStatus,
  createKokonutStrategyActor,
  DelphiFacilitatorType,
  DelphiStudyStatus,
  DelphiVariation,
  StrategyObjectiveStatus,
  type KokonutStrategyActor,
  type Location,
  type Membership,
  type MinorityReportRecord,
  type ObjectiveRecord,
  type Organization,
  type RecommendationRecord,
  type StudyRecord,
} from "@kokonut/icp-client";

import { configurationFromEnvironment } from "../auth/SignInPanel";
import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { getMyMembership, isOwner } from "../general-operations/organizationAdminData";
import { listLocations, listOrganizations } from "../general-operations/locationSetupData";
import {
  createMinorityReport,
  createObjective,
  createRecommendation,
  createStudy,
  evidenceReferences,
  listMinorityReports,
  listObjectives,
  listRecommendations,
  listStudies,
  optionalText,
  StrategyErrorFailure,
  strategyIdempotencyKey,
  timestampLabel,
  transitionMinorityReport,
  transitionObjective,
  transitionRecommendation,
  transitionStudy,
  type MinorityAction,
  type ObjectiveAction,
  type RecommendationAction,
  type StrategyAttempt,
} from "./strategyData";

export type StrategyWorkspaceView = "deliberation" | "recommendations" | "objectives";

function errorMessage(error: unknown): string {
  if (error instanceof StrategyErrorFailure) return error.message;
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function samePrincipal(left: string, right: string): boolean {
  return left !== "" && left === right;
}

function reviewAllowed(
  caller: string,
  createdBy: string,
  submittedBy: string | undefined,
): boolean {
  return !samePrincipal(caller, createdBy) && !samePrincipal(caller, submittedBy ?? "");
}

export function StrategyRoleSummary({
  canManage,
  canReview,
}: {
  canManage: boolean;
  canReview: boolean;
}) {
  return (
    <p className="migration-note" role="note">
      {canManage
        ? "Owner access: create and submit records, manage study lifecycle, and review other people's submissions."
        : canReview
          ? "Member access: read strategy records and independently review other people's submissions. Create and submit controls are hidden."
          : "Read-only access: no governance write or review capability is available for this principal."}
      {" "}The canister re-checks current delegation and separation of duties on every
      action; this page is not an authorization boundary.
    </p>
  );
}

function Status({ value }: { value: string }) {
  return <strong>{value}</strong>;
}

function EvidenceList({ references }: { references: string[] }) {
  return references.length === 0 ? (
    <span>none</span>
  ) : (
    <ul>
      {references.map((reference) => (
        <li key={reference}><code>{reference}</code></li>
      ))}
    </ul>
  );
}

export function StudyCardView({
  record,
  canManage,
  selected,
  pending,
  onSelect,
  onTransition,
}: {
  record: StudyRecord;
  canManage: boolean;
  selected: boolean;
  pending: boolean;
  onSelect: () => void;
  onTransition: (action: "open" | "close") => void;
}) {
  const study = record.study;
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{study.title}</h4>
          <p><code>{study.study_key}</code></p>
        </div>
        <Status value={study.status} />
      </header>
      {study.description && <p>{study.description}</p>}
      <dl>
        <div><dt>Variation</dt><dd>{study.variation}</dd></div>
        <div><dt>Facilitator</dt><dd>{study.facilitator_type}</dd></div>
        <div><dt>Created by</dt><dd><code>{study.created_by}</code></dd></div>
        <div><dt>Updated</dt><dd>{timestampLabel(study.updated_at_ns)}</dd></div>
      </dl>
      <div className="farm-activity-form-actions">
        <button type="button" className="secondary-action" onClick={onSelect} disabled={pending}>
          {selected ? "Selected study" : "Open study records"}
        </button>
        {canManage && study.status === DelphiStudyStatus.Draft && (
          <button type="button" className="primary-action" onClick={() => onTransition("open")} disabled={pending}>
            Open study
          </button>
        )}
        {canManage && study.status === DelphiStudyStatus.Open && (
          <button type="button" className="secondary-action" onClick={() => onTransition("close")} disabled={pending}>
            Close study
          </button>
        )}
      </div>
    </article>
  );
}

export function RecommendationCardView({
  record,
  caller,
  canManage,
  canReview,
  pending,
  onAction,
}: {
  record: RecommendationRecord;
  caller: string;
  canManage: boolean;
  canReview: boolean;
  pending: boolean;
  onAction: (action: RecommendationAction) => void;
}) {
  const recommendation = record.recommendation;
  const independent = reviewAllowed(
    caller,
    recommendation.created_by,
    recommendation.submitted_by,
  );
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{recommendation.title}</h4>
          <p><code>{recommendation.recommendation_key}</code> · study <code>{recommendation.study_key}</code></p>
        </div>
        <Status value={recommendation.status} />
      </header>
      <p>{recommendation.summary}</p>
      <dl>
        <div><dt>Created by</dt><dd><code>{recommendation.created_by}</code></dd></div>
        <div><dt>Submitted by</dt><dd><code>{recommendation.submitted_by ?? "not recorded"}</code></dd></div>
        <div><dt>Reviewed by</dt><dd><code>{recommendation.reviewed_by ?? "not recorded"}</code></dd></div>
        <div><dt>Review reason</dt><dd>{recommendation.review_reason ?? "none"}</dd></div>
        <div><dt>Updated</dt><dd>{timestampLabel(recommendation.updated_at_ns)}</dd></div>
      </dl>
      <h5>Evidence references</h5>
      <EvidenceList references={recommendation.evidence_refs} />
      <div className="farm-activity-form-actions">
        {canManage && recommendation.status === AdvisoryStatus.Draft && (
          <button type="button" className="primary-action" onClick={() => onAction("submit")} disabled={pending}>
            Submit draft
          </button>
        )}
        {canReview && recommendation.status === AdvisoryStatus.Submitted && independent && (
          <>
            <button type="button" className="primary-action" onClick={() => onAction("verify")} disabled={pending}>
              Verify independently
            </button>
            <button type="button" className="secondary-action" onClick={() => onAction("reject")} disabled={pending}>
              Reject
            </button>
          </>
        )}
        {canReview && recommendation.status === AdvisoryStatus.Verified &&
          !samePrincipal(caller, recommendation.created_by) && (
            <button type="button" className="primary-action" onClick={() => onAction("publish")} disabled={pending}>
              Publish verified recommendation
            </button>
        )}
        {canReview && recommendation.status === AdvisoryStatus.Rejected && (
          <button type="button" className="secondary-action" onClick={() => onAction("rework")} disabled={pending}>
            Return to draft
          </button>
        )}
      </div>
      {canReview && recommendation.status === AdvisoryStatus.Submitted && !independent && (
        <p className="migration-note" role="note">
          The creator or submitter cannot verify or reject this recommendation.
          Independent human review is required.
        </p>
      )}
    </article>
  );
}

export function MinorityCardView({
  record,
  caller,
  canManage,
  canReview,
  pending,
  onAction,
}: {
  record: MinorityReportRecord;
  caller: string;
  canManage: boolean;
  canReview: boolean;
  pending: boolean;
  onAction: (action: MinorityAction) => void;
}) {
  const report = record.report;
  const independent = !samePrincipal(caller, report.created_by);
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{report.title}</h4>
          <p><code>{report.report_key}</code></p>
        </div>
        <Status value={report.status} />
      </header>
      <p><strong>Position:</strong> {report.position_summary}</p>
      <p><strong>Rationale:</strong> {report.rationale}</p>
      {report.implications && <p><strong>Implications:</strong> {report.implications}</p>}
      <dl>
        <div><dt>Created by</dt><dd><code>{report.created_by}</code></dd></div>
        <div><dt>Verified by</dt><dd><code>{report.verified_by ?? "not recorded"}</code></dd></div>
        <div><dt>Verification notes</dt><dd>{report.verification_notes ?? "none"}</dd></div>
      </dl>
      <h5>Evidence references</h5>
      <EvidenceList references={report.evidence_refs} />
      <div className="farm-activity-form-actions">
        {canManage && report.status === AdvisoryStatus.Draft && (
          <button type="button" className="primary-action" onClick={() => onAction("submit")} disabled={pending}>
            Submit minority report
          </button>
        )}
        {canReview && report.status === AdvisoryStatus.Submitted && independent && (
          <button type="button" className="primary-action" onClick={() => onAction("verify")} disabled={pending}>
            Verify independently
          </button>
        )}
        {canReview && report.status === AdvisoryStatus.Verified && independent && (
          <button type="button" className="primary-action" onClick={() => onAction("publish")} disabled={pending}>
            Publish verified minority report
          </button>
        )}
      </div>
      {canReview && report.status === AdvisoryStatus.Submitted && !independent && (
        <p className="migration-note" role="note">
          The creator cannot verify this minority report.
        </p>
      )}
    </article>
  );
}

export function ObjectiveCardView({
  record,
  caller,
  canManage,
  canReview,
  pending,
  onAction,
}: {
  record: ObjectiveRecord;
  caller: string;
  canManage: boolean;
  canReview: boolean;
  pending: boolean;
  onAction: (action: ObjectiveAction) => void;
}) {
  const objective = record.objective;
  const independent = reviewAllowed(caller, objective.created_by, objective.submitted_by);
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{objective.title}</h4>
          <p><code>{objective.objective_key}</code> · location <code>{record.location_id}</code></p>
        </div>
        <Status value={objective.status} />
      </header>
      {objective.description && <p>{objective.description}</p>}
      <dl>
        <div><dt>Owner role</dt><dd>{objective.owner_role_key ?? "not recorded"}</dd></div>
        <div><dt>Created by</dt><dd><code>{objective.created_by}</code></dd></div>
        <div><dt>Submitted by</dt><dd><code>{objective.submitted_by ?? "not recorded"}</code></dd></div>
        <div><dt>Approved by</dt><dd><code>{objective.approved_by ?? "not recorded"}</code></dd></div>
        <div><dt>Review reason</dt><dd>{objective.review_reason ?? "none"}</dd></div>
      </dl>
      <h5>Evidence references</h5>
      <EvidenceList references={objective.evidence_refs} />
      <div className="farm-activity-form-actions">
        {canManage && objective.status === StrategyObjectiveStatus.Draft && (
          <button type="button" className="primary-action" onClick={() => onAction("submit")} disabled={pending}>
            Submit objective
          </button>
        )}
        {canReview && objective.status === StrategyObjectiveStatus.Submitted && independent && (
          <>
            <button type="button" className="primary-action" onClick={() => onAction("approve")} disabled={pending}>
              Approve independently
            </button>
            <button type="button" className="secondary-action" onClick={() => onAction("reject")} disabled={pending}>
              Reject
            </button>
          </>
        )}
        {canReview && objective.status === StrategyObjectiveStatus.Approved && independent && (
          <button type="button" className="secondary-action" onClick={() => onAction("reject")} disabled={pending}>
            Reject approved objective
          </button>
        )}
        {canManage && objective.status === StrategyObjectiveStatus.Approved && (
          <button type="button" className="primary-action" onClick={() => onAction("activate")} disabled={pending}>
            Activate objective
          </button>
        )}
        {canManage && objective.status === StrategyObjectiveStatus.Active && (
          <button type="button" className="primary-action" onClick={() => onAction("complete")} disabled={pending}>
            Complete objective
          </button>
        )}
      </div>
      {canReview && objective.status === StrategyObjectiveStatus.Submitted && !independent && (
        <p className="migration-note" role="note">
          The creator or submitter cannot approve or reject this objective.
        </p>
      )}
    </article>
  );
}

export function StrategyWorkspace({ view }: { view: StrategyWorkspaceView }) {
  const { actor: coreActor, state } = useIcpSessionContext();
  const signedIn = state.status === "signed-in";
  const caller = state.status === "signed-in" ? state.principal : "";
  const strategyCanisterId = (
    configurationFromEnvironment().strategyCanisterId ?? ""
  ).trim();
  const strategyActor: KokonutStrategyActor | null = useMemo(() => {
    if (!coreActor || strategyCanisterId === "") return null;
    const agent = Actor.agentOf(coreActor);
    if (!agent) return null;
    return createKokonutStrategyActor(strategyCanisterId, { agent });
  }, [coreActor, strategyCanisterId]);

  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [locations, setLocations] = useState<Location[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [locationId, setLocationId] = useState("");
  const [membership, setMembership] = useState<Membership | null>(null);
  const [studies, setStudies] = useState<StudyRecord[]>([]);
  const [selectedStudyKey, setSelectedStudyKey] = useState("");
  const [recommendations, setRecommendations] = useState<RecommendationRecord[]>([]);
  const [minorityReports, setMinorityReports] = useState<MinorityReportRecord[]>([]);
  const [objectives, setObjectives] = useState<ObjectiveRecord[]>([]);
  const [loading, setLoading] = useState(false);
  const [pending, setPending] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [reviewReason, setReviewReason] = useState("");
  const attempts = useRef(new Map<string, StrategyAttempt>());
  const overviewRequest = useRef(0);
  const studyRequest = useRef(0);

  const selectedOrganization = organizations.find(
    (organization) => organization.id === organizationId,
  ) ?? null;
  const organizationOwner =
    selectedOrganization !== null &&
    samePrincipal(selectedOrganization.owner.toText(), caller);
  const membershipOwner = membership !== null && isOwner(membership.role);
  const canManage = signedIn && (organizationOwner || membershipOwner);
  const canReview = signedIn && (canManage || membership !== null);
  const selectedStudy = studies.find(
    (record) => record.study.study_key === selectedStudyKey,
  ) ?? null;

  async function run(
    tag: string,
    action: string,
    scope: string,
    payload: unknown,
    operation: (idempotencyKey: string) => Promise<void>,
  ) {
    if (!strategyActor) return;
    const attemptKey = `${action}:${scope}`;
    const attempt = strategyIdempotencyKey(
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

  async function refreshOverview() {
    const request = ++overviewRequest.current;
    if (!coreActor || !strategyActor || !organizationId || !locationId) {
      setStudies([]);
      setObjectives([]);
      setMembership(null);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const [loadedMembership, loadedStudies, loadedObjectives] = await Promise.all([
        getMyMembership(coreActor, organizationId).catch(() => null),
        listStudies(strategyActor, organizationId, locationId),
        listObjectives(strategyActor, organizationId, locationId),
      ]);
      if (request !== overviewRequest.current) return;
      setMembership(loadedMembership);
      setStudies(loadedStudies);
      setObjectives(loadedObjectives);
      setSelectedStudyKey((current) =>
        loadedStudies.some((record) => record.study.study_key === current)
          ? current
          : loadedStudies[0]?.study.study_key ?? "",
      );
    } catch (caught) {
      if (request !== overviewRequest.current) return;
      setError(errorMessage(caught));
      setStudies([]);
      setObjectives([]);
    } finally {
      if (request === overviewRequest.current) setLoading(false);
    }
  }

  async function refreshStudyDetails(studyKey = selectedStudyKey) {
    const request = ++studyRequest.current;
    if (!strategyActor || !organizationId || !studyKey) {
      setRecommendations([]);
      setMinorityReports([]);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const [loadedRecommendations, loadedMinority] = await Promise.all([
        listRecommendations(strategyActor, organizationId, studyKey),
        listMinorityReports(strategyActor, organizationId, studyKey),
      ]);
      if (request !== studyRequest.current) return;
      setRecommendations(loadedRecommendations);
      setMinorityReports(loadedMinority);
    } catch (caught) {
      if (request !== studyRequest.current) return;
      setError(errorMessage(caught));
      setRecommendations([]);
      setMinorityReports([]);
    } finally {
      if (request === studyRequest.current) setLoading(false);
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
    void refreshOverview();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [coreActor, strategyActor, organizationId, locationId]);

  useEffect(() => {
    void refreshStudyDetails();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [strategyActor, organizationId, selectedStudyKey]);

  async function handleCreateStudy(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!strategyActor || !organizationId || !locationId) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const input = {
      organization_id: organizationId,
      location_id: locationId,
      study_key: String(values.get("studyKey") ?? "").trim(),
      title: String(values.get("title") ?? "").trim(),
      description: optionalText(String(values.get("description") ?? "")),
      variation: String(values.get("variation") ?? DelphiVariation.Classic) as DelphiVariation,
      facilitator_type: String(
        values.get("facilitatorType") ?? DelphiFacilitatorType.Human,
      ) as DelphiFacilitatorType,
    };
    await run("study-create", "study-create", locationId, input, async (key) => {
      await createStudy(strategyActor, input, key);
      await refreshOverview();
      form.reset();
      setNotice("Delphi study created as a draft. Open it before participant work begins.");
    });
  }

  async function handleStudyTransition(record: StudyRecord, action: "open" | "close") {
    if (!strategyActor) return;
    const input = {
      organization_id: record.organization_id,
      study_key: record.study.study_key,
    };
    await run(`study-${action}-${input.study_key}`, `study-${action}`, input.study_key, input, async (key) => {
      await transitionStudy(strategyActor, input, action, key);
      await refreshOverview();
      setNotice(action === "open" ? "Study opened." : "Study closed.");
    });
  }

  async function handleCreateRecommendation(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!strategyActor || !organizationId || !selectedStudy) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const input = {
      organization_id: organizationId,
      study_key: selectedStudy.study.study_key,
      recommendation_key: String(values.get("recommendationKey") ?? "").trim(),
      title: String(values.get("title") ?? "").trim(),
      summary: String(values.get("summary") ?? "").trim(),
      evidence_refs: evidenceReferences(String(values.get("evidence") ?? "")),
    };
    await run(
      "recommendation-create",
      "recommendation-create",
      input.study_key,
      input,
      async (key) => {
        await createRecommendation(strategyActor, input, key);
        await refreshStudyDetails(input.study_key);
        form.reset();
        setNotice("Recommendation draft created. It remains advisory until independently reviewed and published.");
      },
    );
  }

  async function handleRecommendationAction(
    record: RecommendationRecord,
    action: RecommendationAction,
  ) {
    if (!strategyActor) return;
    const recommendation = record.recommendation;
    const keyInput = {
      organization_id: record.organization_id,
      study_key: recommendation.study_key,
      recommendation_key: recommendation.recommendation_key,
    };
    const needsReason = action === "verify" || action === "reject" || action === "rework";
    if (needsReason && reviewReason.trim() === "") {
      setError("Enter a review reason before recording this decision.");
      return;
    }
    const input = needsReason
      ? { ...keyInput, reason: reviewReason.trim() }
      : keyInput;
    await run(
      `recommendation-${action}-${recommendation.recommendation_key}`,
      `recommendation-${action}`,
      recommendation.recommendation_key,
      input,
      async (key) => {
        await transitionRecommendation(strategyActor, input, action, key);
        await refreshStudyDetails(recommendation.study_key);
        setNotice(`Recommendation ${action} recorded.`);
      },
    );
  }

  async function handleCreateMinority(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!strategyActor || !organizationId || !selectedStudy) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const input = {
      organization_id: organizationId,
      study_key: selectedStudy.study.study_key,
      report_key: String(values.get("reportKey") ?? "").trim(),
      title: String(values.get("title") ?? "").trim(),
      position_summary: String(values.get("positionSummary") ?? "").trim(),
      rationale: String(values.get("rationale") ?? "").trim(),
      evidence_refs: evidenceReferences(String(values.get("evidence") ?? "")),
      implications: optionalText(String(values.get("implications") ?? "")),
    };
    await run("minority-create", "minority-create", input.study_key, input, async (key) => {
      await createMinorityReport(strategyActor, input, key);
      await refreshStudyDetails(input.study_key);
      form.reset();
      setNotice("Minority report draft created.");
    });
  }

  async function handleMinorityAction(
    record: MinorityReportRecord,
    action: MinorityAction,
  ) {
    if (!strategyActor) return;
    const report = record.report;
    const keyInput = {
      organization_id: record.organization_id,
      study_key: report.study_key,
      report_key: report.report_key,
    };
    if (action === "verify" && reviewReason.trim() === "") {
      setError("Enter verification notes before verifying this minority report.");
      return;
    }
    const input = action === "verify"
      ? { ...keyInput, notes: reviewReason.trim() }
      : keyInput;
    await run(
      `minority-${action}-${report.report_key}`,
      `minority-${action}`,
      report.report_key,
      input,
      async (key) => {
        await transitionMinorityReport(strategyActor, input, action, key);
        await refreshStudyDetails(report.study_key);
        setNotice(`Minority report ${action} recorded.`);
      },
    );
  }

  async function handleCreateObjective(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!strategyActor || !organizationId || !locationId) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const input = {
      organization_id: organizationId,
      location_id: locationId,
      objective_key: String(values.get("objectiveKey") ?? "").trim(),
      title: String(values.get("title") ?? "").trim(),
      description: optionalText(String(values.get("description") ?? "")),
      owner_role_key: optionalText(String(values.get("ownerRoleKey") ?? "")),
      evidence_refs: evidenceReferences(String(values.get("evidence") ?? "")),
    };
    await run("objective-create", "objective-create", locationId, input, async (key) => {
      await createObjective(strategyActor, input, key);
      await refreshOverview();
      form.reset();
      setNotice("Strategy objective created as a draft.");
    });
  }

  async function handleObjectiveAction(
    record: ObjectiveRecord,
    action: ObjectiveAction,
  ) {
    if (!strategyActor) return;
    const objective = record.objective;
    const keyInput = {
      organization_id: record.organization_id,
      objective_key: objective.objective_key,
    };
    const needsReason = action === "approve" || action === "reject";
    if (needsReason && reviewReason.trim() === "") {
      setError("Enter a review reason before recording this decision.");
      return;
    }
    const input = needsReason
      ? { ...keyInput, reason: reviewReason.trim() }
      : keyInput;
    await run(
      `objective-${action}-${objective.objective_key}`,
      `objective-${action}`,
      objective.objective_key,
      input,
      async (key) => {
        await transitionObjective(strategyActor, input, action, key);
        await refreshOverview();
        setNotice(`Strategy objective ${action} recorded.`);
      },
    );
  }

  if (!signedIn) {
    return (
      <section aria-labelledby="strategy-heading">
        <p className="eyebrow">Governance · ICP strategy</p>
        <h2 id="strategy-heading">Sign in to use strategy records</h2>
        <p className="lead">This workspace uses the same Internet Identity session as the control plane.</p>
        <a className="primary-action" href="/session">Sign in to continue</a>
      </section>
    );
  }

  if (!strategyCanisterId) {
    return (
      <section aria-labelledby="strategy-heading">
        <p className="eyebrow">Governance · ICP strategy</p>
        <h2 id="strategy-heading">Strategy canister not configured</h2>
        <p className="lead">
          Set <code>VITE_KOKONUT_STRATEGY_CANISTER_ID</code> to the deployed
          strategy canister id. No Gateway fallback is used.
        </p>
      </section>
    );
  }

  const heading =
    view === "deliberation"
      ? "Delphi studies and advisory records"
      : view === "recommendations"
        ? "Independent recommendation review"
        : "Strategy objectives";
  const showStudyRecords = view !== "objectives";
  const showRecommendations = view !== "objectives";
  const showMinority = view === "deliberation";
  const showObjectives = view === "objectives";

  return (
    <section aria-labelledby="strategy-heading">
      <p className="eyebrow">Governance · ICP strategy</p>
      <h2 id="strategy-heading">{heading}</h2>
      <p className="lead">
        Core remains the identity and membership authority. This workspace calls
        the strategy canister directly for location-scoped, append-only advisory
        records; it does not call the legacy Gateway or execute a decision.
      </p>
      <StrategyRoleSummary canManage={canManage} canReview={canReview} />

      <div className="farm-activity-form-grid">
        <div className="farm-activity-field">
          <label htmlFor="strategy-organization">Organization</label>
          <select
            id="strategy-organization"
            value={organizationId}
            onChange={(event) => setOrganizationId(event.target.value)}
          >
            {organizations.map((organization) => (
              <option key={organization.id} value={organization.id}>
                {organization.name} · {organization.id}
              </option>
            ))}
          </select>
        </div>
        <div className="farm-activity-field">
          <label htmlFor="strategy-location">Location</label>
          <select
            id="strategy-location"
            value={locationId}
            onChange={(event) => setLocationId(event.target.value)}
          >
            {locations.map((location) => (
              <option key={location.id} value={location.id}>
                {location.name} · {location.id}
              </option>
            ))}
          </select>
        </div>
      </div>

      {error && <p role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}
      {loading && <p role="status">Loading strategy records…</p>}
      {pending && <p role="status">Recording {pending}…</p>}

      {showStudyRecords && (
        <section aria-labelledby="studies-heading">
          <h3 id="studies-heading">Delphi studies</h3>
          {view === "deliberation" && canManage && (
            <form onSubmit={(event) => void handleCreateStudy(event)}>
              <h4>Create a draft study</h4>
              <div className="farm-activity-form-grid">
                <div className="farm-activity-field">
                  <label htmlFor="study-key">Study key</label>
                  <input id="study-key" name="studyKey" required maxLength={120} />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="study-title">Title</label>
                  <input id="study-title" name="title" required maxLength={4096} />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="study-variation">Variation</label>
                  <select id="study-variation" name="variation" defaultValue={DelphiVariation.Classic}>
                    {Object.values(DelphiVariation).map((variation) => (
                      <option key={variation} value={variation}>{variation}</option>
                    ))}
                  </select>
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="study-facilitator">Facilitator</label>
                  <select id="study-facilitator" name="facilitatorType" defaultValue={DelphiFacilitatorType.Human}>
                    {Object.values(DelphiFacilitatorType).map((facilitator) => (
                      <option key={facilitator} value={facilitator}>{facilitator}</option>
                    ))}
                  </select>
                </div>
                <div className="farm-activity-field farm-activity-field-wide">
                  <label htmlFor="study-description">Description (optional)</label>
                  <textarea id="study-description" name="description" maxLength={4096} />
                </div>
              </div>
              <div className="farm-activity-form-actions">
                <button type="submit" className="primary-action" disabled={pending !== ""}>
                  Create study
                </button>
              </div>
            </form>
          )}
          {studies.length === 0 ? (
            <p>No studies exist for this location.</p>
          ) : (
            <div className="farm-activity-list">
              {studies.map((record) => (
                <StudyCardView
                  key={record.study.study_key}
                  record={record}
                  canManage={canManage && view === "deliberation"}
                  selected={record.study.study_key === selectedStudyKey}
                  pending={pending !== ""}
                  onSelect={() => setSelectedStudyKey(record.study.study_key)}
                  onTransition={(action) => void handleStudyTransition(record, action)}
                />
              ))}
            </div>
          )}
        </section>
      )}

      {showRecommendations && (
        <section aria-labelledby="recommendations-heading">
          <h3 id="recommendations-heading">Recommendations</h3>
          {selectedStudy === null ? (
            <p>Select a study to read its recommendations.</p>
          ) : (
            <>
              <p>
                Study <code>{selectedStudy.study.study_key}</code> · {selectedStudy.study.title}
              </p>
              {view === "deliberation" && canManage && (
                <form onSubmit={(event) => void handleCreateRecommendation(event)}>
                  <h4>Create a recommendation draft</h4>
                  <div className="farm-activity-form-grid">
                    <div className="farm-activity-field">
                      <label htmlFor="recommendation-key">Recommendation key</label>
                      <input id="recommendation-key" name="recommendationKey" required maxLength={120} />
                    </div>
                    <div className="farm-activity-field">
                      <label htmlFor="recommendation-title">Title</label>
                      <input id="recommendation-title" name="title" required maxLength={4096} />
                    </div>
                    <div className="farm-activity-field farm-activity-field-wide">
                      <label htmlFor="recommendation-summary">Summary</label>
                      <textarea id="recommendation-summary" name="summary" required maxLength={4096} />
                    </div>
                    <div className="farm-activity-field farm-activity-field-wide">
                      <label htmlFor="recommendation-evidence">Evidence references (comma-separated)</label>
                      <input id="recommendation-evidence" name="evidence" />
                    </div>
                  </div>
                  <div className="farm-activity-form-actions">
                    <button type="submit" className="primary-action" disabled={pending !== ""}>
                      Create recommendation
                    </button>
                  </div>
                </form>
              )}
              <label htmlFor="recommendation-review-reason">
                Review reason or verification notes for the next decision
              </label>
              <textarea
                id="recommendation-review-reason"
                value={reviewReason}
                onChange={(event) => setReviewReason(event.target.value)}
                maxLength={4096}
              />
              {recommendations.length === 0 ? (
                <p>No recommendations exist for this study.</p>
              ) : (
                <div className="farm-activity-list">
                  {recommendations.map((record) => (
                    <RecommendationCardView
                      key={record.recommendation.recommendation_key}
                      record={record}
                      caller={caller}
                      canManage={canManage && view === "deliberation"}
                      canReview={canReview}
                      pending={pending !== ""}
                      onAction={(action) => void handleRecommendationAction(record, action)}
                    />
                  ))}
                </div>
              )}
            </>
          )}
        </section>
      )}

      {showMinority && (
        <section aria-labelledby="minority-heading">
          <h3 id="minority-heading">Minority reports</h3>
          {selectedStudy === null ? (
            <p>Select a study to read its minority reports.</p>
          ) : (
            <>
              {canManage && (
                <form onSubmit={(event) => void handleCreateMinority(event)}>
                  <h4>Create a minority report draft</h4>
                  <div className="farm-activity-form-grid">
                    <div className="farm-activity-field">
                      <label htmlFor="minority-key">Report key</label>
                      <input id="minority-key" name="reportKey" required maxLength={120} />
                    </div>
                    <div className="farm-activity-field">
                      <label htmlFor="minority-title">Title</label>
                      <input id="minority-title" name="title" required maxLength={4096} />
                    </div>
                    <div className="farm-activity-field farm-activity-field-wide">
                      <label htmlFor="minority-position">Position summary</label>
                      <textarea id="minority-position" name="positionSummary" required maxLength={4096} />
                    </div>
                    <div className="farm-activity-field farm-activity-field-wide">
                      <label htmlFor="minority-rationale">Rationale</label>
                      <textarea id="minority-rationale" name="rationale" required maxLength={4096} />
                    </div>
                    <div className="farm-activity-field farm-activity-field-wide">
                      <label htmlFor="minority-implications">Implications (optional)</label>
                      <textarea id="minority-implications" name="implications" maxLength={4096} />
                    </div>
                    <div className="farm-activity-field farm-activity-field-wide">
                      <label htmlFor="minority-evidence">Evidence references (comma-separated)</label>
                      <input id="minority-evidence" name="evidence" />
                    </div>
                  </div>
                  <div className="farm-activity-form-actions">
                    <button type="submit" className="primary-action" disabled={pending !== ""}>
                      Create minority report
                    </button>
                  </div>
                </form>
              )}
              {minorityReports.length === 0 ? (
                <p>No minority reports exist for this study.</p>
              ) : (
                <div className="farm-activity-list">
                  {minorityReports.map((record) => (
                    <MinorityCardView
                      key={record.report.report_key}
                      record={record}
                      caller={caller}
                      canManage={canManage}
                      canReview={canReview}
                      pending={pending !== ""}
                      onAction={(action) => void handleMinorityAction(record, action)}
                    />
                  ))}
                </div>
              )}
            </>
          )}
        </section>
      )}

      {showObjectives && (
        <section aria-labelledby="objectives-heading">
          <h3 id="objectives-heading">Strategy objectives</h3>
          {canManage && (
            <form onSubmit={(event) => void handleCreateObjective(event)}>
              <h4>Create an objective draft</h4>
              <div className="farm-activity-form-grid">
                <div className="farm-activity-field">
                  <label htmlFor="objective-key">Objective key</label>
                  <input id="objective-key" name="objectiveKey" required maxLength={120} />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="objective-title">Title</label>
                  <input id="objective-title" name="title" required maxLength={4096} />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="objective-role">Owner role key (optional)</label>
                  <input id="objective-role" name="ownerRoleKey" maxLength={120} />
                </div>
                <div className="farm-activity-field farm-activity-field-wide">
                  <label htmlFor="objective-description">Description (optional)</label>
                  <textarea id="objective-description" name="description" maxLength={4096} />
                </div>
                <div className="farm-activity-field farm-activity-field-wide">
                  <label htmlFor="objective-evidence">Evidence references (comma-separated)</label>
                  <input id="objective-evidence" name="evidence" />
                </div>
              </div>
              <div className="farm-activity-form-actions">
                <button type="submit" className="primary-action" disabled={pending !== ""}>
                  Create objective
                </button>
              </div>
            </form>
          )}
          {objectives.length === 0 ? (
            <p>No strategy objectives exist for this location.</p>
          ) : (
            <div className="farm-activity-list">
              {objectives.map((record) => (
                <ObjectiveCardView
                  key={record.objective.objective_key}
                  record={record}
                  caller={caller}
                  canManage={canManage}
                  canReview={canReview}
                  pending={pending !== ""}
                  onAction={(action) => void handleObjectiveAction(record, action)}
                />
              ))}
            </div>
          )}
        </section>
      )}
    </section>
  );
}