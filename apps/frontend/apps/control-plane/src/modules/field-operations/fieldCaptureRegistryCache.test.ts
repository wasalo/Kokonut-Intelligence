import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type { Farm, Location, Organization } from "@kokonut/icp-client";

import {
  cacheOrganizations,
  cachedRegistryScope,
  cacheRegistryScope,
  emptyFieldRegistryCache,
  isRecordedOwner,
  loadFieldRegistryCache,
} from "./fieldCaptureRegistryCache";

function memoryStorage(): Storage {
  const values = new Map<string, string>();
  return {
    get length() {
      return values.size;
    },
    clear: () => values.clear(),
    getItem: (key) => values.get(key) ?? null,
    key: (index) => [...values.keys()][index] ?? null,
    removeItem: (key) => {
      values.delete(key);
    },
    setItem: (key, value) => {
      values.set(key, value);
    },
  };
}

const owner = Principal.selfAuthenticating(new Uint8Array([1]));
const other = Principal.selfAuthenticating(new Uint8Array([2]));
const organization: Organization = {
  id: "org-1",
  name: "Adelphi",
  owner,
  created_at_ns: 0n,
};
const location: Location = {
  id: "loc-1",
  organization_id: "org-1",
  name: "Adelphi",
  slug: "adelphi",
  country: "Rwanda",
  region: "Western",
  sub_region: [],
  timezone: "Africa/Kigali",
  latitude: -1.9,
  longitude: 29.3,
  created_at_ns: 0n,
};
const farm: Farm = {
  id: "farm-1",
  organization_id: "org-1",
  location_id: "loc-1",
  name: "Adelphi Farm",
  slug: "adelphi-farm",
  created_at_ns: 0n,
};

describe("field registry cache", () => {
  it("returns an empty cache for a new or malformed principal entry", () => {
    const storage = memoryStorage();
    expect(loadFieldRegistryCache(storage, "alice")).toEqual(emptyFieldRegistryCache());
    storage.setItem("kokonut-icp-field-registry:alice", "not-json");
    expect(loadFieldRegistryCache(storage, "alice")).toEqual(emptyFieldRegistryCache());
  });

  it("persists organizations and location/farm scopes per principal", () => {
    const storage = memoryStorage();
    cacheOrganizations(storage, "alice", [organization]);
    cacheRegistryScope(storage, "alice", "org-1", { locations: [location], farms: [farm] });

    const loaded = loadFieldRegistryCache(storage, "alice");
    expect(loaded.organizations).toEqual([
      { id: "org-1", name: "Adelphi", owner: owner.toText() },
    ]);
    expect(cachedRegistryScope(loaded, "org-1")).toEqual({
      locations: [{ id: "loc-1", name: "Adelphi" }],
      farms: [{ id: "farm-1", location_id: "loc-1", name: "Adelphi Farm" }],
    });
    expect(loadFieldRegistryCache(storage, "bob")).toEqual(emptyFieldRegistryCache());
    expect(cachedRegistryScope(loaded, "org-missing")).toEqual({ locations: [], farms: [] });
  });

  it("distinguishes the recorded owner from a review-only member", () => {
    const cached = cacheOrganizations(memoryStorage(), "alice", [organization]);
    expect(isRecordedOwner(cached.organizations[0], owner.toText())).toBe(true);
    expect(isRecordedOwner(cached.organizations[0], other.toText())).toBe(false);
  });

  it("updates one scope without discarding another", () => {
    const storage = memoryStorage();
    cacheOrganizations(storage, "alice", [organization]);
    cacheRegistryScope(storage, "alice", "org-1", { locations: [location], farms: [farm] });
    cacheRegistryScope(storage, "alice", "org-2", { locations: [], farms: [] });

    const loaded = loadFieldRegistryCache(storage, "alice");
    expect(loaded.scopes["org-1"]).toEqual({
      locations: [{ id: "loc-1", name: "Adelphi" }],
      farms: [{ id: "farm-1", location_id: "loc-1", name: "Adelphi Farm" }],
    });
    expect(loaded.scopes["org-2"]).toEqual({ locations: [], farms: [] });
    expect(other.toText()).not.toBe(owner.toText());
  });
});
