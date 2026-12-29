import { useEffect, useMemo, useRef, useState, type FormEvent } from "react";
import { Actor, HttpAgent } from "@icp-sdk/core/agent";

import {
  createKokonutAnalyticsActor,
  ExportFormat,
  ProjectionKind,
  ProjectionStatus,
  ProjectionVisibility,
  resolveIcpCanisterHost,
  shouldFetchRootKey,
  type ExportManifest,
  type KokonutAnalyticsActor,
  type Location,
  type Membership,
  type Organization,
  type Projection,
  type PublicProjection,
  type ReconciliationResult,
  type ReportSnapshot,
} from "@kokonut/icp-client";

import { configurationFromEnvironment } from "../auth/SignInPanel";
import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import { getMyMembership, isOwner } from "./organizationAdminData";
import { listLocations, listOrganizations } from "./locationSetupData";
import {
  AnalyticsErrorFailure,
  analyticsIdempotencyKey,
  createExportManifest,
  createProjection,
  createSnapshot,
  digestInput,
  isDigest,
  isSummaryProjectionKind,
  listExportManifests,
  listProjections,
  listSnapshots,
  publicProjection,
  reconcile,
  sourceDigestLines,
  transitionProjection,
  type AnalyticsAttempt,
  type ProjectionAction,
} from "./analyticsData";

function errorMessage(error: unknown): string {
  if (error instanceof AnalyticsErrorFailure) return error.message;
  return error instanceof Error ? error.message : "The request could not be completed.";
}

function timestamp(value: bigint): string {
  const milliseconds = Number(value / 1_000_000n);
  if (!Number.isFinite(milliseconds) || milliseconds <= 0) return "not recorded";
  return new Date(milliseconds).toISOString();
}

export function AnalyticsRoleSummary({
  canManage,
  canReview,
}: {
  canManage: boolean;
  canReview: boolean;
}) {
  return (
    <p className="migration-note" role="note">
      {canManage
        ? "Owner access: create projections, snapshots, and export manifests; review other people's projections."
        : canReview
          ? "Member access: read projections and independently review other people's submissions. Create controls are hidden."
          : "Read-only access: no governance write or review capability is available for this principal."}
      {" "}The canister re-checks current delegation, consent, and
      creator/reviewer separation. Public output is only the allowlisted query.
    </p>
  );
}

export function ProjectionCardView({
  projection,
  caller,
  canManage,
  canReview,
  pending,
  onAction,
}: {
  projection: Projection;
  caller: string;
  canManage: boolean;
  canReview: boolean;
  pending: boolean;
  onAction: (action: ProjectionAction) => void;
}) {
  const independent = projection.created_by !== caller;
  const publicReady =
    projection.visibility === ProjectionVisibility.Public &&
    projection.public_consent &&
    (projection.public_summary ?? "").trim() !== "";
  return (
    <article className="farm-activity-card">
      <header>
        <div>
          <h4>{projection.projection_key}</h4>
          <p>{projection.kind} · {projection.visibility}</p>
        </div>
        <strong>{projection.status}</strong>
      </header>
      <dl>
        <div><dt>Source digest</dt><dd><code>{projection.source_digest}</code></dd></div>
        <div><dt>Payload digest</dt><dd><code>{projection.payload_digest}</code></dd></div>
        <div><dt>Public consent</dt><dd>{projection.public_consent ? "yes" : "no"}</dd></div>
        <div><dt>Public summary</dt><dd>{projection.public_summary ?? "none"}</dd></div>
        <div><dt>Created by</dt><dd><code>{projection.created_by}</code></dd></div>
        <div><dt>Reviewed by</dt><dd><code>{projection.reviewed_by ?? "not recorded"}</code></dd></div>
        <div><dt>Review reason</dt><dd>{projection.review_reason ?? "none"}</dd></div>
        <div><dt>Updated</dt><dd>{timestamp(projection.updated_at_ns)}</dd></div>
      </dl>
      <div className="farm-activity-form-actions">
        {canReview && projection.status === ProjectionStatus.Draft && independent && (
          <button type="button" className="primary-action" onClick={() => onAction("verify")} disabled={pending}>
            Verify independently
          </button>
        )}
        {canReview &&
          (projection.status === ProjectionStatus.Draft ||
            projection.status === ProjectionStatus.Verified) && independent && (
            <button type="button" className="secondary-action" onClick={() => onAction("reject")} disabled={pending}>
              Reject
            </button>
        )}
        {canReview && projection.status === ProjectionStatus.Verified && independent && (
          <button
            type="button"
            className="primary-action"
            onClick={() => onAction("publish")}
            disabled={pending || (projection.visibility === ProjectionVisibility.Public && !publicReady)}
          >
            Publish verified projection
          </button>
        )}
        {canManage &&
          projection.status === ProjectionStatus.Published &&
          isSummaryProjectionKind(projection.kind) && (
            <button
              type="button"
              className="secondary-action"
              onClick={() => onAction("retract")}
              disabled={pending}
            >
              Retract published summary
            </button>
          )}
      </div>
      {canReview && !independent && projection.status !== ProjectionStatus.Published && (
        <p className="migration-note" role="note">
          The creator cannot verify, reject, or publish this projection.
        </p>
      )}
      {projection.visibility === ProjectionVisibility.Public && !publicReady && (
        <p className="migration-note" role="note">
          Public publication requires explicit public consent and a non-empty
          public summary. Private and partner projections never use the public
          allowlist.
        </p>
      )}
      {projection.status === ProjectionStatus.Published && publicReady && (
        <p className="migration-note" role="status">
          Published. The public query returns only the allowlisted projection
          fields, not this private record.
        </p>
      )}
      {canManage &&
        projection.status === ProjectionStatus.Published &&
        isSummaryProjectionKind(projection.kind) && (
          <p className="migration-note" role="note">
            The owner can retract a published summary with a recorded reason.
            Retraction marks it rejected and removes it from the public
            allowlist immediately; no record is deleted.
          </p>
        )}
    </article>
  );
}

export function PublicProjectionCardView({
  projection,
}: {
  projection: PublicProjection;
}) {
  return (
    <article className="farm-activity-card">
      <h4>{projection.projection_key}</h4>
      <p>{projection.public_summary}</p>
      <dl>
        <div><dt>Organization</dt><dd><code>{projection.organization_id}</code></dd></div>
        <div><dt>Location</dt><dd><code>{projection.location_id ?? "none"}</code></dd></div>
        <div><dt>Kind</dt><dd>{projection.kind}</dd></div>
        <div><dt>Source digest</dt><dd><code>{projection.source_digest}</code></dd></div>
        <div><dt>Payload digest</dt><dd><code>{projection.payload_digest}</code></dd></div>
        <div><dt>Published</dt><dd>{timestamp(projection.published_at_ns)}</dd></div>
      </dl>
    </article>
  );
}

export function AnalyticsPage() {
  const { actor: coreActor, state } = useIcpSessionContext();
  const signedIn = state.status === "signed-in";
  const caller = state.status === "signed-in" ? state.principal : "";
  const config = configurationFromEnvironment();
  const analyticsCanisterId = (config.analyticsCanisterId ?? "").trim();
  const host = useMemo(() => {
    try {
      return resolveIcpCanisterHost(config.host);
    } catch {
      return undefined;
    }
  }, [config.host]);
  const analyticsActor: KokonutAnalyticsActor | null = useMemo(() => {
    if (!coreActor || analyticsCanisterId === "") return null;
    const agent = Actor.agentOf(coreActor);
    if (!agent) return null;
    return createKokonutAnalyticsActor(analyticsCanisterId, { agent });
  }, [coreActor, analyticsCanisterId]);
  const [anonymousActor, setAnonymousActor] =
    useState<KokonutAnalyticsActor | null>(null);
  useEffect(() => {
    let active = true;
    if (analyticsCanisterId === "") {
      setAnonymousActor(null);
      return () => {
        active = false;
      };
    }
    void (async () => {
      try {
        const agentOptions = host === undefined ? {} : { host };
        const agent = await HttpAgent.create(agentOptions);
        if (shouldFetchRootKey(host)) await agent.fetchRootKey();
        if (active) {
          setAnonymousActor(
            createKokonutAnalyticsActor(analyticsCanisterId, { agent }),
          );
        }
      } catch {
        if (active) setAnonymousActor(null);
      }
    })();
    return () => {
      active = false;
    };
  }, [analyticsCanisterId, host]);
  const publicActor = analyticsActor ?? anonymousActor;

  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [locations, setLocations] = useState<Location[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [locationId, setLocationId] = useState("");
  const [membership, setMembership] = useState<Membership | null>(null);
  const [projections, setProjections] = useState<Projection[]>([]);
  const [selectedProjectionKey, setSelectedProjectionKey] = useState("");
  const [snapshots, setSnapshots] = useState<ReportSnapshot[]>([]);
  const [exports, setExports] = useState<ExportManifest[]>([]);
  const [loading, setLoading] = useState(false);
  const [pending, setPending] = useState("");
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [reviewReason, setReviewReason] = useState("");
  const [publicOrg, setPublicOrg] = useState("");
  const [publicKey, setPublicKey] = useState("");
  const [publicResult, setPublicResult] = useState<PublicProjection | null | undefined>(undefined);
  const [reconciliation, setReconciliation] = useState<ReconciliationResult | null>(null);
  const [reconcileSource, setReconcileSource] = useState("");
  const attempts = useRef(new Map<string, AnalyticsAttempt>());
  const overviewRequest = useRef(0);
  const detailRequest = useRef(0);

  const selectedProjection = projections.find(
    (projection) => projection.projection_key === selectedProjectionKey,
  ) ?? null;
  const selectedOrganization = organizations.find(
    (organization) => organization.id === organizationId,
  );
  const organizationOwner =
    selectedOrganization !== undefined &&
    selectedOrganization.owner.toText() === caller;
  const canManage =
    signedIn && (organizationOwner || (membership !== null && isOwner(membership.role)));
  const canReview = signedIn && (canManage || membership !== null);

  async function run(
    tag: string,
    action: string,
    scope: string,
    payload: unknown,
    operation: (idempotencyKey: string) => Promise<void>,
  ) {
    if (!analyticsActor) return;
    const attemptKey = `${action}:${scope}`;
    const attempt = analyticsIdempotencyKey(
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
    if (!coreActor || !analyticsActor || !organizationId || !locationId) {
      setProjections([]);
      setMembership(null);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const [loadedMembership, loadedProjections] = await Promise.all([
        getMyMembership(coreActor, organizationId).catch(() => null),
        listProjections(analyticsActor, organizationId, locationId),
      ]);
      if (request !== overviewRequest.current) return;
      setMembership(loadedMembership);
      setProjections(loadedProjections);
      setSelectedProjectionKey((current) =>
        loadedProjections.some(
          (projection) => projection.projection_key === current,
        )
          ? current
          : loadedProjections[0]?.projection_key ?? "",
      );
    } catch (caught) {
      if (request !== overviewRequest.current) return;
      setError(errorMessage(caught));
      setProjections([]);
    } finally {
      if (request === overviewRequest.current) setLoading(false);
    }
  }

  async function refreshDetails(projectionKey = selectedProjectionKey) {
    const request = ++detailRequest.current;
    if (!analyticsActor || !organizationId || !projectionKey) {
      setSnapshots([]);
      setExports([]);
      return;
    }
    setLoading(true);
    setError("");
    try {
      const [loadedSnapshots, loadedExports] = await Promise.all([
        listSnapshots(analyticsActor, organizationId, projectionKey),
        listExportManifests(analyticsActor, organizationId, projectionKey),
      ]);
      if (request !== detailRequest.current) return;
      setSnapshots(loadedSnapshots);
      setExports(loadedExports);
    } catch (caught) {
      if (request !== detailRequest.current) return;
      setError(errorMessage(caught));
      setSnapshots([]);
      setExports([]);
    } finally {
      if (request === detailRequest.current) setLoading(false);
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
  }, [coreActor, analyticsActor, organizationId, locationId]);

  useEffect(() => {
    void refreshDetails();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [analyticsActor, organizationId, selectedProjectionKey]);

  async function handleCreateProjection(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!analyticsActor || !organizationId || !locationId) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const sourceDigest = digestInput(String(values.get("sourceDigest") ?? ""));
    const payloadDigest = digestInput(String(values.get("payloadDigest") ?? ""));
    if (!isDigest(sourceDigest) || !isDigest(payloadDigest)) {
      setError("Source and payload digests must each be 64 hexadecimal characters.");
      return;
    }
    const visibility = String(
      values.get("visibility") ?? ProjectionVisibility.Private,
    ) as ProjectionVisibility;
    const publicConsent = values.get("publicConsent") === "on";
    const publicSummary = String(values.get("publicSummary") ?? "").trim();
    if (publicConsent && visibility !== ProjectionVisibility.Public) {
      setError("Public consent only applies to public visibility.");
      return;
    }
    const input = {
      organization_id: organizationId,
      location_id: locationId,
      projection_key: String(values.get("projectionKey") ?? "").trim(),
      kind: String(values.get("kind") ?? ProjectionKind.FarmSummary) as ProjectionKind,
      visibility,
      source_digest: sourceDigest,
      payload_digest: payloadDigest,
      public_summary: publicSummary === "" ? undefined : publicSummary,
      public_consent: publicConsent,
    };
    await run(
      "projection-create",
      "projection-create",
      locationId,
      input,
      async (key) => {
        await createProjection(analyticsActor, input, key);
        await refreshOverview();
        form.reset();
        setNotice("Projection created as a draft. It is not public.");
      },
    );
  }

  async function handleProjectionAction(
    projection: Projection,
    action: ProjectionAction,
  ) {
    if (!analyticsActor) return;
    if (reviewReason.trim() === "") {
      setError("Enter a review reason before recording this decision.");
      return;
    }
    const input = {
      organization_id: projection.organization_id,
      projection_key: projection.projection_key,
      reason: reviewReason.trim(),
    };
    await run(
      `projection-${action}-${projection.projection_key}`,
      `projection-${action}`,
      projection.projection_key,
      input,
      async (key) => {
        await transitionProjection(analyticsActor, input, action, key);
        await refreshOverview();
        setNotice(`Projection ${action} recorded.`);
      },
    );
  }

  async function handleCreateSnapshot(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!analyticsActor || !organizationId || !selectedProjection) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const reportDigest = digestInput(String(values.get("reportDigest") ?? ""));
    if (!isDigest(reportDigest)) {
      setError("Report digest must be 64 hexadecimal characters.");
      return;
    }
    const input = {
      organization_id: organizationId,
      snapshot_key: String(values.get("snapshotKey") ?? "").trim(),
      projection_key: selectedProjection.projection_key,
      report_digest: reportDigest,
    };
    await run(
      "snapshot-create",
      "snapshot-create",
      selectedProjection.projection_key,
      input,
      async (key) => {
        await createSnapshot(analyticsActor, input, key);
        await refreshDetails(selectedProjection.projection_key);
        form.reset();
        setNotice("Report snapshot created and bound to the projection digests.");
      },
    );
  }

  async function handleCreateExport(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!analyticsActor || !organizationId || !selectedProjection) return;
    const form = event.currentTarget;
    const values = new FormData(form);
    const contentDigest = digestInput(String(values.get("contentDigest") ?? ""));
    if (!isDigest(contentDigest)) {
      setError("Content digest must be 64 hexadecimal characters.");
      return;
    }
    let recordCount: bigint;
    try {
      recordCount = BigInt(String(values.get("recordCount") ?? "0"));
      if (recordCount < 0n) throw new Error("negative");
    } catch {
      setError("Record count must be a non-negative integer.");
      return;
    }
    const input = {
      organization_id: organizationId,
      manifest_key: String(values.get("manifestKey") ?? "").trim(),
      projection_key: selectedProjection.projection_key,
      format: String(values.get("format") ?? ExportFormat.Json) as ExportFormat,
      content_digest: contentDigest,
      record_count: recordCount,
    };
    await run(
      "export-create",
      "export-create",
      selectedProjection.projection_key,
      input,
      async (key) => {
        await createExportManifest(analyticsActor, input, key);
        await refreshDetails(selectedProjection.projection_key);
        form.reset();
        setNotice("Export manifest recorded. No binary file was generated.");
      },
    );
  }

  async function handlePublicLookup(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!publicActor) return;
    setError("");
    setPublicResult(undefined);
    try {
      setPublicResult(await publicProjection(publicActor, publicOrg.trim(), publicKey.trim()));
    } catch (caught) {
      setError(errorMessage(caught));
    }
  }

  async function handleReconcile(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!analyticsActor || !organizationId || !locationId) return;
    const values = new FormData(event.currentTarget);
    const limitText = String(values.get("limit") ?? "25").trim();
    const limit = Number(limitText);
    if (!Number.isInteger(limit) || limit < 1 || limit > 100) {
      setError("Reconciliation limit must be an integer from 1 to 100.");
      return;
    }
    const after = String(values.get("after") ?? "").trim();
    try {
      const source = sourceDigestLines(String(values.get("source") ?? ""));
      setReconciliation(
        await reconcile(analyticsActor, {
          organization_id: organizationId,
          location_id: locationId,
          after_projection_key: after === "" ? undefined : after,
          limit,
          source,
        }),
      );
    } catch (caught) {
      setError(errorMessage(caught));
    }
  }

  if (!analyticsCanisterId) {
    return (
      <section aria-labelledby="analytics-heading">
        <p className="eyebrow">Analytics · ICP projections</p>
        <h2 id="analytics-heading">Analytics canister not configured</h2>
        <p className="lead">
          Set <code>VITE_KOKONUT_ANALYTICS_CANISTER_ID</code> to the deployed
          analytics canister id.
        </p>
      </section>
    );
  }

  return (
    <section aria-labelledby="analytics-heading">
      <p className="eyebrow">Analytics · ICP projections</p>
      <h2 id="analytics-heading">Governed projections and public allowlist</h2>
      <p className="lead">
        Create private projections, independently verify and publish them, and
        inspect the exact public allowlist. The page never infers private
        source data and never treats a projection as a verified source.
      </p>
      <AnalyticsRoleSummary canManage={canManage} canReview={canReview} />
      {error && <p role="alert">{error}</p>}
      {notice && <p role="status">{notice}</p>}

      <section aria-labelledby="public-projection-heading">
        <h3 id="public-projection-heading">Public allowlisted projection</h3>
        <p>
          This query is public and returns only published, public, consented
          projections with a non-empty summary. Missing, private, draft,
          no-consent, and cross-tenant records return no public result.
        </p>
        <form onSubmit={(event) => void handlePublicLookup(event)}>
          <div className="farm-activity-form-grid">
            <div className="farm-activity-field">
              <label htmlFor="public-org">Organization id</label>
              <input id="public-org" value={publicOrg} onChange={(event) => setPublicOrg(event.target.value)} required />
            </div>
            <div className="farm-activity-field">
              <label htmlFor="public-key">Projection key</label>
              <input id="public-key" value={publicKey} onChange={(event) => setPublicKey(event.target.value)} required />
            </div>
          </div>
          <div className="farm-activity-form-actions">
            <button type="submit" className="primary-action" disabled={!publicActor}>
              Read public projection
            </button>
            {selectedProjection && (
              <button
                type="button"
                className="secondary-action"
                onClick={() => {
                  setPublicOrg(selectedProjection.organization_id);
                  setPublicKey(selectedProjection.projection_key);
                }}
              >
                Use selected projection
              </button>
            )}
          </div>
        </form>
        {publicResult === undefined ? (
          <p>No public query has been run.</p>
        ) : publicResult === null ? (
          <p role="status">No public projection is available for that key.</p>
        ) : (
          <PublicProjectionCardView projection={publicResult} />
        )}
      </section>

      {!signedIn ? (
        <section>
          <h3>Sign in to manage private projections</h3>
          <p>The public allowlist above remains available without a session.</p>
          <a className="primary-action" href="/session">Sign in to continue</a>
        </section>
      ) : (
        <>
          <div className="farm-activity-form-grid">
            <div className="farm-activity-field">
              <label htmlFor="analytics-organization">Organization</label>
              <select id="analytics-organization" value={organizationId} onChange={(event) => setOrganizationId(event.target.value)}>
                {organizations.map((organization) => (
                  <option key={organization.id} value={organization.id}>
                    {organization.name} · {organization.id}
                  </option>
                ))}
              </select>
            </div>
            <div className="farm-activity-field">
              <label htmlFor="analytics-location">Location</label>
              <select id="analytics-location" value={locationId} onChange={(event) => setLocationId(event.target.value)}>
                {locations.map((location) => (
                  <option key={location.id} value={location.id}>
                    {location.name} · {location.id}
                  </option>
                ))}
              </select>
            </div>
          </div>

          {loading && <p role="status">Loading analytics records…</p>}
          {pending && <p role="status">Recording {pending}…</p>}

          {canManage && (
            <section aria-labelledby="projection-create-heading">
              <h3 id="projection-create-heading">Create a draft projection</h3>
              <form onSubmit={(event) => void handleCreateProjection(event)}>
                <div className="farm-activity-form-grid">
                  <div className="farm-activity-field">
                    <label htmlFor="projection-key">Projection key</label>
                    <input id="projection-key" name="projectionKey" required maxLength={120} />
                  </div>
                  <div className="farm-activity-field">
                    <label htmlFor="projection-kind">Kind</label>
                    <select id="projection-kind" name="kind" defaultValue={ProjectionKind.FarmSummary}>
                      {Object.values(ProjectionKind).map((kind) => (
                        <option key={kind} value={kind}>{kind}</option>
                      ))}
                    </select>
                  </div>
                  <div className="farm-activity-field">
                    <label htmlFor="projection-visibility">Visibility</label>
                    <select id="projection-visibility" name="visibility" defaultValue={ProjectionVisibility.Private}>
                      {Object.values(ProjectionVisibility).map((visibility) => (
                        <option key={visibility} value={visibility}>{visibility}</option>
                      ))}
                    </select>
                  </div>
                  <div className="farm-activity-field">
                    <label htmlFor="projection-source-digest">Source digest (64 hex)</label>
                    <input id="projection-source-digest" name="sourceDigest" required pattern="[0-9a-fA-F]{64}" />
                  </div>
                  <div className="farm-activity-field">
                    <label htmlFor="projection-payload-digest">Payload digest (64 hex)</label>
                    <input id="projection-payload-digest" name="payloadDigest" required pattern="[0-9a-fA-F]{64}" />
                  </div>
                  <div className="farm-activity-field farm-activity-field-wide">
                    <label htmlFor="projection-public-summary">Public summary (required for public publication)</label>
                    <textarea id="projection-public-summary" name="publicSummary" maxLength={4096} />
                  </div>
                  <label className="farm-activity-field">
                    <input type="checkbox" name="publicConsent" /> Explicit public consent
                  </label>
                </div>
                <div className="farm-activity-form-actions">
                  <button type="submit" className="primary-action" disabled={pending !== ""}>
                    Create projection
                  </button>
                </div>
              </form>
            </section>
          )}

          <section aria-labelledby="projection-list-heading">
            <h3 id="projection-list-heading">Projections</h3>
            <label htmlFor="analytics-review-reason">Review reason for the next decision</label>
            <textarea id="analytics-review-reason" value={reviewReason} onChange={(event) => setReviewReason(event.target.value)} maxLength={4096} />
            {projections.length === 0 ? (
              <p>No projections exist for this location.</p>
            ) : (
              <div className="farm-activity-list">
                {projections.map((projection) => (
                  <div key={projection.projection_key}>
                    <ProjectionCardView
                      projection={projection}
                      caller={caller}
                      canManage={canManage}
                      canReview={canReview}
                      pending={pending !== ""}
                      onAction={(action) => void handleProjectionAction(projection, action)}
                    />
                    <button type="button" className="secondary-action" onClick={() => setSelectedProjectionKey(projection.projection_key)}>
                      {projection.projection_key === selectedProjectionKey ? "Selected projection" : "Select projection"}
                    </button>
                  </div>
                ))}
              </div>
            )}
          </section>

          {selectedProjection && (
            <section aria-labelledby="projection-artifacts-heading">
              <h3 id="projection-artifacts-heading">Snapshots and export manifests</h3>
              <p>
                Projection <code>{selectedProjection.projection_key}</code> · payload
                digest <code>{selectedProjection.payload_digest}</code>
              </p>
              {canManage && (
                <>
                  <form onSubmit={(event) => void handleCreateSnapshot(event)}>
                    <h4>Create report snapshot</h4>
                    <div className="farm-activity-form-grid">
                      <div className="farm-activity-field">
                        <label htmlFor="snapshot-key">Snapshot key</label>
                        <input id="snapshot-key" name="snapshotKey" required maxLength={120} />
                      </div>
                      <div className="farm-activity-field">
                        <label htmlFor="snapshot-report-digest">Report digest (64 hex)</label>
                        <input id="snapshot-report-digest" name="reportDigest" required pattern="[0-9a-fA-F]{64}" />
                      </div>
                    </div>
                    <div className="farm-activity-form-actions">
                      <button type="submit" className="primary-action" disabled={pending !== ""}>
                        Create snapshot
                      </button>
                    </div>
                  </form>
                  <form onSubmit={(event) => void handleCreateExport(event)}>
                    <h4>Create export manifest</h4>
                    <div className="farm-activity-form-grid">
                      <div className="farm-activity-field">
                        <label htmlFor="export-key">Manifest key</label>
                        <input id="export-key" name="manifestKey" required maxLength={120} />
                      </div>
                      <div className="farm-activity-field">
                        <label htmlFor="export-format">Format</label>
                        <select id="export-format" name="format" defaultValue={ExportFormat.Json}>
                          {Object.values(ExportFormat).map((format) => (
                            <option key={format} value={format}>{format}</option>
                          ))}
                        </select>
                      </div>
                      <div className="farm-activity-field">
                        <label htmlFor="export-content-digest">Content digest (64 hex)</label>
                        <input id="export-content-digest" name="contentDigest" required defaultValue={selectedProjection.payload_digest} pattern="[0-9a-fA-F]{64}" />
                      </div>
                      <div className="farm-activity-field">
                        <label htmlFor="export-record-count">Record count</label>
                        <input id="export-record-count" name="recordCount" type="number" min="0" step="1" required defaultValue="0" />
                      </div>
                    </div>
                    <div className="farm-activity-form-actions">
                      <button type="submit" className="primary-action" disabled={pending !== ""}>
                        Record manifest
                      </button>
                    </div>
                  </form>
                </>
              )}
              <h4>Snapshots</h4>
              {snapshots.length === 0 ? <p>No snapshots for this projection.</p> : (
                <ul>
                  {snapshots.map((snapshot) => (
                    <li key={snapshot.snapshot_key}>
                      <code>{snapshot.snapshot_key}</code> · report {snapshot.report_digest} · source {snapshot.source_digest} · payload {snapshot.payload_digest}
                    </li>
                  ))}
                </ul>
              )}
              <h4>Export manifests</h4>
              {exports.length === 0 ? <p>No export manifests for this projection.</p> : (
                <ul>
                  {exports.map((manifest) => (
                    <li key={manifest.manifest_key}>
                      <code>{manifest.manifest_key}</code> · {manifest.format} · {manifest.status} · {String(manifest.record_count)} records · {manifest.content_digest}
                    </li>
                  ))}
                </ul>
              )}
            </section>
          )}

          <section aria-labelledby="reconcile-heading">
            <h3 id="reconcile-heading">Source reconciliation</h3>
            <p>
              Compare caller-supplied source digests with projections. Missing
              and stale records are reported, not repaired.
            </p>
            <form onSubmit={(event) => void handleReconcile(event)}>
              <div className="farm-activity-form-grid">
                <div className="farm-activity-field farm-activity-field-wide">
                  <label htmlFor="reconcile-source">Source lines (projection_key=source_digest)</label>
                  <textarea
                    id="reconcile-source"
                    name="source"
                    required
                    rows={5}
                    value={reconcileSource}
                    onChange={(event) => setReconcileSource(event.target.value)}
                  />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="reconcile-after">After projection key (optional)</label>
                  <input id="reconcile-after" name="after" />
                </div>
                <div className="farm-activity-field">
                  <label htmlFor="reconcile-limit">Limit (1–100)</label>
                  <input id="reconcile-limit" name="limit" type="number" min="1" max="100" defaultValue="25" required />
                </div>
              </div>
              <div className="farm-activity-form-actions">
                <button type="submit" className="primary-action" disabled={!analyticsActor}>
                  Reconcile
                </button>
                <button
                  type="button"
                  className="secondary-action"
                  onClick={() => {
                    setReconcileSource(
                      projections
                        .map((projection) => `${projection.projection_key}=${projection.source_digest}`)
                        .join("\n"),
                    );
                  }}
                >
                  Fill from current projections
                </button>
              </div>
            </form>
            {reconciliation && (
              <article className="farm-activity-card">
                <h4>Reconciliation result</h4>
                <dl>
                  <div><dt>Source count</dt><dd>{String(reconciliation.report.source_count)}</dd></div>
                  <div><dt>Projection count</dt><dd>{String(reconciliation.report.projection_count)}</dd></div>
                  <div><dt>Scanned</dt><dd>{reconciliation.scanned}</dd></div>
                  <div><dt>Next cursor</dt><dd>{reconciliation.next_after_projection_key ?? "end"}</dd></div>
                  <div><dt>Missing</dt><dd>{reconciliation.report.missing.join(", ") || "none"}</dd></div>
                  <div><dt>Stale</dt><dd>{reconciliation.report.stale.join(", ") || "none"}</dd></div>
                </dl>
              </article>
            )}
          </section>
        </>
      )}
    </section>
  );
}
