export interface FieldRegistryOrganization {
  id: string;
  name: string;
  owner: string;
}

export interface FieldRegistryLocation {
  id: string;
  name: string;
}

export interface FieldRegistryFarm {
  id: string;
  location_id: string;
  name: string;
}

export interface CachedRegistryScope {
  locations: FieldRegistryLocation[];
  farms: FieldRegistryFarm[];
}

export interface FieldRegistryCache {
  organizations: FieldRegistryOrganization[];
  scopes: Record<string, CachedRegistryScope>;
}

export function isRecordedOwner(
  organization: FieldRegistryOrganization,
  principal: string,
): boolean {
  return organization.owner === principal;
}

function cacheKey(principal: string): string {
  return `kokonut-icp-field-registry:${principal}`;
}

export function emptyFieldRegistryCache(): FieldRegistryCache {
  return { organizations: [], scopes: {} };
}

export function loadFieldRegistryCache(
  storage: Storage,
  principal: string,
): FieldRegistryCache {
  const raw = storage.getItem(cacheKey(principal));
  if (raw === null) {
    return emptyFieldRegistryCache();
  }
  try {
    const parsed = JSON.parse(raw) as Partial<FieldRegistryCache>;
    return {
      organizations: Array.isArray(parsed.organizations) ? parsed.organizations : [],
      scopes:
        parsed.scopes !== null && typeof parsed.scopes === "object" ? parsed.scopes : {},
    };
  } catch {
    return emptyFieldRegistryCache();
  }
}

export function saveFieldRegistryCache(
  storage: Storage,
  principal: string,
  cache: FieldRegistryCache,
): void {
  storage.setItem(cacheKey(principal), JSON.stringify(cache));
}

// Cache only what the offline form renders. The full organization/location/
// farm records contain BigInt timestamps and Principal objects, which are not
// JSON values and must not be treated as a browser-storage format.
export function cacheOrganizations(
  storage: Storage,
  principal: string,
  organizations: Array<{ id: string; name: string; owner: string | { toText(): string } }>,
): FieldRegistryCache {
  const cache = loadFieldRegistryCache(storage, principal);
  const next = {
    ...cache,
    organizations: organizations.map(({ id, name, owner }) => ({
      id,
      name,
      owner: typeof owner === "string" ? owner : owner.toText(),
    })),
  };
  saveFieldRegistryCache(storage, principal, next);
  return next;
}

export function cacheRegistryScope(
  storage: Storage,
  principal: string,
  organizationId: string,
  scope: CachedRegistryScope,
): FieldRegistryCache {
  const cache = loadFieldRegistryCache(storage, principal);
  const next = {
    ...cache,
    scopes: {
      ...cache.scopes,
      [organizationId]: {
        locations: scope.locations.map(({ id, name }) => ({ id, name })),
        farms: scope.farms.map(({ id, location_id, name }) => ({ id, location_id, name })),
      },
    },
  };
  saveFieldRegistryCache(storage, principal, next);
  return next;
}

export function cachedRegistryScope(
  cache: FieldRegistryCache,
  organizationId: string,
): CachedRegistryScope {
  return cache.scopes[organizationId] ?? { locations: [], farms: [] };
}
