import {
  createActor,
  type Kokonut_field,
} from "./generated/kokonut_field";

export type KokonutFieldActor = Kokonut_field;

export function createKokonutFieldActor(
  canisterId: string,
  options: Parameters<typeof createActor>[1] = {},
): KokonutFieldActor {
  return createActor(canisterId, options);
}

export {
  ConsentStatus,
  DeviceStatus,
  SyncStatus,
} from "./generated/kokonut_field";
export type {
  ConsentGrant,
  ConsentInput,
  ConsentRecord,
  ConsentRevokeInput,
  DeviceActionInput,
  DeviceInput,
  DeviceRegistration,
  FieldAuditEntry,
  FieldAuditPage,
  FieldCanisterError,
  OfflineCapture,
  SyncBatch,
  SyncReceipt,
} from "./generated/kokonut_field";