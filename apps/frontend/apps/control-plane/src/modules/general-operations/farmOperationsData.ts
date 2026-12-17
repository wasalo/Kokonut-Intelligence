import type {
  AuditEntry,
  AuditPage,
  Batch,
  FarmActivity,
  FarmActivityDetails,
  FarmActivityType,
  Harvest,
  InventoryEvent,
  InventoryItem,
  KokonutCoreActor,
  QuantityUnit,
  TraceabilityEvent,
} from "@kokonut/icp-client";

import {
  collectPages,
  fromCandidOpt,
  REGISTRY_PAGE_SIZE,
  toCandidOpt,
  unwrap,
} from "./locationSetupData";

export type {
  AuditEntry,
  AuditPage,
  Batch,
  FarmActivity,
  FarmActivityDetails,
  FarmActivityType,
  Harvest,
  InventoryEvent,
  InventoryItem,
  QuantityUnit,
  TraceabilityEvent,
};

export const FARM_ACTIVITY_TYPES = [
  "Planting",
  "Weeding",
  "Irrigation",
  "Pruning",
  "Spraying",
  "Harvesting",
  "Transport",
  "Storage",
  "Maintenance",
  "Input",
  "Loss",
  "Sales",
  "Expense",
  "Labor",
  "Other",
] as const;

export const QUANTITY_UNITS = [
  "Kilogram",
  "Tonne",
  "Bag",
  "Bunch",
  "Liter",
  "Gram",
  "Unit",
] as const;

export function variantKey(value: object): string {
  const keys = Object.keys(value);
  return keys[0] ?? "Unknown";
}

export function unitLabel(unit: QuantityUnit): string {
  return variantKey(unit);
}
export function activityTypeLabel(activityType: FarmActivityType): string {
  return variantKey(activityType);
}

export async function listFarmActivity(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<FarmActivity[]> {
  return collectPages<FarmActivity, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_farm_activity(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_activity_key),
    };
  });
}

export async function listInventory(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<InventoryItem[]> {
  return collectPages<InventoryItem, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_inventory_items(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_item_key),
    };
  });
}

export async function listInventoryEvents(
  actor: KokonutCoreActor,
  organizationId: string,
  itemKey?: string,
): Promise<InventoryEvent[]> {
  return collectPages<InventoryEvent, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_inventory_events(
        organizationId,
        toCandidOpt(itemKey ?? null),
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_event_key),
    };
  });
}

export async function listHarvest(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Harvest[]> {
  return collectPages<Harvest, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_harvest(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_harvest_key),
    };
  });
}

export async function listTraceability(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<TraceabilityEvent[]> {
  return collectPages<TraceabilityEvent, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_traceability_events(
        organizationId,
        [],
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_event_key),
    };
  });
}

export async function listFarmAudit(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<AuditEntry[]> {
  const entries: AuditEntry[] = [];
  let cursor: bigint | null = null;
  do {
    const page: AuditPage = unwrap(
      await actor.list_organization_audit(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    entries.push(
      ...page.entries.filter((entry) => entry.subject_kind === "farm_activity"),
    );
    cursor = fromCandidOpt(page.next_after_sequence);
  } while (cursor !== null);
  return entries;
}

export function emptyFarmActivityDetails(): FarmActivityDetails {
  return {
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
  };
}

export async function createFarmActivity(
  actor: KokonutCoreActor,
  organizationId: string,
  locationId: string,
  activityKey: string,
  activityType: FarmActivityType,
  activityDate: string,
  description: string,
  evidenceRefs: string[],
  idempotencyKey: string,
  details: FarmActivityDetails = emptyFarmActivityDetails(),
): Promise<FarmActivity> {
  return unwrap(
    await actor.create_farm_activity(
      {
        organization_id: organizationId,
        activity_key: activityKey.trim(),
        location_id: locationId,
        plot_id: [],
        crop_cycle_id: [],
        activity_type: activityType,
        activity_date: activityDate,
        description: toCandidOpt(description.trim() || null),
        evidence_refs: evidenceRefs
          .map((value) => value.trim())
          .filter(Boolean),
        source_record: [],
        source_version: [],
        details,
      },
      idempotencyKey,
    ),
  );
}
export interface FarmActivityEditFields {
  plotId: string | null;
  cropCycleId: string | null;
  activityType: FarmActivityType;
  activityDate: string;
  description: string | null;
  evidenceRefs: string[];
}

export async function editFarmActivity(
  actor: KokonutCoreActor,
  organizationId: string,
  activityKey: string,
  input: FarmActivityEditFields,
  details: FarmActivityDetails | null,
  reason: string,
  idempotencyKey: string,
): Promise<FarmActivity> {
  return unwrap(
    await actor.edit_farm_activity(
      organizationId,
      activityKey,
      toCandidOpt(input.plotId),
      toCandidOpt(input.cropCycleId),
      input.activityType,
      input.activityDate,
      toCandidOpt(input.description),
      input.evidenceRefs,
      toCandidOpt(details),
      reason,
      idempotencyKey,
    ),
  );
}
export async function submitFarmActivity(
  actor: KokonutCoreActor,
  organizationId: string,
  activityKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<FarmActivity> {
  return unwrap(
    await actor.submit_farm_activity(
      organizationId,
      activityKey,
      toCandidOpt(reason.trim() || null),
      idempotencyKey,
    ),
  );
}
export async function verifyFarmActivity(
  actor: KokonutCoreActor,
  organizationId: string,
  activityKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<FarmActivity> {
  return unwrap(
    await actor.verify_farm_activity(
      organizationId,
      activityKey,
      toCandidOpt(reason.trim() || null),
      idempotencyKey,
    ),
  );
}
export async function rejectFarmActivity(
  actor: KokonutCoreActor,
  organizationId: string,
  activityKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<FarmActivity> {
  return unwrap(
    await actor.reject_farm_activity(
      organizationId,
      activityKey,
      reason,
      idempotencyKey,
    ),
  );
}
export async function requestFarmActivityRework(
  actor: KokonutCoreActor,
  organizationId: string,
  activityKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<FarmActivity> {
  return unwrap(
    await actor.request_farm_activity_rework(
      organizationId,
      activityKey,
      reason,
      idempotencyKey,
    ),
  );
}
export async function publishFarmActivity(
  actor: KokonutCoreActor,
  organizationId: string,
  activityKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<FarmActivity> {
  return unwrap(
    await actor.publish_farm_activity(
      organizationId,
      activityKey,
      toCandidOpt(reason.trim() || null),
      idempotencyKey,
    ),
  );
}
export async function closeFarmActivityException(
  actor: KokonutCoreActor,
  organizationId: string,
  activityKey: string,
  reason: string,
  idempotencyKey: string,
): Promise<FarmActivity> {
  return unwrap(
    await actor.close_farm_activity_exception(
      organizationId,
      activityKey,
      reason,
      idempotencyKey,
    ),
  );
}

export async function listBatches(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Batch[]> {
  return collectPages<Batch, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_batches(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_batch_key),
    };
  });
}
