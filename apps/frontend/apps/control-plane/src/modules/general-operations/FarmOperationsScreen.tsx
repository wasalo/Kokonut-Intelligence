import { useEffect, useState, type FormEvent } from "react";

import type { Location, Membership, Organization } from "@kokonut/icp-client";

import { useIcpSessionContext } from "../auth/IcpSessionProvider";
import {
  CoreErrorFailure,
  fromCandidOpt,
  listLocations,
  listOrganizations,
  newIdempotencyKey,
} from "./locationSetupData";
import { getMyMembership, isOwner } from "./organizationAdminData";
import {
  activityTypeLabel,
  closeFarmActivityException,
  createFarmActivity,
  editFarmActivity,
  emptyFarmActivityDetailsForm,
  FARM_ACTIVITY_TYPES,
  farmActivityDetailsFormFromDetails,
  farmActivityDetailsFromForm,
  isDraftFarmActivity,
  listBatches,
  listFarmActivity,
  listFarmAudit,
  listHarvest,
  listInventory,
  listInventoryEvents,
  listTraceability,
  publishFarmActivity,
  rejectFarmActivity,
  requestFarmActivityRework,
  submitFarmActivity,
  unitLabel,
  verifyFarmActivity,
  variantKey,
  type AuditEntry,
  type Batch,
  type FarmActivity,
  type FarmActivityDetails,
  type FarmActivityDetailsForm,
  type FarmActivityEditFields,
  type FarmActivityType,
  type Harvest,
  type InventoryEvent,
  type InventoryItem,
  type TraceabilityEvent,
} from "./farmOperationsData";

function errorMessage(error: unknown): string {
  if (error instanceof CoreErrorFailure) return error.message;
  return error instanceof Error
    ? error.message
    : "The request could not be completed.";
}
type MaybePrincipal =
  { toText(): string } | [] | [{ toText(): string }] | undefined;
function principalText(principal: MaybePrincipal): string {
  if (principal === undefined) return "—";
  if (Array.isArray(principal))
    return principal.length === 0 ? "—" : principal[0].toText();
  return principal.toText();
}
function shortPrincipal(principal: MaybePrincipal): string {
  const text = principalText(principal);
  return text === "—" || text.length <= 15
    ? text
    : `${text.slice(0, 8)}…${text.slice(-5)}`;
}
function timestamp(value: bigint): string {
  const ms = Number(value / 1_000_000n);
  if (!Number.isFinite(ms) || ms <= 0) return "unknown";
  return new Date(ms).toISOString();
}
function typeValue(label: string): FarmActivityType {
  return { [label]: null } as FarmActivityType;
}
function statusKey(value: object): string {
  return variantKey(value);
}
function evidenceList(values: string[]): string {
  return values.length === 0 ? "No evidence refs" : values.join(", ");
}

export function detailsSummary(details: FarmActivityDetails): string {
  const parts: string[] = [];
  if (details.labor_hours_hundredths.length > 0)
    parts.push(
      `Labor hours (hundredths): ${details.labor_hours_hundredths[0]}`,
    );
  if (details.labor_cost_hundredths.length > 0)
    parts.push(
      `Labor cost (hundredths): ${String(details.labor_cost_hundredths[0])}`,
    );
  if (details.materials_used.length > 0)
    parts.push(`Materials: ${details.materials_used.join(", ")}`);
  if (details.notes.length > 0) parts.push(`Notes: ${details.notes[0]}`);
  if (details.duration_minutes.length > 0)
    parts.push(`Duration (minutes): ${details.duration_minutes[0]}`);
  if (details.activity_end_date.length > 0)
    parts.push(`End date: ${details.activity_end_date[0]}`);
  if (details.farm_id.length > 0)
    parts.push(`Farm: ${details.farm_id[0]}`);
  if (details.farm_task_id.length > 0)
    parts.push(`Farm task: ${details.farm_task_id[0]}`);
  if (details.plot_ids.length > 0)
    parts.push(`Plot IDs: ${details.plot_ids.join(", ")}`);
  if (details.responsible_staff_ids.length > 0)
    parts.push(
      `Responsible staff: ${details.responsible_staff_ids.join(", ")}`,
    );
  return parts.length === 0 ? "No details" : parts.join(" · ");
}

export function FarmActivityDetailsFields({
  idPrefix,
  values,
  onChange,
  disabled = false,
}: {
  idPrefix: string;
  values: FarmActivityDetailsForm;
  onChange: (values: FarmActivityDetailsForm) => void;
  disabled?: boolean;
}) {
  function update(field: keyof FarmActivityDetailsForm, value: string) {
    onChange({ ...values, [field]: value });
  }
  return (
    <fieldset>
      <legend>Farm activity details</legend>
      <p>
        Optional OD-06 details fields. Enter integer hundredths directly; no
        unit or currency conversion is applied.
      </p>
      <label htmlFor={`${idPrefix}-labor-hours-hundredths`}>
        Labor hours (hundredths)
      </label>
      <input
        id={`${idPrefix}-labor-hours-hundredths`}
        type="number"
        min="0"
        max="4294967295"
        step="1"
        value={values.laborHoursHundredths}
        onChange={(event) =>
          update("laborHoursHundredths", event.target.value)
        }
        disabled={disabled}
      />
      <small>
        labor_hours_hundredths: optional non-negative integer hundredths (u32);
        no unit conversion.
      </small>
      <label htmlFor={`${idPrefix}-labor-cost-hundredths`}>
        Labor cost (hundredths)
      </label>
      <input
        id={`${idPrefix}-labor-cost-hundredths`}
        type="text"
        inputMode="numeric"
        value={values.laborCostHundredths}
        onChange={(event) => update("laborCostHundredths", event.target.value)}
        disabled={disabled}
      />
      <small>
        labor_cost_hundredths: optional non-negative integer hundredths (u64);
        no currency conversion.
      </small>
      <label htmlFor={`${idPrefix}-materials-used`}>
        Materials used (comma separated)
      </label>
      <input
        id={`${idPrefix}-materials-used`}
        value={values.materialsUsed}
        onChange={(event) => update("materialsUsed", event.target.value)}
        disabled={disabled}
      />
      <small>
        materials_used: up to 32 bounded text entries (4096 bytes each).
      </small>
      <label htmlFor={`${idPrefix}-notes`}>Notes</label>
      <textarea
        id={`${idPrefix}-notes`}
        value={values.notes}
        onChange={(event) => update("notes", event.target.value)}
        disabled={disabled}
      />
      <small>notes: optional bounded text (4096 bytes).</small>
      <label htmlFor={`${idPrefix}-duration-minutes`}>
        Duration (minutes)
      </label>
      <input
        id={`${idPrefix}-duration-minutes`}
        type="number"
        min="0"
        max="4294967295"
        step="1"
        value={values.durationMinutes}
        onChange={(event) => update("durationMinutes", event.target.value)}
        disabled={disabled}
      />
      <small>
        duration_minutes: optional non-negative whole minutes (u32).
      </small>
      <label htmlFor={`${idPrefix}-activity-end-date`}>
        Activity end date
      </label>
      <input
        id={`${idPrefix}-activity-end-date`}
        type="date"
        value={values.activityEndDate}
        onChange={(event) => update("activityEndDate", event.target.value)}
        disabled={disabled}
      />
      <small>
        activity_end_date: optional YYYY-MM-DD on or after the activity date.
      </small>
      <label htmlFor={`${idPrefix}-farm-id`}>Farm ID</label>
      <input
        id={`${idPrefix}-farm-id`}
        value={values.farmId}
        onChange={(event) => update("farmId", event.target.value)}
        disabled={disabled}
      />
      <small>
        farm_id: optional core Farm reference in the activity location (max 120
        bytes).
      </small>
      <label htmlFor={`${idPrefix}-farm-task-id`}>Farm task ID</label>
      <input
        id={`${idPrefix}-farm-task-id`}
        value={values.farmTaskId}
        onChange={(event) => update("farmTaskId", event.target.value)}
        disabled={disabled}
      />
      <small>
        farm_task_id: optional bounded ID reference (max 120 bytes).
      </small>
      <label htmlFor={`${idPrefix}-plot-ids`}>
        Plot IDs (comma separated)
      </label>
      <input
        id={`${idPrefix}-plot-ids`}
        value={values.plotIds}
        onChange={(event) => update("plotIds", event.target.value)}
        disabled={disabled}
      />
      <small>
        plot_ids: up to 32 bounded ID references validated against core Farm
        records in the activity location (120 bytes each).
      </small>
      <label htmlFor={`${idPrefix}-responsible-staff-ids`}>
        Responsible staff IDs (comma separated)
      </label>
      <input
        id={`${idPrefix}-responsible-staff-ids`}
        value={values.responsibleStaffIds}
        onChange={(event) => update("responsibleStaffIds", event.target.value)}
        disabled={disabled}
      />
      <small>
        responsible_staff_ids: up to 32 bounded ID references (120 bytes each);
        no local staff registry.
      </small>
    </fieldset>
  );
}

interface FarmActivityDraftEdit {
  activityKey: string;
  plotId: string;
  cropCycleId: string;
  activityType: FarmActivityType;
  activityDate: string;
  description: string;
  evidence: string;
  details: FarmActivityDetailsForm;
}

export interface FarmOperationsScreenViewProps {
  farmActivity?: FarmActivity[];
  inventory?: InventoryItem[];
  inventoryEvents?: InventoryEvent[];
  harvest?: Harvest[];
  batches?: Batch[];
  traceability?: TraceabilityEvent[];
  audit?: AuditEntry[];
  canManage?: boolean;
  canReview?: boolean;
  busy?: boolean;
  error?: string;
  notice?: string;
}

export function FarmOperationsScreenView({
  farmActivity = [],
  inventory = [],
  inventoryEvents = [],
  harvest = [],
  batches = [],
  traceability = [],
  audit = [],
  canManage = false,
  canReview = false,
  busy = false,
  error = "",
  notice = "",
}: FarmOperationsScreenViewProps) {
  return (
    <section
      aria-labelledby="farm-operations-heading"
      className="farm-operations-screen"
    >
      <p className="eyebrow">Phase 6 · Kokonut Adelphi</p>
      <h2 id="farm-operations-heading">Farm operations</h2>
      <p className="lead">
        Durable farm activity, inventory, harvest, traceability, evidence, and
        append-only decision history.
      </p>
      <p className="migration-note" role="note">
        No verified/public conflation. No live effects. No agent verification or
        publication. Human review required.
      </p>
      {!canManage && !canReview ? (
        <p role="status">
          Read-only access. Organization permissions determine create, submit,
          verify, reject, rework, publish, and close actions.
        </p>
      ) : (
        <p role="status">
          {canManage ? "Farm management available. " : ""}
          {canReview ? "Independent review available." : ""}
        </p>
      )}
      {error ? <p role="alert">{error}</p> : null}
      {notice ? <p role="status">{notice}</p> : null}
      {busy ? <p role="status">Saving…</p> : null}

      <section aria-labelledby="farm-activity-heading">
        <h3 id="farm-activity-heading">Farm activity</h3>
        {farmActivity.length === 0 ? (
          <p>No farm activity recorded.</p>
        ) : (
          <table>
            <caption>Farm activity and evidence</caption>
            <thead>
              <tr>
                <th>Key</th>
                <th>Type</th>
                <th>Date</th>
                <th>Location</th>
                <th>Status</th>
                <th>Evidence</th>
                <th>Details</th>
                <th>Provenance</th>
                <th>Review</th>
              </tr>
            </thead>
            <tbody>
              {farmActivity.map((activity) => (
                <tr key={activity.activity_key}>
                  <td>{activity.activity_key}</td>
                  <td>{activityTypeLabel(activity.activity_type)}</td>
                  <td>{activity.activity_date}</td>
                  <td>{activity.location_id}</td>
                  <td>{statusKey(activity.status)}</td>
                  <td>{evidenceList(activity.evidence_refs)}</td>
                  <td>{detailsSummary(activity.details)}</td>
                  <td>
                    {activity.source_record
                      ? `${activity.source_record}${activity.source_version ? ` v${activity.source_version}` : ""}`
                      : "No source"}
                  </td>
                  <td>
                    Created {shortPrincipal(activity.created_by)}; submitted{" "}
                    {shortPrincipal(activity.submitted_by)}; reviewed{" "}
                    {shortPrincipal(activity.reviewed_by)}
                    {activity.review_reason
                      ? `: ${activity.review_reason}`
                      : ""}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section aria-labelledby="inventory-heading">
        <h3 id="inventory-heading">Inventory</h3>
        {inventory.length === 0 ? (
          <p>No inventory items recorded.</p>
        ) : (
          <table>
            <caption>Stock balance and reservation</caption>
            <thead>
              <tr>
                <th>Item</th>
                <th>Name</th>
                <th>Location</th>
                <th>On hand</th>
                <th>Reserved</th>
                <th>Available</th>
                <th>Unit</th>
                <th>Evidence + provenance</th>
              </tr>
            </thead>
            <tbody>
              {inventory.map((item) => (
                <tr key={item.item_key}>
                  <td>{item.item_key}</td>
                  <td>{item.name}</td>
                  <td>{item.location_id}</td>
                  <td>{item.on_hand.toString()}</td>
                  <td>{item.reserved.toString()}</td>
                  <td>{(item.on_hand - item.reserved).toString()}</td>
                  <td>{unitLabel(item.unit)}</td>
                  <td>
                    {evidenceList(item.evidence_refs)}
                    {item.source_record ? ` · ${item.source_record}` : ""}
                    {item.source_version ? ` v${item.source_version}` : ""}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section aria-labelledby="inventory-history-heading">
        <h3 id="inventory-history-heading">Inventory event history</h3>
        {inventoryEvents.length === 0 ? (
          <p>No inventory events recorded.</p>
        ) : (
          <table>
            <caption>Append-only inventory events</caption>
            <thead>
              <tr>
                <th>Event</th>
                <th>Item</th>
                <th>Kind</th>
                <th>Amount</th>
                <th>Unit</th>
                <th>Reason</th>
                <th>Evidence</th>
                <th>Correction</th>
                <th>Recorded</th>
              </tr>
            </thead>
            <tbody>
              {inventoryEvents.map((event) => (
                <tr key={event.event_key}>
                  <td>{event.event_key}</td>
                  <td>{event.item_key}</td>
                  <td>{variantKey(event.kind)}</td>
                  <td>{event.amount.toString()}</td>
                  <td>{unitLabel(event.unit)}</td>
                  <td>{event.reason ?? "—"}</td>
                  <td>{evidenceList(event.evidence_refs)}</td>
                  <td>{event.corrects_event_key ?? "—"}</td>
                  <td>{timestamp(event.occurred_at_ns)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section aria-labelledby="harvest-heading">
        <h3 id="harvest-heading">Harvest</h3>
        {harvest.length === 0 ? (
          <p>No harvest recorded.</p>
        ) : (
          <table>
            <caption>
              Harvested produce, loss, quality, destination, provenance
            </caption>
            <thead>
              <tr>
                <th>Key</th>
                <th>Location</th>
                <th>Crop + plot</th>
                <th>Date</th>
                <th>Quantity</th>
                <th>Loss</th>
                <th>Unit</th>
                <th>Quality + destination</th>
                <th>Evidence</th>
                <th>Status + review</th>
              </tr>
            </thead>
            <tbody>
              {harvest.map((record) => (
                <tr key={record.harvest_key}>
                  <td>{record.harvest_key}</td>
                  <td>{record.location_id}</td>
                  <td>
                    {record.crop_cycle_id
                      ? `cycle ${record.crop_cycle_id}`
                      : "No cycle"}
                    {record.plot_id ? ` · plot ${record.plot_id}` : ""}
                  </td>
                  <td>{record.harvest_date}</td>
                  <td>{record.quantity.toString()}</td>
                  <td>
                    {record.loss_quantity
                      ? `${record.loss_quantity.toString()}${record.loss_reason ? `: ${record.loss_reason}` : ""}`
                      : "No loss"}
                  </td>
                  <td>{unitLabel(record.unit)}</td>
                  <td>
                    {record.quality_grade ?? "No grade"}
                    {record.destination ? ` · ${record.destination}` : ""}
                  </td>
                  <td>
                    {evidenceList(record.evidence_refs)}
                    {record.source_record ? ` · ${record.source_record}` : ""}
                  </td>
                  <td>
                    {statusKey(record.status)}
                    {record.review_reason ? `: ${record.review_reason}` : ""}
                    {record.reviewed_by
                      ? ` · ${shortPrincipal(record.reviewed_by)}`
                      : ""}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section aria-labelledby="traceability-heading">
        <h3 id="traceability-heading">Batch + traceability</h3>
        {batches.length === 0 ? (
          <p>No traceability batches recorded.</p>
        ) : (
          <table>
            <caption>Batch provenance</caption>
            <thead>
              <tr>
                <th>Batch</th>
                <th>Name</th>
                <th>Location</th>
                <th>Crop + harvest</th>
                <th>Quantity</th>
                <th>Unit</th>
                <th>Source</th>
              </tr>
            </thead>
            <tbody>
              {batches.map((batch) => (
                <tr key={batch.batch_key}>
                  <td>{batch.batch_key}</td>
                  <td>{batch.name}</td>
                  <td>{batch.location_id}</td>
                  <td>
                    {batch.crop_cycle_id ?? "No cycle"}
                    {batch.harvest_key ? ` · ${batch.harvest_key}` : ""}
                  </td>
                  <td>{batch.quantity.toString()}</td>
                  <td>{unitLabel(batch.unit)}</td>
                  <td>
                    {batch.source_record
                      ? `${batch.source_record}${batch.source_version ? ` v${batch.source_version}` : ""}`
                      : "No source"}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        {traceability.length === 0 ? (
          <p>
            No custody, quality, certificate, shipment, or provenance events
            recorded.
          </p>
        ) : (
          <table>
            <caption>
              Append-only custody, quality, certificate, shipment, provenance
            </caption>
            <thead>
              <tr>
                <th>Event</th>
                <th>Batch</th>
                <th>Kind</th>
                <th>Reason</th>
                <th>Evidence</th>
                <th>Actor</th>
                <th>Recorded</th>
              </tr>
            </thead>
            <tbody>
              {traceability.map((event) => (
                <tr key={event.event_key}>
                  <td>{event.event_key}</td>
                  <td>{event.batch_key}</td>
                  <td>{variantKey(event.kind)}</td>
                  <td>{event.reason ?? "—"}</td>
                  <td>{evidenceList(event.evidence_refs)}</td>
                  <td>{shortPrincipal(event.actor)}</td>
                  <td>{timestamp(event.occurred_at_ns)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      <section aria-labelledby="audit-heading">
        <h3 id="audit-heading">Decision + event history</h3>
        {audit.length === 0 ? (
          <p>No farm audit events recorded.</p>
        ) : (
          <table>
            <caption>Append-only farm audit</caption>
            <thead>
              <tr>
                <th>Sequence</th>
                <th>Action</th>
                <th>Subject</th>
                <th>Actor</th>
                <th>Recorded</th>
              </tr>
            </thead>
            <tbody>
              {audit.map((entry) => (
                <tr key={entry.sequence.toString()}>
                  <td>{entry.sequence.toString()}</td>
                  <td>{entry.action}</td>
                  <td>
                    {entry.subject_kind}:{entry.subject_id}
                  </td>
                  <td>{shortPrincipal(entry.actor)}</td>
                  <td>{timestamp(entry.occurred_at_ns)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </section>
  );
}

export function FarmOperationsScreen() {
  const { state: sessionState, actor } = useIcpSessionContext();
  const signedIn = sessionState.status === "signed-in";
  const callerText =
    sessionState.status === "signed-in" ? sessionState.principal : "";
  const canRead = signedIn && actor !== null;
  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [organizationId, setOrganizationId] = useState("");
  const [membership, setMembership] = useState<Membership | null>(null);
  const [locations, setLocations] = useState<Location[]>([]);
  const [locationId, setLocationId] = useState("");
  const [farmActivity, setFarmActivity] = useState<FarmActivity[]>([]);
  const [inventory, setInventory] = useState<InventoryItem[]>([]);
  const [inventoryEvents, setInventoryEvents] = useState<InventoryEvent[]>([]);
  const [harvest, setHarvest] = useState<Harvest[]>([]);
  const [batches, setBatches] = useState<Batch[]>([]);
  const [traceability, setTraceability] = useState<TraceabilityEvent[]>([]);
  const [audit, setAudit] = useState<AuditEntry[]>([]);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  const [busy, setBusy] = useState(false);
  const [activityKey, setActivityKey] = useState("");
  const [activityType, setActivityType] = useState<FarmActivityType>({
    Irrigation: null,
  });
  const [activityDate, setActivityDate] = useState("");
  const [description, setDescription] = useState("");
  const [evidence, setEvidence] = useState("");
  const [createDetails, setCreateDetails] = useState<FarmActivityDetailsForm>(
    emptyFarmActivityDetailsForm,
  );
  const [draftEdit, setDraftEdit] = useState<FarmActivityDraftEdit | null>(
    null,
  );
  const [reviewReason, setReviewReason] = useState("");
  const selectedOrganization =
    organizations.find((organization) => organization.id === organizationId) ??
    null;
  const callerIsOwner =
    selectedOrganization !== null &&
    (selectedOrganization.owner.toText() === callerText ||
      (membership !== null && isOwner(membership.role)));
  const canManage = canRead && callerIsOwner;
  const canReview = canRead && (callerIsOwner || membership !== null);
  useEffect(() => {
    if (!actor || !signedIn) {
      setOrganizations([]);
      setOrganizationId("");
      return;
    }
    let active = true;
    void listOrganizations(actor)
      .then((loaded) => {
        if (active) {
          setOrganizations(loaded);
          setOrganizationId((current) => current || loaded[0]?.id || "");
        }
      })
      .catch((caught: unknown) => {
        if (active) setError(errorMessage(caught));
      });
    return () => {
      active = false;
    };
  }, [actor, signedIn]);
  useEffect(() => {
    if (!actor || organizationId === "") {
      setLocations([]);
      setLocationId("");
      setMembership(null);
      return;
    }
    let active = true;
    void listLocations(actor, organizationId)
      .then((loaded) => {
        if (active) {
          setLocations(loaded);
          setLocationId((current) => current || loaded[0]?.id || "");
        }
      })
      .catch(() => {
        if (active) setLocations([]);
      });
    void getMyMembership(actor, organizationId)
      .then((loaded) => {
        if (active) setMembership(loaded);
      })
      .catch(() => {
        if (active) setMembership(null);
      });
    return () => {
      active = false;
    };
  }, [actor, organizationId]);

  async function reload() {
    if (!actor || organizationId === "") return;
    const [
      activity,
      items,
      events,
      harvested,
      batchRecords,
      trace,
      auditEvents,
    ] = await Promise.all([
      listFarmActivity(actor, organizationId),
      listInventory(actor, organizationId),
      listInventoryEvents(actor, organizationId),
      listHarvest(actor, organizationId),
      listBatches(actor, organizationId),
      listTraceability(actor, organizationId),
      listFarmAudit(actor, organizationId).catch(() => [] as AuditEntry[]),
    ]);
    setFarmActivity(activity);
    setInventory(items);
    setInventoryEvents(events);
    setHarvest(harvested);
    setBatches(batchRecords);
    setTraceability(trace);
    setAudit(auditEvents);
  }
  useEffect(() => {
    if (!actor || !signedIn || organizationId === "") {
      setFarmActivity([]);
      setInventory([]);
      setInventoryEvents([]);
      setHarvest([]);
      setBatches([]);
      setTraceability([]);
      setAudit([]);
      return;
    }
    let active = true;
    void reload().catch((caught: unknown) => {
      if (active) setError(errorMessage(caught));
    });
    return () => {
      active = false;
    }; /* eslint-disable-next-line react-hooks/exhaustive-deps */
  }, [actor, signedIn, organizationId]);

  async function run(
    action: () => Promise<unknown>,
    success: string,
  ): Promise<boolean> {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      await action();
      setNotice(success);
      await reload();
      return true;
    } catch (caught: unknown) {
      setError(errorMessage(caught));
      return false;
    } finally {
      setBusy(false);
    }
  }
  async function onCreate(event: FormEvent) {
    event.preventDefault();
    if (
      !actor ||
      !canManage ||
      organizationId === "" ||
      locationId === "" ||
      activityKey.trim() === "" ||
      activityDate.trim() === ""
    )
      return;
    let details: FarmActivityDetails;
    try {
      details = farmActivityDetailsFromForm(createDetails, activityDate);
    } catch (caught: unknown) {
      setError(errorMessage(caught));
      setNotice("");
      return;
    }
    const ok = await run(
      () =>
        createFarmActivity(
          actor,
          organizationId,
          locationId,
          activityKey.trim(),
          activityType,
          activityDate,
          description,
          evidence.split(","),
          newIdempotencyKey(),
          details,
        ),
      "Farm activity created.",
    );
    if (ok) {
      setActivityKey("");
      setDescription("");
      setEvidence("");
      setCreateDetails(emptyFarmActivityDetailsForm());
    }
  }
  function startDraftEdit(activity: FarmActivity) {
    if (!isDraftFarmActivity(activity)) return;
    setDraftEdit({
      activityKey: activity.activity_key,
      plotId: fromCandidOpt(activity.plot_id) ?? "",
      cropCycleId: fromCandidOpt(activity.crop_cycle_id) ?? "",
      activityType: activity.activity_type,
      activityDate: activity.activity_date,
      description: fromCandidOpt(activity.description) ?? "",
      evidence: activity.evidence_refs.join(", "),
      details: farmActivityDetailsFormFromDetails(activity.details),
    });
    setError("");
    setNotice("");
  }
  async function onEditDraft(event: FormEvent) {
    event.preventDefault();
    if (!actor || !canManage || organizationId === "" || draftEdit === null)
      return;
    const key = draftEdit.activityKey.trim();
    const current = farmActivity.find(
      (activity) => activity.activity_key === key,
    );
    if (!current || !isDraftFarmActivity(current)) {
      setError("Only draft farm activity records can be edited.");
      setNotice("");
      return;
    }
    const reason = reviewReason.trim();
    if (reason === "") {
      setError("Enter a reason before saving draft edits.");
      setNotice("");
      return;
    }
    if (key === "" || draftEdit.activityDate.trim() === "") {
      setError("Enter an activity key and date before saving draft edits.");
      setNotice("");
      return;
    }
    let details: FarmActivityDetails;
    try {
      details = farmActivityDetailsFromForm(
        draftEdit.details,
        draftEdit.activityDate.trim(),
      );
    } catch (caught: unknown) {
      setError(errorMessage(caught));
      setNotice("");
      return;
    }
    const input: FarmActivityEditFields = {
      plotId: draftEdit.plotId.trim() || null,
      cropCycleId: draftEdit.cropCycleId.trim() || null,
      activityType: draftEdit.activityType,
      activityDate: draftEdit.activityDate.trim(),
      description: draftEdit.description.trim() || null,
      evidenceRefs: draftEdit.evidence
        .split(",")
        .map((value) => value.trim())
        .filter(Boolean),
    };
    const ok = await run(
      () =>
        editFarmActivity(
          actor,
          organizationId,
          key,
          input,
          details,
          reason,
          newIdempotencyKey(),
        ),
      "Farm activity draft updated.",
    );
    if (ok) setDraftEdit(null);
  }
  async function onTransition(
    event: { preventDefault(): void },
    kind:
      "submit" | "verify" | "reject" | "rework" | "publish" | "close_exception",
    targetActivityKey: string,
  ) {
    event.preventDefault();
    if (!actor || organizationId === "" || targetActivityKey.trim() === "")
      return;
    const key = targetActivityKey.trim();
    const reason = reviewReason.trim();
    const idem = newIdempotencyKey();
    if (kind === "submit")
      await run(
        () => submitFarmActivity(actor, organizationId, key, reason, idem),
        "Farm activity submitted.",
      );
    if (kind === "verify")
      await run(
        () => verifyFarmActivity(actor, organizationId, key, reason, idem),
        "Farm activity verified.",
      );
    if (kind === "reject")
      await run(
        () =>
          rejectFarmActivity(
            actor,
            organizationId,
            key,
            reason || "Review rejection",
            idem,
          ),
        "Farm activity rejected.",
      );
    if (kind === "rework")
      await run(
        () =>
          requestFarmActivityRework(
            actor,
            organizationId,
            key,
            reason || "Requested correction",
            idem,
          ),
        "Farm activity returned for rework.",
      );
    if (kind === "publish")
      await run(
        () => publishFarmActivity(actor, organizationId, key, reason, idem),
        "Farm activity published.",
      );
    if (kind === "close_exception")
      await run(
        () =>
          closeFarmActivityException(
            actor,
            organizationId,
            key,
            reason || "Exception closed",
            idem,
          ),
        "Farm activity exception closed.",
      );
  }

  const draftEditActivity =
    draftEdit === null
      ? null
      : (farmActivity.find(
          (activity) => activity.activity_key === draftEdit.activityKey,
        ) ?? null);
  const draftEditAvailable =
    draftEditActivity !== null && isDraftFarmActivity(draftEditActivity);

  return (
    <>
      {organizations.length > 0 ? (
        <section aria-labelledby="farm-organization-heading">
          <h3 id="farm-organization-heading">Farm scope</h3>
          <label htmlFor="farm-organization">Organization</label>
          <select
            id="farm-organization"
            value={organizationId}
            onChange={(event) => setOrganizationId(event.target.value)}
          >
            {organizations.map((organization) => (
              <option key={organization.id} value={organization.id}>
                {organization.name}
              </option>
            ))}
          </select>
        </section>
      ) : null}

      {canManage ? (
        <section aria-labelledby="farm-activity-create-heading">
          <h3 id="farm-activity-create-heading">Create farm activity</h3>
          <form onSubmit={onCreate}>
            <label htmlFor="farm-activity-key">Activity key</label>
            <input
              id="farm-activity-key"
              value={activityKey}
              onChange={(event) => setActivityKey(event.target.value)}
              required
            />
            <label htmlFor="farm-activity-location">Location</label>
            <select
              id="farm-activity-location"
              value={locationId}
              onChange={(event) => setLocationId(event.target.value)}
              required
            >
              {locations.length === 0 ? (
                <option value="">No locations available</option>
              ) : (
                locations.map((location) => (
                  <option key={location.id} value={location.id}>
                    {location.name}
                  </option>
                ))
              )}
            </select>
            <label htmlFor="farm-activity-type">Activity type</label>
            <select
              id="farm-activity-type"
              value={variantKey(activityType)}
              onChange={(event) =>
                setActivityType(typeValue(event.target.value))
              }
            >
              {FARM_ACTIVITY_TYPES.map((type) => (
                <option key={type} value={type}>
                  {type}
                </option>
              ))}
            </select>
            <label htmlFor="farm-activity-date">Activity date</label>
            <input
              id="farm-activity-date"
              type="date"
              value={activityDate}
              onChange={(event) => setActivityDate(event.target.value)}
              required
            />
            <label htmlFor="farm-activity-description">Description</label>
            <textarea
              id="farm-activity-description"
              value={description}
              onChange={(event) => setDescription(event.target.value)}
            />
            <label htmlFor="farm-activity-evidence">
              Evidence refs (comma separated)
            </label>
            <input
              id="farm-activity-evidence"
              value={evidence}
              onChange={(event) => setEvidence(event.target.value)}
            />
            <FarmActivityDetailsFields
              idPrefix="farm-activity"
              values={createDetails}
              onChange={setCreateDetails}
              disabled={busy}
            />
            <button type="submit" disabled={busy || locationId === ""}>
              Create draft
            </button>
          </form>
        </section>
      ) : null}

      {canManage || canReview ? (
        <section aria-labelledby="farm-activity-actions-heading">
          <h3 id="farm-activity-actions-heading">Farm activity actions</h3>
          <label htmlFor="farm-review-reason">Reason / evidence note</label>
          <input
            id="farm-review-reason"
            value={reviewReason}
            onChange={(event) => setReviewReason(event.target.value)}
          />
          {farmActivity.length === 0 ? (
            <p>No activity to review.</p>
          ) : (
            <ul>
              {farmActivity.map((activity) => (
                <li key={activity.activity_key}>
                  <strong>{activity.activity_key}</strong> —{" "}
                  {statusKey(activity.status)}
                  {canManage ? (
                    <>
                      <button
                        type="button"
                        disabled={busy || !isDraftFarmActivity(activity)}
                        onClick={() => {
                          startDraftEdit(activity);
                        }}
                      >
                        Edit draft
                      </button>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={(event) => {
                          void onTransition(
                            event,
                            "submit",
                            activity.activity_key,
                          );
                        }}
                      >
                        Submit
                      </button>
                    </>
                  ) : null}
                  {canReview ? (
                    <>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={(event) => {
                          void onTransition(
                            event,
                            "verify",
                            activity.activity_key,
                          );
                        }}
                      >
                        Verify
                      </button>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={(event) => {
                          void onTransition(
                            event,
                            "reject",
                            activity.activity_key,
                          );
                        }}
                      >
                        Reject
                      </button>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={(event) => {
                          void onTransition(
                            event,
                            "rework",
                            activity.activity_key,
                          );
                        }}
                      >
                        Request rework
                      </button>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={(event) => {
                          void onTransition(
                            event,
                            "publish",
                            activity.activity_key,
                          );
                        }}
                      >
                        Publish
                      </button>
                      <button
                        type="button"
                        disabled={busy}
                        onClick={(event) => {
                          void onTransition(
                            event,
                            "close_exception",
                            activity.activity_key,
                          );
                        }}
                      >
                        Close exception
                      </button>
                    </>
                  ) : null}
                </li>
              ))}
            </ul>
          )}
        </section>
      ) : null}

      {canManage && draftEdit ? (
        <section aria-labelledby="farm-activity-edit-heading">
          <h3 id="farm-activity-edit-heading">Edit draft farm activity</h3>
          <p>
            <strong>{draftEdit.activityKey}</strong> — only Draft records can
            be edited. Existing status and review workflow are preserved. Use
            the Reason / evidence note field above; a reason is required.
          </p>
          {!draftEditAvailable ? (
            <p role="status">
              Only draft farm activity records can be edited. Reload or choose
              another draft.
            </p>
          ) : null}
          <form onSubmit={onEditDraft}>
            <label htmlFor="farm-activity-edit-type">Activity type</label>
            <select
              id="farm-activity-edit-type"
              value={variantKey(draftEdit.activityType)}
              onChange={(event) =>
                setDraftEdit({
                  ...draftEdit,
                  activityType: typeValue(event.target.value),
                })
              }
              disabled={busy}
            >
              {FARM_ACTIVITY_TYPES.map((type) => (
                <option key={type} value={type}>
                  {type}
                </option>
              ))}
            </select>
            <label htmlFor="farm-activity-edit-date">Activity date</label>
            <input
              id="farm-activity-edit-date"
              type="date"
              value={draftEdit.activityDate}
              onChange={(event) =>
                setDraftEdit({ ...draftEdit, activityDate: event.target.value })
              }
              disabled={busy}
              required
            />
            <label htmlFor="farm-activity-edit-plot-id">
              Plot ID (optional)
            </label>
            <input
              id="farm-activity-edit-plot-id"
              value={draftEdit.plotId}
              onChange={(event) =>
                setDraftEdit({ ...draftEdit, plotId: event.target.value })
              }
              disabled={busy}
            />
            <label htmlFor="farm-activity-edit-crop-cycle-id">
              Crop cycle ID (optional)
            </label>
            <input
              id="farm-activity-edit-crop-cycle-id"
              value={draftEdit.cropCycleId}
              onChange={(event) =>
                setDraftEdit({ ...draftEdit, cropCycleId: event.target.value })
              }
              disabled={busy}
            />
            <label htmlFor="farm-activity-edit-description">
              Description
            </label>
            <textarea
              id="farm-activity-edit-description"
              value={draftEdit.description}
              onChange={(event) =>
                setDraftEdit({
                  ...draftEdit,
                  description: event.target.value,
                })
              }
              disabled={busy}
            />
            <label htmlFor="farm-activity-edit-evidence">
              Evidence refs (comma separated)
            </label>
            <input
              id="farm-activity-edit-evidence"
              value={draftEdit.evidence}
              onChange={(event) =>
                setDraftEdit({ ...draftEdit, evidence: event.target.value })
              }
              disabled={busy}
            />
            <FarmActivityDetailsFields
              idPrefix="farm-activity-edit"
              values={draftEdit.details}
              onChange={(details) => setDraftEdit({ ...draftEdit, details })}
              disabled={busy}
            />
            <button type="submit" disabled={busy || !draftEditAvailable}>
              Save draft edit
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() => setDraftEdit(null)}
            >
              Cancel
            </button>
          </form>
        </section>
      ) : null}

      <FarmOperationsScreenView
        farmActivity={farmActivity}
        inventory={inventory}
        inventoryEvents={inventoryEvents}
        harvest={harvest}
        batches={batches}
        traceability={traceability}
        audit={audit}
        canManage={canManage}
        canReview={canReview}
        busy={busy}
        error={error}
        notice={notice}
      />
    </>
  );
}
