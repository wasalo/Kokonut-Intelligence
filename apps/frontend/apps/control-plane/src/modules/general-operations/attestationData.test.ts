import { readFileSync } from "node:fs";

import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type {
  AttestationChainConfig,
  AttestationSignerView,
  AttestationSubmission,
  KokonutCoreActor,
  MetricAttestationIntent,
  SignedAttestationTransaction,
} from "@kokonut/icp-client";

import {
  attestationPayloadClaimDigest,
  attestationRequestFingerprint,
  canonicalAttestationClaim,
  encodeAttestationPayload,
  formatWeiAsGwei,
  getAttestationChainConfig,
  getAttestationSignature,
  getAttestationSigner,
  getAttestationSubmission,
  listAttestationIntents,
  reconcileAttestationIntent,
  requestMetricAttestation,
  shortHex,
  signAttestationIntent,
  submitAttestationIntent,
  verifyAttestationClaim,
  type AttestationProofBinding,
} from "./attestationData";
import type { PublicMetricValueRecord } from "./metricData";

const ALICE = Principal.selfAuthenticating(new Uint8Array([1]));
const BOB = Principal.selfAuthenticating(new Uint8Array([2]));

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

const chainConfig: AttestationChainConfig = {
  chain_id: 42_220n,
  rpc_url: "https://celo.test/rpc",
  evm_rpc_canister: Principal.selfAuthenticating(new Uint8Array([3])),
  eas_address: `0x${"22".repeat(20)}`,
  schema_registry_address: `0x${"44".repeat(20)}`,
  resolver_address: `0x${"33".repeat(20)}`,
  resolver_owner: `0x${"55".repeat(20)}`,
  schema_uid: `0x${"66".repeat(32)}`,
  eas_code_hash: "ab".repeat(32),
  schema_registry_code_hash: "cd".repeat(32),
  resolver_code_hash: "ef".repeat(32),
  required_confirmations: 1,
  production_mode: false,
  key_name: "test_key_1",
  chain_verified: true,
  eas_code_verified: true,
  schema_registry_code_verified: true,
  resolver_code_verified: true,
  schema_verified: true,
  resolver_verified: true,
  verified: true,
  updated_at_ns: 42n,
};

const signer: AttestationSignerView = {
  chain_id: 42_220n,
  key_name: "test_key_1",
  derivation_path: [new Uint8Array([1]), new Uint8Array([2])],
  public_key: new Uint8Array(33).fill(2),
  address: `0x${"77".repeat(20)}`,
  pending_intent_id: [],
  updated_at_ns: 43n,
};

const intent: MetricAttestationIntent = {
  id: "attestation-abc",
  organization_id: "org-1",
  location_id: "loc-1",
  value_id: "metric-1",
  metric_key: "loss_rate_pct",
  formula_version: 1,
  value: 667n,
  unit: { Percent: null },
  scale: 2,
  period_start_ns: 1n,
  period_end_ns: 2n,
  input_digest: "ab".repeat(32),
  public_summary: "Public loss rate",
  reviewed_by: BOB,
  reviewed_at_ns: 42n,
  publisher: ALICE,
  chain_id: 42_220n,
  eas_address: `0x${"22".repeat(20)}`,
  resolver_address: `0x${"33".repeat(20)}`,
  schema_uid: `0x${"66".repeat(32)}`,
  claim_digest: "cd".repeat(32),
  eas_data: new Uint8Array([1, 2, 3]),
  status: { Approved: null },
  created_at_ns: 43n,
};

const signed: SignedAttestationTransaction = {
  organization_id: "org-1",
  intent_id: "attestation-abc",
  chain_id: 42_220n,
  signer_address: `0x${"77".repeat(20)}`,
  destination: `0x${"22".repeat(20)}`,
  nonce: 0n,
  gas_limit: 250_000n,
  max_fee_per_gas_wei: 30_000_000_000n,
  max_priority_fee_per_gas_wei: 2_000_000_000n,
  value_wei: 0n,
  data_digest: "ef".repeat(32),
  signing_hash: "12".repeat(32),
  signature: "34".repeat(64),
  recovery_id: 1,
  transaction_hash: `0x${"88".repeat(32)}`,
  raw_transaction: new Uint8Array([2, 1, 2]),
  signed_at_ns: 44n,
};

const submission: AttestationSubmission = {
  organization_id: "org-1",
  intent_id: "attestation-abc",
  transaction_hash: `0x${"88".repeat(32)}`,
  status: { Confirmed: null },
  block_number: [16n],
  block_hash: [`0x${"11".repeat(32)}`],
  attestation_uid: [`0x${"ab".repeat(32)}`],
  failure: [],
  first_submitted_at_ns: 44n,
  last_checked_at_ns: 45n,
  confirmed_at_ns: [45n],
  attempts: 1,
};

const request = {
  organizationId: "org-1",
  valueId: "metric-1",
  chainId: 42_220n,
  easAddress: `0x${"22".repeat(20)}`,
  resolverAddress: `0x${"33".repeat(20)}`,
};

describe("attestation configuration and signer", () => {
  it("maps public chain config and signer records", async () => {
    const actor = actorWith({
      get_attestation_chain_config: async () => ({ Ok: chainConfig }),
      get_attestation_signer: async () => ({ Ok: signer }),
    });

    await expect(getAttestationChainConfig(actor)).resolves.toMatchObject({
      chainId: 42_220n,
      schemaUid: `0x${"66".repeat(32)}`,
      verified: true,
    });
    await expect(getAttestationSigner(actor)).resolves.toMatchObject({
      address: `0x${"77".repeat(20)}`,
      pendingIntentId: null,
    });
  });
});

describe("attestation intents", () => {
  it("maps the approval request and idempotent response", async () => {
    let captured: unknown[] | null = null;
    const actor = actorWith({
      request_metric_attestation: async (...args: unknown[]) => {
        captured = args;
        return { Ok: intent };
      },
    });

    const result = await requestMetricAttestation(actor, request, "attestation-key-1");

    expect(captured).toEqual([
      {
        organization_id: "org-1",
        value_id: "metric-1",
        chain_id: 42_220n,
        eas_address: `0x${"22".repeat(20)}`,
        resolver_address: `0x${"33".repeat(20)}`,
      },
      "attestation-key-1",
    ]);
    expect(result).toMatchObject({
      id: "attestation-abc",
      status: "approved",
      value: 667n,
      claimDigest: "cd".repeat(32),
    });
  });

  it("follows intent cursors and maps lifecycle variants", async () => {
    const signedIntent: MetricAttestationIntent = {
      ...intent,
      status: { Signed: null },
    };
    const actor = actorWith({
      list_my_attestation_intents: async (
        _organization: string,
        cursor: [] | [string],
        limit: [] | [number],
      ) => {
        expect(limit).toEqual([100]);
        if (cursor.length === 0) {
          return {
            Ok: {
              entries: [intent],
              next_after_intent_id: [intent.id],
              scanned: 2,
            },
          };
        }
        expect(cursor).toEqual([intent.id]);
        return {
          Ok: {
            entries: [signedIntent],
            next_after_intent_id: [],
            scanned: 1,
          },
        };
      },
    });

    const intents = await listAttestationIntents(actor, "org-1");
    expect(intents.map((entry) => entry.id)).toEqual([
      "attestation-abc",
      "attestation-abc",
    ]);
    expect(intents[1].status).toBe("signed");
  });
});

describe("attestation signing and submission", () => {
  it("signs with the controller request shape", async () => {
    let captured: unknown[] | null = null;
    const actor = actorWith({
      sign_attestation_intent: async (...args: unknown[]) => {
        captured = args;
        return { Ok: signed };
      },
    });

    const result = await signAttestationIntent(
      actor,
      "org-1",
      "attestation-abc",
      250_000n,
      30_000_000_000n,
      2_000_000_000n,
    );

    expect(captured).toEqual([
      {
        organization_id: "org-1",
        intent_id: "attestation-abc",
        gas_limit: 250_000n,
        max_fee_per_gas_wei: 30_000_000_000n,
        max_priority_fee_per_gas_wei: 2_000_000_000n,
      },
    ]);
    expect(result).toMatchObject({
      transactionHash: `0x${"88".repeat(32)}`,
      recoveryId: 1,
      nonce: 0n,
    });
  });

  it("maps signature and submission reads", async () => {
    const actor = actorWith({
      get_my_attestation_signature: async () => ({ Ok: signed }),
      get_my_attestation_submission: async () => ({ Ok: submission }),
    });

    await expect(
      getAttestationSignature(actor, "org-1", "attestation-abc"),
    ).resolves.toMatchObject({
      signerAddress: `0x${"77".repeat(20)}`,
      signature: "34".repeat(64),
    });
    await expect(
      getAttestationSubmission(actor, "org-1", "attestation-abc"),
    ).resolves.toMatchObject({
      status: "confirmed",
      blockNumber: 16n,
      attestationUid: `0x${"ab".repeat(32)}`,
    });
  });

  it("returns null for not-yet-created signatures and submissions", async () => {
    const actor = actorWith({
      get_my_attestation_signature: async () => ({ Err: { NotFound: null } }),
      get_my_attestation_submission: async () => ({ Err: { NotFound: null } }),
    });

    await expect(
      getAttestationSignature(actor, "org-1", "attestation-abc"),
    ).resolves.toBeNull();
    await expect(
      getAttestationSubmission(actor, "org-1", "attestation-abc"),
    ).resolves.toBeNull();
  });

  it("maps submit and reconcile results", async () => {
    const actor = actorWith({
      submit_attestation_intent: async () => ({ Ok: submission }),
      reconcile_attestation_intent: async () => ({ Ok: submission }),
    });

    await expect(
      submitAttestationIntent(actor, "org-1", "attestation-abc"),
    ).resolves.toMatchObject({ status: "confirmed", attempts: 1 });
    await expect(
      reconcileAttestationIntent(actor, "org-1", "attestation-abc"),
    ).resolves.toMatchObject({ status: "confirmed", blockNumber: 16n });
  });
});

interface FixtureCase {
  name: string;
  canonical_claim: {
    chain_id: string;
    eas_address: string;
    claim_domain: string;
    formula_version: number;
    input_digest: string;
    location_id: string;
    metric_key: string;
    organization_id: string;
    period_end_ns: string;
    period_start_ns: string;
    public_summary: string;
    reviewed_at_ns: string;
    scale: number;
    schema_uid: string;
    unit: string;
    value: string;
    value_id: string;
  };
  canonical_json: string;
  claim_digest: string;
  abi_data: string;
}

const fixtureCases = (
  JSON.parse(
    readFileSync(
      new URL(
        "../../../../../../../tests/fixtures/icp_attestation/cases.json",
        import.meta.url,
      ),
      "utf8",
    ),
  ) as { cases: FixtureCase[] }
).cases;

function bytesFromHex(value: string): Uint8Array {
  const hex = value.startsWith("0x") ? value.slice(2) : value;
  return new Uint8Array(
    (hex.match(/.{2}/g) ?? []).map((byte) => Number.parseInt(byte, 16)),
  );
}

function fixtureProof(testCase: FixtureCase): {
  binding: AttestationProofBinding;
  projection: PublicMetricValueRecord;
} {
  const claim = testCase.canonical_claim;
  return {
    binding: {
      organizationId: claim.organization_id,
      locationId: claim.location_id,
      valueId: claim.value_id,
      chainId: BigInt(claim.chain_id),
      easAddress: claim.eas_address,
      schemaUid: claim.schema_uid,
      claimDigest: testCase.claim_digest,
      easData: bytesFromHex(testCase.abi_data),
    },
    projection: {
      metricKey: claim.metric_key as PublicMetricValueRecord["metricKey"],
      formulaVersion: claim.formula_version,
      value: BigInt(claim.value),
      unit: "percent",
      scale: claim.scale,
      periodStartNs: BigInt(claim.period_start_ns),
      periodEndNs: BigInt(claim.period_end_ns),
      inputDigest: claim.input_digest,
      publicSummary: claim.public_summary,
      reviewedAtNs: BigInt(claim.reviewed_at_ns),
    },
  };
}

describe("attestation public proof", () => {
  it("reproduces every Python-reference claim and payload fixture", async () => {
    for (const testCase of fixtureCases) {
      const { binding, projection } = fixtureProof(testCase);
      expect(canonicalAttestationClaim(binding, projection)).toBe(
        testCase.canonical_json,
      );
      expect(encodeAttestationPayload(projection, testCase.claim_digest)).toEqual(
        binding.easData,
      );
      await expect(verifyAttestationClaim(binding, projection)).resolves.toEqual({
        claimDigest: testCase.claim_digest,
        recomputedClaimDigest: testCase.claim_digest,
        payloadClaimDigest: testCase.claim_digest,
        payloadMatches: true,
        matches: true,
      });
    }

    const { binding, projection } = fixtureProof(fixtureCases[0]);
    const bomSummary = `\uFEFF${projection.publicSummary}\uFEFF`;
    expect(
      canonicalAttestationClaim(binding, {
        ...projection,
        publicSummary: bomSummary,
      }),
    ).toContain(`"public_summary":"${bomSummary}"`);
    const bomOnly = "\uFEFF";
    expect(
      canonicalAttestationClaim(binding, {
        ...projection,
        publicSummary: bomOnly,
      }),
    ).toContain(`"public_summary":"${bomOnly}"`);
  });

  it("fails closed when the public projection differs from the payload", async () => {
    const { binding, projection } = fixtureProof(fixtureCases[0]);
    const changed = {
      ...projection,
      value: (projection.value ?? 0n) + 1n,
    };
    const result = await verifyAttestationClaim(binding, changed);
    expect(result.matches).toBe(false);
    expect(result.recomputedClaimDigest).not.toBe(result.claimDigest);
    expect(result.payloadClaimDigest).toBe(result.claimDigest);
  });

  it("rejects a payload whose non-digest fields were substituted", async () => {
    const { binding, projection } = fixtureProof(fixtureCases[0]);
    const substituted = binding.easData.slice();
    // The value is ABI head word 2. Changing it leaves the claim-digest word
    // untouched, so a digest-only check would incorrectly accept the payload.
    substituted[2 * 32 + 31] ^= 1;
    const result = await verifyAttestationClaim(
      { ...binding, easData: substituted },
      projection,
    );
    expect(result.payloadClaimDigest).toBe(result.claimDigest);
    expect(result.payloadMatches).toBe(false);
    expect(result.matches).toBe(false);
  });

  it("rejects truncated or differently shaped payloads", () => {
    expect(() => attestationPayloadClaimDigest(new Uint8Array(32))).toThrow(
      "truncated",
    );
    expect(() => attestationPayloadClaimDigest(new Uint8Array(288))).toThrow(
      "unexpected ABI layout",
    );
  });
});

describe("attestation formatting", () => {
  it("formats bigint fees and short hashes without losing precision", () => {
    expect(formatWeiAsGwei(30_000_000_000n)).toBe("30 gwei");
    expect(formatWeiAsGwei(2_500_000_000n)).toBe("2.5 gwei");
    expect(shortHex("0x1234567890abcdef", 6, 4)).toBe("0x1234…cdef");
    expect(attestationRequestFingerprint(request)).toBe(
      attestationRequestFingerprint({ ...request }),
    );
  });
});