import type {
  CoreError,
  Farm,
  FarmInput,
  KokonutCoreActor,
  Location,
  LocationFarmSetup,
  LocationFarmSetupInput,
  Organization,
} from "@kokonut/icp-client";

// The canister caps a page at 100. Asking for the maximum keeps the number of
// round trips small; the loop below still follows the cursor to the end.
export const REGISTRY_PAGE_SIZE = 100;

export class CoreErrorFailure extends Error {
  readonly core: CoreError;

  constructor(core: CoreError) {
    super(describeCoreError(core));
    this.name = "CoreErrorFailure";
    this.core = core;
  }
}

export function describeCoreError(error: CoreError): string {
  if ("InvalidInput" in error) {
    return error.InvalidInput;
  }
  if ("UnsupportedRecordVersion" in error) {
    return `This record uses unsupported storage version ${error.UnsupportedRecordVersion}.`;
  }
  if ("AnonymousCaller" in error) {
    return "Your ICP session is not authenticated. Sign in again.";
  }
  if ("NotFound" in error) {
    return "The organization or record was not found, or you do not have access to it.";
  }
  if ("AlreadyExists" in error) {
    return "A location or farm with that slug already exists in this organization.";
  }
  if ("IdempotencyConflict" in error) {
    return "This setup request conflicts with an earlier one. Start a new attempt.";
  }
  return "The canister could not complete the request. Try again.";
}

export function unwrap<T>(result: { Ok: T } | { Err: CoreError }): T {
  if ("Err" in result) {
    throw new CoreErrorFailure(result.Err);
  }
  return result.Ok;
}

export function toCandidOpt<T>(value: T | null): [] | [T] {
  return value === null ? [] : [value];
}

export function fromCandidOpt<T>(value: [] | [T]): T | null {
  return value.length === 0 ? null : value[0];
}

export async function collectPages<T, C>(
  fetchPage: (cursor: C | null) => Promise<{ entries: T[]; next: C | null }>,
): Promise<T[]> {
  const entries: T[] = [];
  const seenCursors = new Set<C>();
  let cursor: C | null = null;

  do {
    if (cursor !== null) {
      if (seenCursors.has(cursor)) {
        throw new Error("The canister returned a repeated pagination cursor.");
      }
      seenCursors.add(cursor);
    }
    const page = await fetchPage(cursor);
    entries.push(...page.entries);
    cursor = page.next;
  } while (cursor !== null);

  return entries;
}

export async function listOrganizations(actor: KokonutCoreActor): Promise<Organization[]> {
  return collectPages<Organization, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_my_organizations(toCandidOpt(cursor), toCandidOpt(REGISTRY_PAGE_SIZE)),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_organization_id),
    };
  });
}

export async function listLocations(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Location[]> {
  return collectPages<Location, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_my_locations(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_location_id),
    };
  });
}

export async function listFarms(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<Farm[]> {
  return collectPages<Farm, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_my_farms(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries,
      next: fromCandidOpt(page.next_after_farm_id),
    };
  });
}

export function countFarmsByLocation(farms: Farm[]): Map<string, number> {
  const counts = new Map<string, number>();
  for (const farm of farms) {
    counts.set(farm.location_id, (counts.get(farm.location_id) ?? 0) + 1);
  }
  return counts;
}

export interface LocationSetupFields {
  name: string;
  slug: string;
  country: string;
  region: string;
  subRegion: string;
  timezone: string;
  latitude: number;
  longitude: number;
}

export interface FarmSetupFields {
  name: string;
  slug: string;
}

export async function createLocationWithFarm(
  actor: KokonutCoreActor,
  organizationId: string,
  location: LocationSetupFields,
  farm: FarmSetupFields,
  idempotencyKey: string,
): Promise<LocationFarmSetup> {
  const subRegion = location.subRegion.trim();
  const input: LocationFarmSetupInput = {
    location: {
      organization_id: organizationId,
      name: location.name.trim(),
      slug: location.slug.trim(),
      country: location.country.trim(),
      region: location.region.trim(),
      sub_region: toCandidOpt(subRegion === "" ? null : subRegion),
      timezone: location.timezone.trim(),
      latitude: location.latitude,
      longitude: location.longitude,
    },
    farm: {
      name: farm.name.trim(),
      slug: farm.slug.trim(),
    },
  };
  return unwrap(await actor.create_my_location_with_farm(input, idempotencyKey));
}

export async function createFarmAtLocation(
  actor: KokonutCoreActor,
  organizationId: string,
  locationId: string,
  farm: FarmSetupFields,
  idempotencyKey: string,
): Promise<Farm> {
  const input: FarmInput = {
    organization_id: organizationId,
    location_id: locationId,
    name: farm.name.trim(),
    slug: farm.slug.trim(),
  };
  return unwrap(await actor.create_my_farm(input, idempotencyKey));
}

export interface IdempotencyAttempt {
  fingerprint: string;
  key: string;
}

export function newIdempotencyKey(): string {
  return `setup-${globalThis.crypto.randomUUID()}`;
}

// A retry after a timeout must reuse the key only when the request is the
// same. A changed payload is a new request and needs a new key; reusing the
// old one would be an IdempotencyConflict rather than a new record.
export function idempotencyKeyFor(
  previous: IdempotencyAttempt | null,
  payload: unknown,
): IdempotencyAttempt {
  const fingerprint = JSON.stringify(payload);
  if (previous !== null && previous.fingerprint === fingerprint) {
    return previous;
  }
  return { fingerprint, key: newIdempotencyKey() };
}