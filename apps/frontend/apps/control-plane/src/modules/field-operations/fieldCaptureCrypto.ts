const TEXT_ENCODER = new TextEncoder();
const TEXT_DECODER = new TextDecoder();
const VAULT_VERSION = 1;
const DEFAULT_ITERATIONS = 250_000;
const MIN_ITERATIONS = 100_000;
const MAX_ITERATIONS = 2_000_000;
const MIN_PASSPHRASE_LENGTH = 12;
const MAX_PASSPHRASE_LENGTH = 1_024;
const KEY_PREFIX = "kokonut-field-vault:";
const VAULT_VERIFIER_TEXT = "kokonut-field-vault-verifier-v1";

export interface EncryptedFieldCapturePayload {
  ciphertext: Uint8Array;
  iv: Uint8Array;
}

export interface FieldCaptureSecrets {
  source: string;
  publicSummary: string | null;
}

export interface FieldCaptureContext {
  principal: string;
  localId: string;
  organizationId: string;
  locationId: string;
  farmId: string;
  capturedAtNs: bigint;
  publicConsent: boolean;
}

interface VaultVerifier {
  ciphertext: string;
  iv: string;
}

interface VaultRecord {
  version: number;
  salt: string;
  iterations: number;
  verifier: VaultVerifier;
}

function vaultKey(principal: string): string {
  return `${KEY_PREFIX}${encodeURIComponent(principal)}`;
}

function hex(bytes: Uint8Array): string {
  return [...bytes].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

function fromHex(value: string, label: string): Uint8Array {
  if (value.length === 0 || value.length % 2 !== 0 || !/^[0-9a-f]+$/i.test(value)) {
    throw new Error(`The queue passphrase record has an invalid ${label}.`);
  }
  const bytes = new Uint8Array(value.length / 2);
  for (let index = 0; index < bytes.length; index += 1) {
    bytes[index] = Number.parseInt(value.slice(index * 2, index * 2 + 2), 16);
  }
  return bytes;
}

function validatePassphrase(passphrase: string): void {
  if (passphrase.length < MIN_PASSPHRASE_LENGTH) {
    throw new Error(
      `The queue passphrase must be at least ${MIN_PASSPHRASE_LENGTH} characters.`,
    );
  }
  if (passphrase.length > MAX_PASSPHRASE_LENGTH) {
    throw new Error("The queue passphrase is too long.");
  }
}

function validIterations(value: unknown): value is number {
  return (
    typeof value === "number" &&
    Number.isSafeInteger(value) &&
    value >= MIN_ITERATIONS &&
    value <= MAX_ITERATIONS
  );
}

async function deriveVaultKey(
  passphrase: string,
  salt: Uint8Array,
  iterations: number,
): Promise<CryptoKey> {
  const material = await globalThis.crypto.subtle.importKey(
    "raw",
    TEXT_ENCODER.encode(passphrase),
    "PBKDF2",
    false,
    ["deriveKey"],
  );
  return globalThis.crypto.subtle.deriveKey(
    {
      name: "PBKDF2",
      hash: "SHA-256",
      salt: new Uint8Array(salt),
      iterations,
    },
    material,
    { name: "AES-GCM", length: 256 },
    false,
    ["encrypt", "decrypt"],
  );
}

function verifierAssociatedData(principal: string): Uint8Array {
  return TEXT_ENCODER.encode(
    JSON.stringify(["kokonut-field-vault-verifier-v1", principal]),
  );
}

async function createVerifier(
  key: CryptoKey,
  principal: string,
): Promise<VaultVerifier> {
  const iv = globalThis.crypto.getRandomValues(new Uint8Array(12));
  const ciphertext = new Uint8Array(
    await globalThis.crypto.subtle.encrypt(
      {
        name: "AES-GCM",
        iv,
        additionalData: new Uint8Array(verifierAssociatedData(principal)),
      },
      key,
      TEXT_ENCODER.encode(VAULT_VERIFIER_TEXT),
    ),
  );
  return { ciphertext: hex(ciphertext), iv: hex(iv) };
}

async function verifyVaultKey(
  key: CryptoKey,
  principal: string,
  verifier: VaultVerifier,
): Promise<void> {
  try {
    const plaintext = await globalThis.crypto.subtle.decrypt(
      {
        name: "AES-GCM",
        iv: new Uint8Array(fromHex(verifier.iv, "verifier IV")),
        additionalData: new Uint8Array(verifierAssociatedData(principal)),
      },
      key,
      new Uint8Array(fromHex(verifier.ciphertext, "verifier")),
    );
    if (TEXT_DECODER.decode(plaintext) !== VAULT_VERIFIER_TEXT) {
      throw new Error("verifier mismatch");
    }
  } catch {
    throw new Error("The queue passphrase is incorrect or the vault is corrupt.");
  }
}

export function hasFieldVault(storage: Storage, principal: string): boolean {
  return storage.getItem(vaultKey(principal)) !== null;
}

/// Create the per-principal passphrase vault. Only the salt, KDF parameters
/// and an encrypted verifier are persisted; neither the passphrase nor the
/// non-exportable AES key is written to storage.
export async function createFieldVaultKey(
  storage: Storage,
  principal: string,
  passphrase: string,
): Promise<CryptoKey> {
  validatePassphrase(passphrase);
  if (principal.trim() === "") {
    throw new Error("An Internet Identity principal is required.");
  }
  if (hasFieldVault(storage, principal)) {
    throw new Error("A queue passphrase already exists for this principal.");
  }
  const salt = globalThis.crypto.getRandomValues(new Uint8Array(16));
  const key = await deriveVaultKey(passphrase, salt, DEFAULT_ITERATIONS);
  const record: VaultRecord = {
    version: VAULT_VERSION,
    salt: hex(salt),
    iterations: DEFAULT_ITERATIONS,
    verifier: await createVerifier(key, principal),
  };
  storage.setItem(vaultKey(principal), JSON.stringify(record));
  return key;
}

/// Derive a key and prove it against the stored verifier before the caller may
/// use it. Without this check a wrong passphrase would appear to succeed when
/// the queue is empty and would encrypt new captures under an unrecoverable
/// key.
export async function unlockFieldVaultKey(
  storage: Storage,
  principal: string,
  passphrase: string,
): Promise<CryptoKey> {
  validatePassphrase(passphrase);
  const raw = storage.getItem(vaultKey(principal));
  if (raw === null) {
    throw new Error("No queue passphrase exists for this principal.");
  }
  let record: VaultRecord;
  try {
    record = JSON.parse(raw) as VaultRecord;
  } catch {
    throw new Error("The queue passphrase record is corrupt.");
  }
  if (
    record.version !== VAULT_VERSION ||
    typeof record.salt !== "string" ||
    !validIterations(record.iterations) ||
    typeof record.verifier !== "object" ||
    record.verifier === null ||
    typeof record.verifier.ciphertext !== "string" ||
    typeof record.verifier.iv !== "string"
  ) {
    throw new Error("The queue passphrase record is unsupported.");
  }
  const key = await deriveVaultKey(
    passphrase,
    fromHex(record.salt, "salt"),
    record.iterations,
  );
  await verifyVaultKey(key, principal, record.verifier);
  return key;
}

function associatedData(context: FieldCaptureContext): Uint8Array {
  return TEXT_ENCODER.encode(
    JSON.stringify([
      "kokonut-field-capture-payload-v1",
      context.principal,
      context.localId,
      context.organizationId,
      context.locationId,
      context.farmId,
      context.capturedAtNs.toString(),
      context.publicConsent,
    ]),
  );
}

async function digestHex(bytes: Uint8Array): Promise<string> {
  const copy = new Uint8Array(bytes);
  return hex(new Uint8Array(await globalThis.crypto.subtle.digest("SHA-256", copy)));
}

function contentDigestInput(
  source: string,
  publicSummary: string | null,
): Uint8Array {
  return TEXT_ENCODER.encode(JSON.stringify({ v: 1, source, publicSummary }));
}

export async function encryptFieldCaptureSecrets(
  key: CryptoKey,
  context: FieldCaptureContext,
  secrets: FieldCaptureSecrets,
): Promise<EncryptedFieldCapturePayload> {
  const source = secrets.source.trim();
  if (source === "") {
    throw new Error("The capture source must not be empty.");
  }
  const publicSummary = secrets.publicSummary?.trim() || null;
  // The plaintext digest lives inside the encrypted envelope. Storing it
  // beside the ciphertext would give anyone with IndexedDB read access an
  // offline dictionary oracle for low-entropy field notes.
  const digest = await digestHex(contentDigestInput(source, publicSummary));
  const plaintext = TEXT_ENCODER.encode(
    JSON.stringify({ v: 1, source, publicSummary, digest }),
  );
  const iv = globalThis.crypto.getRandomValues(new Uint8Array(12));
  const ciphertext = new Uint8Array(
    await globalThis.crypto.subtle.encrypt(
      { name: "AES-GCM", iv, additionalData: new Uint8Array(associatedData(context)) },
      key,
      plaintext,
    ),
  );
  return { ciphertext, iv };
}

export async function decryptFieldCaptureSecrets(
  key: CryptoKey,
  context: FieldCaptureContext,
  encrypted: EncryptedFieldCapturePayload,
): Promise<FieldCaptureSecrets> {
  const plaintext = new Uint8Array(
    await globalThis.crypto.subtle.decrypt(
      {
        name: "AES-GCM",
        iv: new Uint8Array(encrypted.iv),
        additionalData: new Uint8Array(associatedData(context)),
      },
      key,
      new Uint8Array(encrypted.ciphertext),
    ),
  );
  const decoded = JSON.parse(TEXT_DECODER.decode(plaintext)) as {
    v?: unknown;
    source?: unknown;
    publicSummary?: unknown;
    digest?: unknown;
  };
  if (
    decoded.v !== 1 ||
    typeof decoded.source !== "string" ||
    decoded.source.trim() === "" ||
    !(
      decoded.publicSummary === null ||
      typeof decoded.publicSummary === "string"
    ) ||
    typeof decoded.digest !== "string" ||
    !/^[0-9a-f]{64}$/.test(decoded.digest)
  ) {
    throw new Error("The decrypted capture has an unsupported shape.");
  }
  const expectedDigest = await digestHex(
    contentDigestInput(decoded.source, decoded.publicSummary),
  );
  if (expectedDigest !== decoded.digest) {
    throw new Error("The decrypted capture does not match its source digest.");
  }
  return { source: decoded.source, publicSummary: decoded.publicSummary };
}