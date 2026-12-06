import { DerivedKeyMaterial } from "@icp-sdk/vetkeys";
import { Principal } from "@icp-sdk/core/principal";
import { describe, expect, it } from "vitest";

import type {
  EncryptedObservationInput,
  KokonutCoreActor,
  Observation,
} from "@kokonut/icp-client";

import {
  createEncryptedObservationWithPayload,
  decryptObservationSourceWithKey,
  encryptObservationSourceWithKey,
  getEncryptedObservationPayload,
  observationPayloadAssociatedData,
  observationPayloadKeyInput,
  reworkEncryptedObservationWithPayload,
  type PreparedEncryptedPayload,
} from "./encryptedObservationData";
import { toObservationRecord } from "./observationData";

const ALICE = Principal.selfAuthenticating(new Uint8Array([1]));

async function testKeyMaterial(): Promise<DerivedKeyMaterial> {
  const raw = globalThis.crypto.getRandomValues(new Uint8Array(32));
  const key = await globalThis.crypto.subtle.importKey("raw", raw, "HKDF", false, [
    "deriveKey",
  ]);
  return DerivedKeyMaterial.fromCryptoKey(key);
}

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

function rawObservation(id: string, source: string): Observation {
  return {
    id,
    organization_id: "org-1",
    location_id: "loc-1",
    farm_id: "farm-1",
    source,
    captured_at_ns: 41n,
    created_by: ALICE,
    created_at_ns: 42n,
    submitted_by: [],
    submitted_at_ns: [],
    reviewed_by: [],
    reviewed_at_ns: [],
    review_reason: [],
    status: { Draft: null },
    evidence_digest: "cd".repeat(32),
    public_consent: true,
    public_summary: ["Public summary"],
  };
}

describe("encrypted observation payloads", () => {
  it("uses the same key input and associated-data conventions as the canister", () => {
    expect(new TextDecoder().decode(observationPayloadKeyInput("org-1", "payload-1"))).toBe(
      "org-1/payload-1",
    );
    const first = observationPayloadAssociatedData("org-1", "payload-1", "ab".repeat(32));
    const second = observationPayloadAssociatedData("org-1", "payload-1", "ab".repeat(32));
    expect(first).toEqual(second);
    expect(new TextDecoder().decode(first)).toContain("payload-1");
    expect(new TextDecoder().decode(first)).toContain("ab".repeat(32));
    expect(first).not.toEqual(
      observationPayloadAssociatedData("org-2", "payload-1", "ab".repeat(32)),
    );
  });

  it("encrypts with authenticated associated data and verifies the plaintext digest", async () => {
    const key = await testKeyMaterial();
    const encrypted = await encryptObservationSourceWithKey(
      key,
      "org-1",
      "payload-1",
      "  Private field notebook  ",
    );

    expect(encrypted.plaintextDigest).toMatch(/^[0-9a-f]{64}$/);
    expect(encrypted.ciphertext).not.toEqual(new TextEncoder().encode("Private field notebook"));
    await expect(
      decryptObservationSourceWithKey(key, "org-1", {
        payloadId: "payload-1",
        plaintextDigest: encrypted.plaintextDigest,
        ciphertext: encrypted.ciphertext,
      }),
    ).resolves.toBe("Private field notebook");
  });

  it("rejects ciphertext when the tenant or payload metadata changes", async () => {
    const key = await testKeyMaterial();
    const encrypted = await encryptObservationSourceWithKey(
      key,
      "org-1",
      "payload-1",
      "Private field notebook",
    );

    await expect(
      decryptObservationSourceWithKey(key, "org-2", {
        payloadId: "payload-1",
        plaintextDigest: encrypted.plaintextDigest,
        ciphertext: encrypted.ciphertext,
      }),
    ).rejects.toThrow();
    await expect(
      decryptObservationSourceWithKey(key, "org-1", {
        payloadId: "payload-2",
        plaintextDigest: encrypted.plaintextDigest,
        ciphertext: encrypted.ciphertext,
      }),
    ).rejects.toThrow();
    await expect(
      decryptObservationSourceWithKey(key, "org-1", {
        payloadId: "payload-1",
        plaintextDigest: "00".repeat(32),
        ciphertext: encrypted.ciphertext,
      }),
    ).rejects.toThrow();
  });

  it("rejects an empty source before encrypting", async () => {
    const key = await testKeyMaterial();
    await expect(
      encryptObservationSourceWithKey(key, "org-1", "payload-1", "   "),
    ).rejects.toThrow("must not be empty");
  });

  it("reuses the exact prepared payload for a create retry", async () => {
    const prepared: PreparedEncryptedPayload = {
      payloadId: "payload-1",
      plaintextDigest: "ab".repeat(32),
      ciphertext: new Uint8Array([1, 2, 3]),
    };
    let captured: { input: EncryptedObservationInput; key: string } | null = null;
    const actor = actorWith({
      create_encrypted_observation: async (input: EncryptedObservationInput, key: string) => {
        captured = { input, key };
        return { Ok: rawObservation("obs-1", "enc:v1:cd") };
      },
    });

    await createEncryptedObservationWithPayload(
      actor,
      "org-1",
      "loc-1",
      "farm-1",
      {
        source: "private source",
        capturedAtNs: 41n,
        publicConsent: true,
        publicSummary: "Public summary",
      },
      "create-key-0001",
      prepared,
    );

    expect(captured).not.toBeNull();
    expect(captured!.input).toMatchObject({
      payload_id: "payload-1",
      plaintext_digest: "ab".repeat(32),
      ciphertext: new Uint8Array([1, 2, 3]),
    });
    expect(captured!.key).toBe("create-key-0001");
  });

  it("reuses the exact prepared payload for an encrypted rework retry", async () => {
    const prepared: PreparedEncryptedPayload = {
      payloadId: "payload-2",
      plaintextDigest: "ef".repeat(32),
      ciphertext: new Uint8Array([4, 5, 6]),
    };
    const observation = toObservationRecord(rawObservation("obs-1", "enc:v1:cd"));
    let captured: {
      observationId: string;
      input: EncryptedObservationInput;
      reason: string;
      key: string;
    } | null = null;
    const actor = actorWith({
      rework_encrypted_observation: async (
        observationId: string,
        input: EncryptedObservationInput,
        reason: string,
        key: string,
      ) => {
        captured = { observationId, input, reason, key };
        return { Ok: rawObservation("obs-1", "enc:v1:ef") };
      },
    });

    await reworkEncryptedObservationWithPayload(
      actor,
      observation,
      " Clarified source ",
      "rework-key-0001",
      prepared,
    );

    expect(captured).not.toBeNull();
    expect(captured!.observationId).toBe("obs-1");
    expect(captured!.input).toMatchObject({
      payload_id: "payload-2",
      plaintext_digest: "ef".repeat(32),
      ciphertext: new Uint8Array([4, 5, 6]),
    });
    expect(captured!.reason).toBe("Clarified source");
    expect(captured!.key).toBe("rework-key-0001");
  });

  it("maps the encrypted payload record and rejects unknown algorithms", async () => {
    const payload = {
      payload_id: "payload-1",
      algorithm: "vetkd-aes256-gcm-v1",
      ciphertext: new Uint8Array([1, 2, 3]),
      plaintext_digest: "ab".repeat(32),
      ciphertext_digest: "cd".repeat(32),
    };
    const actor = actorWith({
      get_my_encrypted_observation_payload: async () => ({ Ok: payload }),
    });

    await expect(getEncryptedObservationPayload(actor, "org-1", "obs-1")).resolves.toEqual({
      observationId: "obs-1",
      payloadId: "payload-1",
      algorithm: "vetkd-aes256-gcm-v1",
      ciphertext: new Uint8Array([1, 2, 3]),
      plaintextDigest: "ab".repeat(32),
      ciphertextDigest: "cd".repeat(32),
    });

    const unsupported = actorWith({
      get_my_encrypted_observation_payload: async () => ({
        Ok: { ...payload, algorithm: "unknown-v1" },
      }),
    });
    await expect(getEncryptedObservationPayload(unsupported, "org-1", "obs-1")).rejects.toThrow(
      "Unsupported encrypted payload algorithm",
    );
  });
});
