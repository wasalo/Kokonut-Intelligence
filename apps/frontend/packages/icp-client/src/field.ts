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
  EdgeProtocol,
  EdgeReceiptStatus,
  EncryptionAlgorithm,
  PruneDecision,
  StorageProviderKind,
  SyncStatus,
} from "./generated/kokonut_field";
export type {
  ConsentGrant,
  ConsentInput,
  ConsentRecord,
  ConsentRevokeInput,
  DeviceActionInput,
  DeviceInput,
  BlobManifest,
  DeviceRegistration,
  EdgeEnvelope,
  EdgeReceipt,
  EncryptionMetadata,
  EvidenceRecord,
  EvidenceRecordEnvelope,
  EvidenceRecordInput,
  FieldAuditEntry,
  FieldAuditPage,
  FieldCanisterError,
  OfflineCapture,
  RetentionPolicy,
  StorageProviderConfig,
  StorageProviderInput,
  SyncBatch,
  SyncReceipt,
} from "./generated/kokonut_field";