import { describe, expect, it } from "vitest";

import type {
  CoreError,
  Farm,
  KokonutCoreActor,
  Location,
  Organization,
} from "@kokonut/icp-client";

import {
  CoreErrorFailure,
  countFarmsByLocation,
  createFarmAtLocation,
  createLocationWithFarm,
  describeCoreError,
  idempotencyKeyFor,
  listFarms,
  listLocations,
  listOrganizations,
  newIdempotencyKey,
} from "./locationSetupData";

function organization(id: string, name: string): Organization {
  return { id, name, owner: {} as Organization["owner"], created_at_ns: 0n };
}

function location(id: string, organizationId: string, slug: string): Location {
  return {
    id,
    organization_id: organizationId,
    name: slug,
    slug,
    country: "Rwanda",
    region: "Western",
    sub_region: [],
    timezone: "Africa/Kigali",
    latitude: -1.9,
    longitude: 29.3,
    created_at_ns: 0n,
  };
}

function farm(id: string, organizationId: string, locationId: string, slug: string): Farm {
  return {
    id,
    organization_id: organizationId,
    location_id: locationId,
    name: slug,
    slug,
    created_at_ns: 0n,
  };
}

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

describe("caller-scoped registry reads", () => {
  it("follows organization cursors to the end", async () => {
    const first = organization("org-1", "Adelphi");
    const second = organization("org-2", "Kisumu");
    const actor = actorWith({
      list_my_organizations: async (cursor: [] | [string]) => {
        if (cursor.length === 0) {
          return {
            Ok: { entries: [first], next_after_organization_id: ["org-2"], scanned: 1 },
          };
        }
        return { Ok: { entries: [second], next_after_organization_id: [], scanned: 1 } };
      },
    });

    await expect(listOrganizations(actor)).resolves.toEqual([first, second]);
  });

  it("follows location cursors within one organization", async () => {
    const first = location("loc-1", "org-1", "one");
    const second = location("loc-2", "org-1", "two");
    const actor = actorWith({
      list_my_locations: async (_organization: string, cursor: [] | [string]) => {
        if (cursor.length === 0) {
          return {
            Ok: { entries: [first], next_after_location_id: ["loc-2"], scanned: 1 },
          };
        }
        return { Ok: { entries: [second], next_after_location_id: [], scanned: 1 } };
      },
    });

    await expect(listLocations(actor, "org-1")).resolves.toEqual([first, second]);
  });

  it("follows farm cursors within one organization", async () => {
    const first = farm("farm-1", "org-1", "loc-1", "one");
    const second = farm("farm-2", "org-1", "loc-1", "two");
    const actor = actorWith({
      list_my_farms: async (_organization: string, cursor: [] | [string]) => {
        if (cursor.length === 0) {
          return { Ok: { entries: [first], next_after_farm_id: ["farm-2"], scanned: 1 } };
        }
        return { Ok: { entries: [second], next_after_farm_id: [], scanned: 1 } };
      },
    });

    await expect(listFarms(actor, "org-1")).resolves.toEqual([first, second]);
  });

  it("refuses a repeated cursor instead of looping forever", async () => {
    const actor = actorWith({
      list_my_organizations: async () => ({
        Ok: { entries: [], next_after_organization_id: ["same"], scanned: 0 },
      }),
    });

    await expect(listOrganizations(actor)).rejects.toThrow("repeated pagination cursor");
  });

  it("turns a Candid error into a failure the UI can show", async () => {
    const actor = actorWith({
      list_my_locations: async () => ({ Err: { NotFound: null } }),
    });

    await expect(listLocations(actor, "org-1")).rejects.toBeInstanceOf(CoreErrorFailure);
  });
});

describe("registry writes", () => {
  it("maps the setup form into the atomic request and trims text", async () => {
    const created = {
      location: location("loc-1", "org-1", "adelphi"),
      farm: farm("farm-1", "org-1", "loc-1", "adelphi-farm"),
    };
    let captured: { input: unknown; key: string } | null = null;
    const actor = actorWith({
      create_my_location_with_farm: async (input: unknown, key: string) => {
        captured = { input, key };
        return { Ok: created };
      },
    });

    const result = await createLocationWithFarm(
      actor,
      "org-1",
      {
        name: " Adelphi ",
        slug: " adelphi ",
        country: " Rwanda ",
        region: " Western ",
        subRegion: "   ",
        timezone: " Africa/Kigali ",
        latitude: -1.9,
        longitude: 29.3,
      },
      { name: " Adelphi Farm ", slug: " adelphi-farm " },
      "setup-key-0001",
    );

    expect(result).toEqual(created);
    expect(captured).not.toBeNull();
    const input = captured!.input as {
      location: { name: string; slug: string; sub_region: [] | [string] };
      farm: { name: string; slug: string };
    };
    expect(input.location.name).toBe("Adelphi");
    expect(input.location.slug).toBe("adelphi");
    expect(input.location.sub_region).toEqual([]);
    expect(input.farm).toEqual({ name: "Adelphi Farm", slug: "adelphi-farm" });
    expect(captured!.key).toBe("setup-key-0001");
  });

  it("keeps a non-empty sub-region as a Candid optional", async () => {
    let captured: { sub_region: [] | [string] } | null = null;
    const actor = actorWith({
      create_my_location_with_farm: async (input: { location: { sub_region: [] | [string] } }) => {
        captured = input.location;
        return {
          Ok: {
            location: location("loc-1", "org-1", "adelphi"),
            farm: farm("farm-1", "org-1", "loc-1", "farm"),
          },
        };
      },
    });

    await createLocationWithFarm(
      actor,
      "org-1",
      {
        name: "Adelphi",
        slug: "adelphi",
        country: "Rwanda",
        region: "Western",
        subRegion: " Nyamasheke ",
        timezone: "Africa/Kigali",
        latitude: -1.9,
        longitude: 29.3,
      },
      { name: "Farm", slug: "farm" },
      "setup-key-0002",
    );

    expect(captured).not.toBeNull();
    expect(captured!.sub_region).toEqual(["Nyamasheke"]);
  });

  it("maps the existing-location farm request", async () => {
    let captured: { input: unknown; key: string } | null = null;
    const created = farm("farm-1", "org-1", "loc-1", "farm");
    const actor = actorWith({
      create_my_farm: async (input: unknown, key: string) => {
        captured = { input, key };
        return { Ok: created };
      },
    });

    await expect(
      createFarmAtLocation(
        actor,
        "org-1",
        "loc-1",
        { name: " Farm ", slug: " farm " },
        "farm-key-0001",
      ),
    ).resolves.toEqual(created);
    expect(captured).toEqual({
      input: {
        organization_id: "org-1",
        location_id: "loc-1",
        name: "Farm",
        slug: "farm",
      },
      key: "farm-key-0001",
    });
  });

  it("surfaces a canister write error", async () => {
    const actor = actorWith({
      create_my_farm: async () => ({ Err: { AlreadyExists: null } }),
    });

    await expect(
      createFarmAtLocation(actor, "org-1", "loc-1", { name: "Farm", slug: "farm" }, "key"),
    ).rejects.toBeInstanceOf(CoreErrorFailure);
  });
});

describe("idempotency keys", () => {
  it("reuses a key only for the same request", () => {
    const first = idempotencyKeyFor(null, { location: "adelphi", farm: "farm" });
    expect(first.key).toMatch(/^setup-[0-9a-f-]{36}$/);

    expect(idempotencyKeyFor(first, { location: "adelphi", farm: "farm" })).toBe(first);
    const changed = idempotencyKeyFor(first, { location: "adelphi", farm: "other" });
    expect(changed.key).not.toBe(first.key);
  });

  it("generates a key with the canister's allowed shape", () => {
    expect(newIdempotencyKey()).toMatch(/^setup-[0-9a-f-]{36}$/);
  });
});

describe("farm counts", () => {
  it("counts farms per location without another canister call", () => {
    const farms = [
      farm("farm-1", "org-1", "loc-1", "one"),
      farm("farm-2", "org-1", "loc-1", "two"),
      farm("farm-3", "org-1", "loc-2", "three"),
    ];

    const counts = countFarmsByLocation(farms);

    expect(counts.get("loc-1")).toBe(2);
    expect(counts.get("loc-2")).toBe(1);
    expect(counts.get("loc-3")).toBeUndefined();
  });
});

describe("error messages", () => {
  it("names each Candid error", () => {
    const cases: Array<[CoreError, string]> = [
      [{ AnonymousCaller: null }, "not authenticated"],
      [{ NotFound: null }, "not found"],
      [{ AlreadyExists: null }, "already exists"],
      [{ IdempotencyConflict: null }, "conflicts"],
      [{ InvalidInput: "slug is invalid" }, "slug is invalid"],
      [{ StorageError: null }, "could not complete"],
      [{ UnsupportedRecordVersion: 7 }, "version 7"],
    ];

    for (const [error, expected] of cases) {
      expect(describeCoreError(error)).toContain(expected);
    }
  });
});