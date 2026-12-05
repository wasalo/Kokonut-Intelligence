import { DerivedKeyMaterial } from "@icp-sdk/vetkeys";
import { describe, expect, it } from "vitest";

import type { KokonutCoreActor } from "@kokonut/icp-client";

import {
  decryptObservationSourceWithKey,
  encryptObservationSourceWithKey,
  getEncryptedObservationPayload,
  observationPayloadAssociatedData,
  observationPayloadKeyInput,
} from "./encryptedObservationData";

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
