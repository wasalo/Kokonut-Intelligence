import {
  DerivedKeyMaterial,
  DerivedPublicKey,
  EncryptedVetKey,
  TransportSecretKey,
} from "@icp-sdk/vetkeys";

import type {
  EncryptedObservationInput,
  EncryptedObservationPayload,
  KokonutCoreActor,
} from "@kokonut/icp-client";

import {
  toObservationRecord,
  type ObservationDraftFields,
  type ObservationRecord,
} from "./observationData";
import { unwrap } from "./locationSetupData";

const TEXT_ENCODER = new TextEncoder();
const TEXT_DECODER = new TextDecoder();
const SOURCE_KEY_DOMAIN = "kokonut-observation-payload-source-v1";
const ALGORITHM = "vetkd-aes256-gcm-v1";

const publicKeys = new WeakMap<KokonutCoreActor, Promise<Uint8Array>>();

export interface EncryptedSourcePayload {
  plaintextDigest: string;
  ciphertext: Uint8Array;
}

export interface PreparedEncryptedPayload extends EncryptedSourcePayload {
  payloadId: string;
}

export interface EncryptedObservationPayloadRecord {
  observationId: string;
  payloadId: string;
  algorithm: string;
  ciphertext: Uint8Array;
  plaintextDigest: string;
  ciphertextDigest: string;
}

function hex(bytes: Uint8Array): string {
  return [...bytes].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

export function observationPayloadKeyInput(
  organizationId: string,
  payloadId: string,
): Uint8Array {
  return TEXT_ENCODER.encode(`${organizationId}/${payloadId}`);
}

// Associated data binds the ciphertext to the tenant, payload id, plaintext
// digest and schema/version. It is authenticated but not encrypted.
export function observationPayloadAssociatedData(
  organizationId: string,
  payloadId: string,
  plaintextDigest: string,
): Uint8Array {
  return TEXT_ENCODER.encode(
    JSON.stringify([
      "kokonut-observation-payload-source-v1",
      organizationId,
      payloadId,
      plaintextDigest,
    ]),
  );
}

async function sha256Hex(bytes: Uint8Array): Promise<string> {
  const copy = new Uint8Array(bytes);
  return hex(new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", copy)));
}

export async function encryptObservationSourceWithKey(
  keyMaterial: DerivedKeyMaterial,
  organizationId: string,
  payloadId: string,
  source: string,
): Promise<EncryptedSourcePayload> {
  const trimmed = source.trim();
  if (trimmed === "") {
    throw new Error("The encrypted evidence source must not be empty.");
  }
  const plaintext = TEXT_ENCODER.encode(JSON.stringify({ v: 1, source: trimmed }));
  const plaintextDigest = await sha256Hex(plaintext);
  const associatedData = observationPayloadAssociatedData(
    organizationId,
    payloadId,
    plaintextDigest,
  );
  const ciphertext = await keyMaterial.encryptMessage(
    plaintext,
    SOURCE_KEY_DOMAIN,
    associatedData,
  );
  return { plaintextDigest, ciphertext };
}

export async function decryptObservationSourceWithKey(
  keyMaterial: DerivedKeyMaterial,
  organizationId: string,
  payload: { payloadId: string; plaintextDigest: string; ciphertext: Uint8Array },
): Promise<string> {
  const associatedData = observationPayloadAssociatedData(
    organizationId,
    payload.payloadId,
    payload.plaintextDigest,
  );
  const plaintext = await keyMaterial.decryptMessage(
    payload.ciphertext,
    SOURCE_KEY_DOMAIN,
    associatedData,
  );
  const actualDigest = await sha256Hex(plaintext);
  if (actualDigest !== payload.plaintextDigest.toLowerCase()) {
    throw new Error("The decrypted evidence does not match its plaintext digest.");
  }
  const decoded = JSON.parse(TEXT_DECODER.decode(plaintext)) as {
    v?: unknown;
    source?: unknown;
  };
  if (decoded.v !== 1 || typeof decoded.source !== "string") {
    throw new Error("The decrypted evidence payload has an unsupported shape.");
  }
  return decoded.source;
}

async function payloadPublicKey(actor: KokonutCoreActor): Promise<Uint8Array> {
  const cached = publicKeys.get(actor);
  if (cached !== undefined) {
    return cached;
  }
  const pending = (async () => unwrap(await actor.get_observation_payload_public_key()))();
  publicKeys.set(actor, pending);
  try {
    return await pending;
  } catch (error) {
    publicKeys.delete(actor);
    throw error;
  }
}

async function deriveVetKey(
  actor: KokonutCoreActor,
  organizationId: string,
  payloadId: string,
  transport: TransportSecretKey,
  encryptedKey: Uint8Array,
) {
  const derivedPublicKey = DerivedPublicKey.deserialize(await payloadPublicKey(actor));
  return EncryptedVetKey.deserialize(encryptedKey).decryptAndVerify(
    transport,
    derivedPublicKey,
    observationPayloadKeyInput(organizationId, payloadId),
  );
}

export async function encryptObservationPayloadForUpload(
  actor: KokonutCoreActor,
  organizationId: string,
  payloadId: string,
  source: string,
): Promise<EncryptedSourcePayload> {
  const transport = TransportSecretKey.random();
  const encryptedKey = unwrap(
    await actor.derive_observation_payload_key_for_upload(
      organizationId,
      payloadId,
      transport.publicKeyBytes(),
    ),
  );
  const vetKey = await deriveVetKey(actor, organizationId, payloadId, transport, encryptedKey);
  const keyMaterial = await vetKey.asDerivedKeyMaterial();
  return encryptObservationSourceWithKey(keyMaterial, organizationId, payloadId, source);
}

export async function prepareEncryptedObservationPayload(
  actor: KokonutCoreActor,
  organizationId: string,
  source: string,
): Promise<PreparedEncryptedPayload> {
  const payloadId = globalThis.crypto.randomUUID();
  const encrypted = await encryptObservationPayloadForUpload(
    actor,
    organizationId,
    payloadId,
    source,
  );
  return { payloadId, ...encrypted };
}

export async function createEncryptedObservationWithPayload(
  actor: KokonutCoreActor,
  organizationId: string,
  locationId: string,
  farmId: string,
  fields: ObservationDraftFields,
  idempotencyKey: string,
  prepared: PreparedEncryptedPayload,
): Promise<ObservationRecord> {
  const publicSummary = fields.publicSummary?.trim() ?? "";
  const input: EncryptedObservationInput = {
    organization_id: organizationId,
    location_id: locationId,
    farm_id: farmId,
    captured_at_ns: fields.capturedAtNs,
    public_consent: fields.publicConsent,
    public_summary: publicSummary === "" ? [] : [publicSummary],
    payload_id: prepared.payloadId,
    plaintext_digest: prepared.plaintextDigest,
    ciphertext: prepared.ciphertext,
  };
  return toObservationRecord(
    unwrap(await actor.create_encrypted_observation(input, idempotencyKey)),
  );
}

export async function createEncryptedObservation(
  actor: KokonutCoreActor,
  organizationId: string,
  locationId: string,
  farmId: string,
  fields: ObservationDraftFields,
  idempotencyKey: string,
): Promise<ObservationRecord> {
  const prepared = await prepareEncryptedObservationPayload(
    actor,
    organizationId,
    fields.source,
  );
  return createEncryptedObservationWithPayload(
    actor,
    organizationId,
    locationId,
    farmId,
    fields,
    idempotencyKey,
    prepared,
  );
}

export async function getEncryptedObservationPayload(
  actor: KokonutCoreActor,
  organizationId: string,
  observationId: string,
): Promise<EncryptedObservationPayloadRecord> {
  const payload: EncryptedObservationPayload = unwrap(
    await actor.get_my_encrypted_observation_payload(organizationId, observationId),
  );
  if (payload.algorithm !== ALGORITHM) {
    throw new Error(`Unsupported encrypted payload algorithm: ${payload.algorithm}`);
  }
  return {
    observationId,
    payloadId: payload.payload_id,
    algorithm: payload.algorithm,
    ciphertext: payload.ciphertext,
    plaintextDigest: payload.plaintext_digest,
    ciphertextDigest: payload.ciphertext_digest,
  };
}

export async function decryptObservationSourceWithKeyRelease(
  actor: KokonutCoreActor,
  organizationId: string,
  payload: EncryptedObservationPayloadRecord,
  releaseKey: (transportPublicKey: Uint8Array) => Promise<Uint8Array>,
): Promise<string> {
  const transport = TransportSecretKey.random();
  const encryptedKey = await releaseKey(transport.publicKeyBytes());
  const vetKey = await deriveVetKey(
    actor,
    organizationId,
    payload.payloadId,
    transport,
    encryptedKey,
  );
  const keyMaterial = await vetKey.asDerivedKeyMaterial();
  return decryptObservationSourceWithKey(keyMaterial, organizationId, {
    payloadId: payload.payloadId,
    plaintextDigest: payload.plaintextDigest,
    ciphertext: payload.ciphertext,
  });
}

export async function decryptObservationSource(
  actor: KokonutCoreActor,
  organizationId: string,
  payload: EncryptedObservationPayloadRecord,
): Promise<string> {
  return decryptObservationSourceWithKeyRelease(
    actor,
    organizationId,
    payload,
    async (transportPublicKey) =>
      unwrap(
        await actor.derive_observation_payload_key(
          organizationId,
          payload.observationId,
          transportPublicKey,
        ),
      ),
  );
}

export async function prepareEncryptedReworkPayload(
  actor: KokonutCoreActor,
  observation: ObservationRecord,
  source: string,
): Promise<PreparedEncryptedPayload> {
  const payloadId = globalThis.crypto.randomUUID();
  const encrypted = await encryptObservationPayloadForUpload(
    actor,
    observation.organizationId,
    payloadId,
    source,
  );
  return { payloadId, ...encrypted };
}

export async function reworkEncryptedObservationWithPayload(
  actor: KokonutCoreActor,
  observation: ObservationRecord,
  reason: string,
  idempotencyKey: string,
  prepared: PreparedEncryptedPayload,
): Promise<ObservationRecord> {
  const input: EncryptedObservationInput = {
    organization_id: observation.organizationId,
    location_id: observation.locationId,
    farm_id: observation.farmId,
    captured_at_ns: observation.capturedAtNs,
    public_consent: observation.publicConsent,
    public_summary:
      observation.publicSummary === null ? [] : [observation.publicSummary],
    payload_id: prepared.payloadId,
    plaintext_digest: prepared.plaintextDigest,
    ciphertext: prepared.ciphertext,
  };
  return toObservationRecord(
    unwrap(
      await actor.rework_encrypted_observation(
        observation.id,
        input,
        reason.trim(),
        idempotencyKey,
      ),
    ),
  );
}

export async function reworkEncryptedObservation(
  actor: KokonutCoreActor,
  observation: ObservationRecord,
  source: string,
  reason: string,
  idempotencyKey: string,
): Promise<ObservationRecord> {
  const prepared = await prepareEncryptedReworkPayload(actor, observation, source);
  return reworkEncryptedObservationWithPayload(
    actor,
    observation,
    reason,
    idempotencyKey,
    prepared,
  );
}
