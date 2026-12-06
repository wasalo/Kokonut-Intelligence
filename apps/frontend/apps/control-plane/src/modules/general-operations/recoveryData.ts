import type { Principal } from "@icp-sdk/core/principal";

import type {
  EncryptedObservationPayload,
  KokonutCoreActor,
  Organization,
  RecoveryPolicy,
} from "@kokonut/icp-client";

import {
  decryptObservationSourceWithKeyRelease,
  type EncryptedObservationPayloadRecord,
} from "./encryptedObservationData";
import {
  collectPages,
  fromCandidOpt,
  REGISTRY_PAGE_SIZE,
  toCandidOpt,
  unwrap,
} from "./locationSetupData";
import {
  toObservationRecord,
  type ObservationRecord,
} from "./observationData";

export interface RecoveryPolicyRecord {
  organizationId: string;
  recoveryPrincipal: Principal;
  reasonDigest: string;
  configuredBy: Principal;
  configuredAtNs: bigint;
}

function toRecoveryPolicy(policy: RecoveryPolicy): RecoveryPolicyRecord {
  return {
    organizationId: policy.organization_id,
    recoveryPrincipal: policy.recovery_principal,
    reasonDigest: policy.reason_digest,
    configuredBy: policy.configured_by,
    configuredAtNs: policy.configured_at_ns,
  };
}

export async function configureRecoveryPolicy(
  actor: KokonutCoreActor,
  organizationId: string,
  recoveryPrincipal: Principal,
  reasonDigest: string,
): Promise<RecoveryPolicyRecord> {
  return toRecoveryPolicy(
    unwrap(
      await actor.configure_recovery_policy(
        organizationId,
        recoveryPrincipal,
        reasonDigest,
      ),
    ),
  );
}

export async function clearRecoveryPolicy(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<RecoveryPolicyRecord> {
  return toRecoveryPolicy(
    unwrap(await actor.clear_recovery_policy(organizationId)),
  );
}

export async function getRecoveryPolicy(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<RecoveryPolicyRecord> {
  return toRecoveryPolicy(
    unwrap(await actor.get_recovery_policy(organizationId)),
  );
}

export async function listRecoveryObservations(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<ObservationRecord[]> {
  return collectPages<ObservationRecord, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_recovery_observations(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries.map(toObservationRecord),
      next: fromCandidOpt(page.next_after_observation_id),
    };
  });
}

export async function getRecoveryEncryptedPayload(
  actor: KokonutCoreActor,
  organizationId: string,
  observationId: string,
): Promise<EncryptedObservationPayloadRecord> {
  const payload: EncryptedObservationPayload = unwrap(
    await actor.get_recovery_encrypted_payload(organizationId, observationId),
  );
  if (payload.algorithm !== "vetkd-aes256-gcm-v1") {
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

export async function decryptRecoveryObservationSource(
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
        await actor.derive_recovery_payload_key(
          organizationId,
          payload.observationId,
          transportPublicKey,
        ),
      ),
  );
}

export async function recoverOrganizationOwner(
  actor: KokonutCoreActor,
  organizationId: string,
  newOwner: Principal,
  reasonDigest: string,
): Promise<Organization> {
  return unwrap(
    await actor.recover_organization_owner(organizationId, newOwner, reasonDigest),
  );
}
