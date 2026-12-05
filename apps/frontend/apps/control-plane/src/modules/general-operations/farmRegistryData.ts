import type {
  KokonutCoreActor,
  Location,
  LocationInput,
} from "@kokonut/icp-client";

import { toCandidOpt, unwrap, type LocationSetupFields } from "./locationSetupData";

export {
  countFarmsByLocation,
  listFarms,
  listLocations,
  listOrganizations,
} from "./locationSetupData";

// A location without a farm is a valid registry record. This is deliberately
// separate from the atomic location+first-farm setup method: the registry
// screen can create a location first and add farms later.
export async function createLocation(
  actor: KokonutCoreActor,
  organizationId: string,
  fields: LocationSetupFields,
  idempotencyKey: string,
): Promise<Location> {
  const subRegion = fields.subRegion.trim();
  const input: LocationInput = {
    organization_id: organizationId,
    name: fields.name.trim(),
    slug: fields.slug.trim(),
    country: fields.country.trim(),
    region: fields.region.trim(),
    sub_region: toCandidOpt(subRegion === "" ? null : subRegion),
    timezone: fields.timezone.trim(),
    latitude: fields.latitude,
    longitude: fields.longitude,
  };
  return unwrap(await actor.create_my_location(input, idempotencyKey));
}

export { createFarmAtLocation } from "./locationSetupData";