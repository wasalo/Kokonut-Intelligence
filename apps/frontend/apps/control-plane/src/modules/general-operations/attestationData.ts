import type { Principal } from "@icp-sdk/core/principal";

import type {
  AttestationChainConfig,
  AttestationIntentStatus as CandidAttestationIntentStatus,
  AttestationSignerView,
  AttestationSubmission,
  AttestationSubmissionStatus as CandidAttestationSubmissionStatus,
  KokonutCoreActor,
  MetricAttestationIntent,
  MetricAttestationRequest,
  SignedAttestationTransaction,
} from "@kokonut/icp-client";

import {
  CoreErrorFailure,
  collectPages,
  fromCandidOpt,
  REGISTRY_PAGE_SIZE,
  toCandidOpt,
  unwrap,
} from "./locationSetupData";
import { metricRequestFingerprint } from "./metricData";

export type AttestationIntentState =
  | "approved"
  | "signed"
  | "submitted"
  | "confirmed"
  | "failed"
  | "ambiguous"
  | "reorged";

export type AttestationSubmissionState =
  | "submitted"
  | "confirmed"
  | "failed"
  | "ambiguous"
  | "reorged";

export interface AttestationChainConfigRecord {
  chainId: bigint;
  rpcUrl: string;
  evmRpcCanister: Principal;
  easAddress: string;
  schemaRegistryAddress: string;
  resolverAddress: string;
  resolverOwner: string;
  schemaUid: string;
  requiredConfirmations: number;
  productionMode: boolean;
  keyName: string;
  verified: boolean;
  updatedAtNs: bigint;
}

export interface AttestationSignerRecord {
  chainId: bigint;
  keyName: string;
  publicKey: Uint8Array;
  address: string;
  pendingIntentId: string | null;
  updatedAtNs: bigint;
}

export interface AttestationIntentRecord {
  id: string;
  organizationId: string;
  locationId: string;
  valueId: string;
  metricKey: string;
  formulaVersion: number;
  value: bigint;
  unit: "percent";
  scale: number;
  periodStartNs: bigint;
  periodEndNs: bigint;
  inputDigest: string;
  publicSummary: string;
  reviewedBy: Principal;
  reviewedAtNs: bigint;
  publisher: Principal;
  chainId: bigint;
  easAddress: string;
  resolverAddress: string;
  schemaUid: string;
  claimDigest: string;
  status: AttestationIntentState;
  createdAtNs: bigint;
}

export interface SignedAttestationRecord {
  organizationId: string;
  intentId: string;
  chainId: bigint;
  signerAddress: string;
  destination: string;
  nonce: bigint;
  gasLimit: bigint;
  maxFeePerGasWei: bigint;
  maxPriorityFeePerGasWei: bigint;
  valueWei: bigint;
  dataDigest: string;
  signingHash: string;
  signature: string;
  recoveryId: number;
  transactionHash: string;
  signedAtNs: bigint;
}

export interface AttestationSubmissionRecord {
  organizationId: string;
  intentId: string;
  transactionHash: string;
  status: AttestationSubmissionState;
  blockNumber: bigint | null;
  blockHash: string | null;
  attestationUid: string | null;
  failure: string | null;
  firstSubmittedAtNs: bigint;
  lastCheckedAtNs: bigint;
  confirmedAtNs: bigint | null;
  attempts: number;
}

export interface AttestationRequestFields {
  organizationId: string;
  valueId: string;
  chainId: bigint;
  easAddress: string;
  resolverAddress: string;
}

function intentState(status: CandidAttestationIntentStatus): AttestationIntentState {
  if ("Approved" in status) return "approved";
  if ("Signed" in status) return "signed";
  if ("Submitted" in status) return "submitted";
  if ("Confirmed" in status) return "confirmed";
  if ("Failed" in status) return "failed";
  if ("Ambiguous" in status) return "ambiguous";
  if ("Reorged" in status) return "reorged";
  throw new Error("Unsupported attestation intent status.");
}

function submissionState(
  status: CandidAttestationSubmissionStatus,
): AttestationSubmissionState {
  if ("Submitted" in status) return "submitted";
  if ("Confirmed" in status) return "confirmed";
  if ("Failed" in status) return "failed";
  if ("Ambiguous" in status) return "ambiguous";
  if ("Reorged" in status) return "reorged";
  throw new Error("Unsupported attestation submission status.");
}

function unitLabel(unit: MetricAttestationIntent["unit"]): "percent" {
  if ("Percent" in unit) return "percent";
  throw new Error("Unsupported metric unit.");
}

function toChainConfig(config: AttestationChainConfig): AttestationChainConfigRecord {
  return {
    chainId: config.chain_id,
    rpcUrl: config.rpc_url,
    evmRpcCanister: config.evm_rpc_canister,
    easAddress: config.eas_address,
    schemaRegistryAddress: config.schema_registry_address,
    resolverAddress: config.resolver_address,
    resolverOwner: config.resolver_owner,
    schemaUid: config.schema_uid,
    requiredConfirmations: config.required_confirmations,
    productionMode: config.production_mode,
    keyName: config.key_name,
    verified: config.verified,
    updatedAtNs: config.updated_at_ns,
  };
}

function toSigner(signer: AttestationSignerView): AttestationSignerRecord {
  return {
    chainId: signer.chain_id,
    keyName: signer.key_name,
    publicKey: signer.public_key,
    address: signer.address,
    pendingIntentId: fromCandidOpt(signer.pending_intent_id),
    updatedAtNs: signer.updated_at_ns,
  };
}

function toIntent(intent: MetricAttestationIntent): AttestationIntentRecord {
  return {
    id: intent.id,
    organizationId: intent.organization_id,
    locationId: intent.location_id,
    valueId: intent.value_id,
    metricKey: intent.metric_key,
    formulaVersion: intent.formula_version,
    value: intent.value,
    unit: unitLabel(intent.unit),
    scale: intent.scale,
    periodStartNs: intent.period_start_ns,
    periodEndNs: intent.period_end_ns,
    inputDigest: intent.input_digest,
    publicSummary: intent.public_summary,
    reviewedBy: intent.reviewed_by,
    reviewedAtNs: intent.reviewed_at_ns,
    publisher: intent.publisher,
    chainId: intent.chain_id,
    easAddress: intent.eas_address,
    resolverAddress: intent.resolver_address,
    schemaUid: intent.schema_uid,
    claimDigest: intent.claim_digest,
    status: intentState(intent.status),
    createdAtNs: intent.created_at_ns,
  };
}

function toSigned(signed: SignedAttestationTransaction): SignedAttestationRecord {
  return {
    organizationId: signed.organization_id,
    intentId: signed.intent_id,
    chainId: signed.chain_id,
    signerAddress: signed.signer_address,
    destination: signed.destination,
    nonce: signed.nonce,
    gasLimit: signed.gas_limit,
    maxFeePerGasWei: signed.max_fee_per_gas_wei,
    maxPriorityFeePerGasWei: signed.max_priority_fee_per_gas_wei,
    valueWei: signed.value_wei,
    dataDigest: signed.data_digest,
    signingHash: signed.signing_hash,
    signature: signed.signature,
    recoveryId: signed.recovery_id,
    transactionHash: signed.transaction_hash,
    signedAtNs: signed.signed_at_ns,
  };
}

function toSubmission(submission: AttestationSubmission): AttestationSubmissionRecord {
  return {
    organizationId: submission.organization_id,
    intentId: submission.intent_id,
    transactionHash: submission.transaction_hash,
    status: submissionState(submission.status),
    blockNumber: fromCandidOpt(submission.block_number),
    blockHash: fromCandidOpt(submission.block_hash),
    attestationUid: fromCandidOpt(submission.attestation_uid),
    failure: fromCandidOpt(submission.failure),
    firstSubmittedAtNs: submission.first_submitted_at_ns,
    lastCheckedAtNs: submission.last_checked_at_ns,
    confirmedAtNs: fromCandidOpt(submission.confirmed_at_ns),
    attempts: submission.attempts,
  };
}

function toCandidRequest(fields: AttestationRequestFields): MetricAttestationRequest {
  return {
    organization_id: fields.organizationId,
    value_id: fields.valueId,
    chain_id: fields.chainId,
    eas_address: fields.easAddress,
    resolver_address: fields.resolverAddress,
  };
}

function isNotFound(error: unknown): boolean {
  return error instanceof CoreErrorFailure && "NotFound" in error.core;
}

export async function getAttestationChainConfig(
  actor: KokonutCoreActor,
): Promise<AttestationChainConfigRecord> {
  return toChainConfig(unwrap(await actor.get_attestation_chain_config()));
}

export async function getAttestationSigner(
  actor: KokonutCoreActor,
): Promise<AttestationSignerRecord> {
  return toSigner(unwrap(await actor.get_attestation_signer()));
}

export async function requestMetricAttestation(
  actor: KokonutCoreActor,
  fields: AttestationRequestFields,
  idempotencyKey: string,
): Promise<AttestationIntentRecord> {
  return toIntent(
    unwrap(await actor.request_metric_attestation(toCandidRequest(fields), idempotencyKey)),
  );
}

export async function listAttestationIntents(
  actor: KokonutCoreActor,
  organizationId: string,
): Promise<AttestationIntentRecord[]> {
  return collectPages<AttestationIntentRecord, string>(async (cursor) => {
    const page = unwrap(
      await actor.list_my_attestation_intents(
        organizationId,
        toCandidOpt(cursor),
        toCandidOpt(REGISTRY_PAGE_SIZE),
      ),
    );
    return {
      entries: page.entries.map(toIntent),
      next: fromCandidOpt(page.next_after_intent_id),
    };
  });
}

export async function signAttestationIntent(
  actor: KokonutCoreActor,
  organizationId: string,
  intentId: string,
  gasLimit: bigint,
  maxFeePerGasWei: bigint,
  maxPriorityFeePerGasWei: bigint,
): Promise<SignedAttestationRecord> {
  return toSigned(
    unwrap(
      await actor.sign_attestation_intent({
        organization_id: organizationId,
        intent_id: intentId,
        gas_limit: gasLimit,
        max_fee_per_gas_wei: maxFeePerGasWei,
        max_priority_fee_per_gas_wei: maxPriorityFeePerGasWei,
      }),
    ),
  );
}

export async function getAttestationSignature(
  actor: KokonutCoreActor,
  organizationId: string,
  intentId: string,
): Promise<SignedAttestationRecord | null> {
  try {
    return toSigned(
      unwrap(await actor.get_my_attestation_signature(organizationId, intentId)),
    );
  } catch (error) {
    if (isNotFound(error)) return null;
    throw error;
  }
}

export async function submitAttestationIntent(
  actor: KokonutCoreActor,
  organizationId: string,
  intentId: string,
): Promise<AttestationSubmissionRecord> {
  return toSubmission(
    unwrap(await actor.submit_attestation_intent(organizationId, intentId)),
  );
}

export async function reconcileAttestationIntent(
  actor: KokonutCoreActor,
  organizationId: string,
  intentId: string,
): Promise<AttestationSubmissionRecord> {
  return toSubmission(
    unwrap(await actor.reconcile_attestation_intent(organizationId, intentId)),
  );
}

export async function getAttestationSubmission(
  actor: KokonutCoreActor,
  organizationId: string,
  intentId: string,
): Promise<AttestationSubmissionRecord | null> {
  try {
    return toSubmission(
      unwrap(await actor.get_my_attestation_submission(organizationId, intentId)),
    );
  } catch (error) {
    if (isNotFound(error)) return null;
    throw error;
  }
}

export function attestationRequestFingerprint(fields: AttestationRequestFields): string {
  return metricRequestFingerprint(fields);
}

export function formatWeiAsGwei(value: bigint): string {
  const gwei = value / 1_000_000_000n;
  const remainder = value % 1_000_000_000n;
  if (remainder === 0n) return `${gwei} gwei`;
  return `${gwei}.${remainder.toString().padStart(9, "0").replace(/0+$/, "")} gwei`;
}

export function shortHex(value: string, head = 10, tail = 8): string {
  if (value.length <= head + tail + 1) return value;
  return `${value.slice(0, head)}…${value.slice(-tail)}`;
}