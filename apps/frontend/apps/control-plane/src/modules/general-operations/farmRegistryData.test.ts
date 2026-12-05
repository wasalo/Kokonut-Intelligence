import { describe, expect, it } from "vitest";

import type { KokonutCoreActor, Location } from "@kokonut/icp-client";

import { CoreErrorFailure } from "./locationSetupData";
import { createLocation } from "./farmRegistryData";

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

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

describe("creating a location", () => {
  it("maps and trims the form, with an empty sub-region as Candid null", async () => {
    const created = location("loc-1", "org-1", "adelphi");
    let captured: { input: unknown; key: string } | null = null;
    const actor = actorWith({
      create_my_location: async (input: unknown, key: string) => {
        captured = { input, key };
        return { Ok: created };
      },
    });

    await expect(
      createLocation(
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
        "loc-key-0001",
      ),
    ).resolves.toEqual(created);

    expect(captured).toEqual({
      input: {
        organization_id: "org-1",
        name: "Adelphi",
        slug: "adelphi",
        country: "Rwanda",
        region: "Western",
        sub_region: [],
        timezone: "Africa/Kigali",
        latitude: -1.9,
        longitude: 29.3,
      },
      key: "loc-key-0001",
    });
  });

  it("keeps a non-empty sub-region as a Candid optional", async () => {
    let captured: { sub_region: [] | [string] } | null = null;
    const actor = actorWith({
      create_my_location: async (input: { sub_region: [] | [string] }) => {
        captured = input;
        return { Ok: location("loc-1", "org-1", "adelphi") };
      },
    });

    await createLocation(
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
      "loc-key-0002",
    );

    expect(captured).not.toBeNull();
    expect(captured!.sub_region).toEqual(["Nyamasheke"]);
  });

  it("surfaces a canister write error", async () => {
    const actor = actorWith({
      create_my_location: async () => ({ Err: { AlreadyExists: null } }),
    });

    await expect(
      createLocation(
        actor,
        "org-1",
        {
          name: "Adelphi",
          slug: "adelphi",
          country: "Rwanda",
          region: "Western",
          subRegion: "",
          timezone: "Africa/Kigali",
          latitude: -1.9,
          longitude: 29.3,
        },
        "loc-key-0003",
      ),
    ).rejects.toBeInstanceOf(CoreErrorFailure);
  });
});