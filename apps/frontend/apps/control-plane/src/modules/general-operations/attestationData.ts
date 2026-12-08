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
import {
  metricRequestFingerprint,
  type PublicMetricValueRecord,
} from "./metricData";

const CLAIM_DOMAIN = "kokonut:icp:metric-attestation:v1";
const EAS_ABI_HEAD_WORDS = 9;
const EAS_ABI_WORD_BYTES = 32;
const EAS_ABI_HEAD_BYTES = EAS_ABI_HEAD_WORDS * EAS_ABI_WORD_BYTES;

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
  easData: Uint8Array;
  status: AttestationIntentState;
  createdAtNs: bigint;
}

/// The private intent fields needed to bind a public metric projection to the
/// exact EAS payload that was approved. Nothing in this structure is a secret;
/// it is the public proof's integrity check.
export interface AttestationProofBinding {
  organizationId: string;
  locationId: string;
  valueId: string;
  chainId: bigint;
  easAddress: string;
  schemaUid: string;
  claimDigest: string;
  easData: Uint8Array;
}

export interface AttestationClaimVerification {
  claimDigest: string;
  recomputedClaimDigest: string;
  payloadClaimDigest: string;
  payloadMatches: boolean;
  matches: boolean;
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
    easData: intent.eas_data,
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

/// Reproduce the Rust kernel's canonical claim JSON in the browser. The keys
/// are inserted in the same lexicographic order as serde_json's BTreeMap.
/// Every 64-bit quantity is a decimal string; this is what prevents a browser
/// Number from silently changing a claim digest.
export function canonicalAttestationClaim(
  binding: AttestationProofBinding,
  projection: PublicMetricValueRecord,
): string {
  if (
    projection.value === null ||
    projection.periodStartNs === null ||
    projection.periodEndNs === null
  ) {
    throw new Error("The public metric is not eligible for attestation.");
  }
  // The public projection already contains the canister's Rust-trimmed summary.
  // Do not trim it again: JavaScript and Rust whitespace sets differ (for
  // example U+FEFF), and the claim binds the exact stored text.
  if (projection.publicSummary.length === 0) {
    throw new Error("The public metric has no public summary.");
  }
  return JSON.stringify({
    chain_id: binding.chainId.toString(),
    claim_domain: CLAIM_DOMAIN,
    eas_address: binding.easAddress.toLowerCase(),
    formula_version: projection.formulaVersion,
    input_digest: projection.inputDigest,
    location_id: binding.locationId,
    metric_key: projection.metricKey,
    organization_id: binding.organizationId,
    period_end_ns: projection.periodEndNs.toString(),
    period_start_ns: projection.periodStartNs.toString(),
    public_summary: projection.publicSummary,
    reviewed_at_ns: projection.reviewedAtNs.toString(),
    scale: projection.scale,
    schema_uid: binding.schemaUid.toLowerCase(),
    unit: projection.unit,
    value: projection.value.toString(),
    value_id: binding.valueId,
  });
}

function hexBytes(value: Uint8Array): string {
  return Array.from(value, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

function decodeHex32(value: string): Uint8Array {
  const hex = value.startsWith("0x") ? value.slice(2) : value;
  if (!/^[0-9a-fA-F]{64}$/.test(hex)) {
    throw new Error("Expected a 32-byte hexadecimal value.");
  }
  return new Uint8Array(
    (hex.match(/.{2}/g) ?? []).map((byte) => Number.parseInt(byte, 16)),
  );
}

function abiWord(value: bigint): Uint8Array {
  if (value < -(1n << 255n) || value >= (1n << 256n)) {
    throw new Error("A value does not fit the metric ABI integer width.");
  }
  let remaining = value < 0n ? (1n << 256n) + value : value;
  const word = new Uint8Array(EAS_ABI_WORD_BYTES);
  for (let index = word.length - 1; index >= 0; index -= 1) {
    word[index] = Number(remaining & 0xffn);
    remaining >>= 8n;
  }
  return word;
}

function dynamicTailLength(byteLength: number): number {
  return (
    EAS_ABI_WORD_BYTES +
    Math.ceil(byteLength / EAS_ABI_WORD_BYTES) * EAS_ABI_WORD_BYTES
  );
}

function sameBytes(left: Uint8Array, right: Uint8Array): boolean {
  if (left.length !== right.length) return false;
  let difference = 0;
  for (let index = 0; index < left.length; index += 1) {
    difference |= left[index] ^ right[index];
  }
  return difference === 0;
}

/// Re-encode the closed metric schema tuple from the public projection. This
/// lets the browser verify the complete frozen EAS payload, not only the
/// digest word, against the public claim.
export function encodeAttestationPayload(
  projection: PublicMetricValueRecord,
  claimDigest: string,
): Uint8Array {
  if (
    projection.value === null ||
    projection.periodStartNs === null ||
    projection.periodEndNs === null
  ) {
    throw new Error("The public metric is not eligible for attestation.");
  }
  const metricKey = new TextEncoder().encode(projection.metricKey);
  const unit = new TextEncoder().encode(projection.unit);
  const unitOffset =
    EAS_ABI_HEAD_BYTES + dynamicTailLength(metricKey.length);
  const output = new Uint8Array(
    unitOffset + dynamicTailLength(unit.length),
  );
  const setWord = (index: number, value: bigint) => {
    output.set(abiWord(value), index * EAS_ABI_WORD_BYTES);
  };

  setWord(0, BigInt(EAS_ABI_HEAD_BYTES));
  setWord(1, BigInt(projection.formulaVersion));
  setWord(2, projection.value);
  setWord(3, BigInt(projection.scale));
  setWord(4, BigInt(unitOffset));
  setWord(5, projection.periodStartNs);
  setWord(6, projection.periodEndNs);
  output.set(decodeHex32(projection.inputDigest), 7 * EAS_ABI_WORD_BYTES);
  output.set(decodeHex32(claimDigest), 8 * EAS_ABI_WORD_BYTES);

  setWord(EAS_ABI_HEAD_WORDS, BigInt(metricKey.length));
  output.set(metricKey, EAS_ABI_HEAD_BYTES + EAS_ABI_WORD_BYTES);
  const unitTailWord = unitOffset / EAS_ABI_WORD_BYTES;
  setWord(unitTailWord, BigInt(unit.length));
  output.set(unit, unitOffset + EAS_ABI_WORD_BYTES);
  return output;
}

/// The frozen `eas_data` is the ABI tuple for METRIC_SCHEMA_TEXT. Its ninth
/// head word (index 8) is the bytes32 claim digest. Validate the head width
/// and tuple offset before reading it so a different payload cannot be
/// presented as proof.
export function attestationPayloadClaimDigest(easData: Uint8Array): string {
  if (easData.length < EAS_ABI_HEAD_BYTES) {
    throw new Error("The frozen EAS payload is truncated.");
  }
  const view = new DataView(easData.buffer, easData.byteOffset, easData.byteLength);
  if (easData.subarray(0, EAS_ABI_WORD_BYTES - 8).some((byte) => byte !== 0)) {
    throw new Error("The frozen EAS payload has an unexpected ABI layout.");
  }
  const tupleOffset = view.getBigUint64(EAS_ABI_WORD_BYTES - 8, false);
  if (tupleOffset !== BigInt(EAS_ABI_HEAD_BYTES)) {
    throw new Error("The frozen EAS payload has an unexpected ABI layout.");
  }
  return hexBytes(
    easData.slice(
      8 * EAS_ABI_WORD_BYTES,
      EAS_ABI_HEAD_BYTES,
    ),
  );
}

export async function recomputeAttestationClaimDigest(
  binding: AttestationProofBinding,
  projection: PublicMetricValueRecord,
): Promise<string> {
  if (!globalThis.crypto?.subtle) {
    throw new Error("This browser cannot verify the public claim digest.");
  }
  const canonical = new TextEncoder().encode(
    canonicalAttestationClaim(binding, projection),
  );
  const digest = await globalThis.crypto.subtle.digest("SHA-256", canonical);
  return hexBytes(new Uint8Array(digest));
}

/// Bind the public projection, the approved intent and the frozen EAS payload
/// together. Confirmation still comes from reconciliation's receipt/event
/// checks; this proves the claim shown here is the claim that was submitted.
export async function verifyAttestationClaim(
  binding: AttestationProofBinding,
  projection: PublicMetricValueRecord,
): Promise<AttestationClaimVerification> {
  const claimDigest = binding.claimDigest.toLowerCase();
  const recomputedClaimDigest = await recomputeAttestationClaimDigest(
    binding,
    projection,
  );
  const payloadClaimDigest = attestationPayloadClaimDigest(binding.easData);
  const payloadMatches = sameBytes(
    encodeAttestationPayload(projection, recomputedClaimDigest),
    binding.easData,
  );
  return {
    claimDigest,
    recomputedClaimDigest,
    payloadClaimDigest,
    payloadMatches,
    matches:
      claimDigest === recomputedClaimDigest &&
      claimDigest === payloadClaimDigest &&
      payloadMatches,
  };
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