export interface IcpIdempotencyAttempt {
  fingerprint: string;
  key: string;
}

// A retry reuses a key only for the same namespace, action, and payload. A
// changed payload is a different request and must not replay an earlier
// receipt. Keys are generated in the browser and never derived from secrets.
export function idempotencyKeyForPayload(
  previous: IcpIdempotencyAttempt | null,
  namespace: string,
  action: string,
  payload: unknown,
): IcpIdempotencyAttempt {
  const fingerprint = JSON.stringify(
    { namespace, action, payload },
    (_key, value: unknown) => (typeof value === "bigint" ? `${value}n` : value),
  );
  if (previous !== null && previous.fingerprint === fingerprint) return previous;
  return {
    fingerprint,
    key: `${namespace}-${action}-${globalThis.crypto.randomUUID()}`,
  };
}
