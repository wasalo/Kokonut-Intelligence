import { describe, expect, it } from "vitest";

import {
  createFieldVaultKey,
  decryptFieldCaptureSecrets,
  encryptFieldCaptureSecrets,
  hasFieldVault,
  unlockFieldVaultKey,
  type FieldCaptureContext,
} from "./fieldCaptureCrypto";

function memoryStorage(): Storage {
  const values = new Map<string, string>();
  return {
    get length() {
      return values.size;
    },
    clear: () => values.clear(),
    getItem: (key) => values.get(key) ?? null,
    key: (index) => [...values.keys()][index] ?? null,
    removeItem: (key) => {
      values.delete(key);
    },
    setItem: (key, value) => {
      values.set(key, value);
    },
  };
}

const context: FieldCaptureContext = {
  principal: "principal-1",
  localId: "local-1",
  organizationId: "org-1",
  locationId: "loc-1",
  farmId: "farm-1",
  capturedAtNs: 41n,
  publicConsent: true,
};

describe("offline field-capture encryption", () => {
  it("creates a passphrase vault and round-trips source and public summary", async () => {
    const storage = memoryStorage();
    expect(hasFieldVault(storage, "principal-1")).toBe(false);
    const key = await createFieldVaultKey(
      storage,
      "principal-1",
      "correct horse battery",
    );
    expect(hasFieldVault(storage, "principal-1")).toBe(true);

    const encrypted = await encryptFieldCaptureSecrets(key, context, {
      source: "  private notebook  ",
      publicSummary: "  Public summary  ",
    });
    const plaintext = new TextEncoder().encode("private notebook");
    expect(encrypted.ciphertext).not.toEqual(plaintext);
    expect(Object.keys(encrypted).sort()).toEqual(["ciphertext", "iv"]);
    await expect(decryptFieldCaptureSecrets(key, context, encrypted)).resolves.toEqual({
      source: "private notebook",
      publicSummary: "Public summary",
    });

    const vaultRecord = storage.getItem("kokonut-field-vault:principal-1") ?? "";
    expect(vaultRecord).not.toContain("correct horse battery");
    expect(vaultRecord).not.toContain("private notebook");
  });

  it("verifies a wrong passphrase even when no captures exist", async () => {
    const storage = memoryStorage();
    await createFieldVaultKey(storage, "principal-1", "correct horse battery");

    await expect(
      unlockFieldVaultKey(storage, "principal-1", "wrong passphrase!"),
    ).rejects.toThrow("incorrect or the vault is corrupt");
    await expect(
      unlockFieldVaultKey(storage, "principal-1", "correct horse battery"),
    ).resolves.toBeDefined();
  });

  it("binds ciphertext to the complete record context", async () => {
    const storage = memoryStorage();
    const key = await createFieldVaultKey(
      storage,
      "principal-1",
      "correct horse battery",
    );
    const encrypted = await encryptFieldCaptureSecrets(key, context, {
      source: "private notebook",
      publicSummary: null,
    });

    await expect(
      decryptFieldCaptureSecrets(key, { ...context, localId: "local-2" }, encrypted),
    ).rejects.toThrow();
    await expect(
      decryptFieldCaptureSecrets(
        key,
        { ...context, organizationId: "org-2" },
        encrypted,
      ),
    ).rejects.toThrow();
    await expect(
      decryptFieldCaptureSecrets(key, { ...context, capturedAtNs: 42n }, encrypted),
    ).rejects.toThrow();
  });

  it("rejects short passphrases, duplicate vaults and tampered verifiers", async () => {
    const storage = memoryStorage();
    await expect(
      createFieldVaultKey(storage, "principal-1", "short"),
    ).rejects.toThrow("at least 12");
    await createFieldVaultKey(storage, "principal-1", "correct horse battery");
    await expect(
      createFieldVaultKey(storage, "principal-1", "correct horse battery"),
    ).rejects.toThrow("already exists");

    const key = "kokonut-field-vault:principal-1";
    const record = JSON.parse(storage.getItem(key) ?? "{}") as {
      verifier: { ciphertext: string; iv: string };
    };
    record.verifier.ciphertext = "00".repeat(record.verifier.ciphertext.length / 2);
    storage.setItem(key, JSON.stringify(record));
    await expect(
      unlockFieldVaultKey(storage, "principal-1", "correct horse battery"),
    ).rejects.toThrow("incorrect or the vault is corrupt");
  });
});