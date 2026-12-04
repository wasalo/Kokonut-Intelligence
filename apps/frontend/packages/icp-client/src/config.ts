// Auth configuration, validated rather than trusted.
//
// The decision this module encodes: a wrong `derivationOrigin` does not fail. It silently
// produces a *different principal* than the one that owns the caller's records, so the
// sign-in succeeds and the account is empty. That is the failure mode worth spending
// validation on — nothing in the browser says "you are the wrong user", and the only
// evidence is data that is not there.
//
// So configuration is required to be explicit and is checked before it reaches
// `AuthClient`:
//
// - a value that is present but invalid **throws**; it is never dropped. Dropping it
//   falls back to the canister's own origin and changes the principal, which is the exact
//   silent substitution this module exists to prevent;
// - a derivation origin that is not the app's own origin requires an explicit
//   `alternativeOriginsDeployed` acknowledgement, because Internet Identity only honours
//   it when the alternative-origins document is deployed and verified;
// - nothing is inferred from `window.location`. Absence stays absence.
//
// The rule the tests keep returning to: everything this module returns must be a decision
// the operator wrote down.

import type { HttpAgentOptions } from "@icp-sdk/core/agent";

import type { IcpAuthOptions } from "./auth";

export type IcpConfigErrorCode =
  | "not-absolute"
  | "not-an-origin"
  | "insecure-origin"
  | "userinfo-in-authority"
  | "alternative-origin-not-acknowledged"
  | "canister-id-empty"
  | "provider-url-required";

export class IcpConfigError extends Error {
  readonly code: IcpConfigErrorCode;
  readonly field: string;

  constructor(code: IcpConfigErrorCode, field: string, message: string) {
    super(`${field}: ${message}`);
    this.name = "IcpConfigError";
    this.code = code;
    this.field = field;
  }
}

// Raw configuration, as it arrives from the environment or a config file.
export interface IcpAuthConfig {
  // Origin that Internet Identity should derive the principal for.
  derivationOrigin?: string;
  // Set only when the alternative-origins document for `derivationOrigin` has been
  // deployed and verified.
  alternativeOriginsDeployed?: boolean;
  // The origin this client actually runs on, for comparison. Never used to fill in.
  currentOrigin?: string;
  identityProvider?: {
    authorizeUrl?: string;
    canisterId?: string;
  };
}

const LOOPBACK_HOSTS = new Set(["localhost", "127.0.0.1", "[::1]", "::1"]);

// `icp` serves a local canister frontend at `<canister-id>.localhost:8000`, so the boundary
// between loopback and the network is the `.localhost` suffix, not an exact match. That
// distinction cost a real sign-in attempt: `xgyck-…-cai.localhost` was refused as an insecure
// non-loopback origin, so the provider was dropped and the flow silently fell back to II's
// default canister `rdmx6-…` — which this replica does not host.
function isLoopbackHostname(hostname: string): boolean {
    return LOOPBACK_HOSTS.has(hostname) || hostname.endsWith(".localhost");
}

// The authority of an absolute URL: everything between "//" and the next "/", "?" or "#".
function authorityOf(raw: string): string {
  const schemeEnd = raw.indexOf("//");
  if (schemeEnd === -1) {
    return "";
  }
  const rest = raw.slice(schemeEnd + 2);
  const end = rest.search(/[/?#]/);
  return end === -1 ? rest : rest.slice(0, end);
}

// Parse one configured value into an origin.
//
// A bare trailing "/" is normalized away rather than rejected: `https://app.example` and
// `https://app.example/` are the same origin, and rejecting the second would fail a
// configuration that is not actually wrong. Any other path, query or fragment is a
// different resource and is refused — an origin with a path is a sign the value was copied
// from a URL bar rather than from the deployment's origin.
function parseOrigin(raw: string, field: string): string {
  const trimmed = raw.trim();
  if (trimmed.length === 0) {
    throw new IcpConfigError("not-absolute", field, "must not be empty");
  }
  if (trimmed.includes("*")) {
    throw new IcpConfigError("not-an-origin", field, "must be a single origin, not a wildcard");
  }
  // Checked on the raw string because `new URL` drops userinfo into the origin silently,
  // so an origin comparison afterwards cannot tell the difference.
  if (authorityOf(trimmed).includes("@")) {
    throw new IcpConfigError(
      "userinfo-in-authority",
      field,
      "must not carry a username or token in the authority",
    );
  }

  let url: URL;
  try {
    url = new URL(trimmed);
  } catch {
    throw new IcpConfigError(
      "not-absolute",
      field,
      `must be an absolute URL such as https://app.example, got ${JSON.stringify(trimmed)}`,
    );
  }

  if (url.search !== "" || url.hash !== "") {
    throw new IcpConfigError("not-an-origin", field, "must not carry a query or fragment");
  }
  // `new URL("https://x.example/").pathname` is "/", so a bare slash is allowed and any
  // other path is not. This is the difference between a normalized origin and a URL.
  if (url.pathname !== "/" && url.pathname !== "") {
    throw new IcpConfigError("not-an-origin", field, "must be an origin, not a path");
  }
  if (url.protocol !== "https:" && url.protocol !== "http:") {
    throw new IcpConfigError("not-an-origin", field, `unsupported scheme ${url.protocol}`);
  }

  const isLoopback = isLoopbackHostname(url.hostname);
  if (url.protocol === "http:" && !isLoopback) {
    throw new IcpConfigError(
      "insecure-origin",
      field,
      "must use https unless it is loopback; an http origin derives a different principal " +
        "than the deployed https one while looking identical in configuration",
    );
  }

  return url.origin;
}

// Parse a provider URL, which is not an origin.
//
// The SDK default is `https://id.ai/authorize` — a path, deliberately. Validating it with the
// origin-only rules above refused the value the SDK itself ships, which is how this was found:
// a passing origin check was rejecting the real provider. So a provider URL keeps its path and
// loses only what would make it ambiguous (query, fragment, userinfo, wildcard, plain http
// outside loopback).
function parseProviderUrl(raw: string, field: string): string {
  const trimmed = raw.trim();
  if (trimmed.length === 0 || trimmed.includes("*")) {
    throw new IcpConfigError("not-an-origin", field, "must be a single URL, not a wildcard");
  }
  if (authorityOf(trimmed).includes("@")) {
    throw new IcpConfigError(
      "userinfo-in-authority",
      field,
      "must not carry a username or token in the authority",
    );
  }

  let url: URL;
  try {
    url = new URL(trimmed);
  } catch {
    throw new IcpConfigError(
      "not-absolute",
      field,
      `must be an absolute URL such as https://id.ai/authorize, got ${JSON.stringify(trimmed)}`,
    );
  }

  if (url.search !== "" || url.hash !== "") {
    throw new IcpConfigError("not-an-origin", field, "must not carry a query or fragment");
  }
  if (url.protocol !== "https:" && url.protocol !== "http:") {
    throw new IcpConfigError("not-an-origin", field, `unsupported scheme ${url.protocol}`);
  }
  if (url.protocol === "http:" && !isLoopbackHostname(url.hostname)) {
    throw new IcpConfigError(
      "insecure-origin",
      field,
      "must use https unless it is loopback; a local replica is the only provider reachable " +
        "over plain http",
    );
  }

  return url.toString();
}

// Whether this host needs the replica's root key fetched before any call is trusted.
//
// `fetchRootKey()` replaces certificate verification with whatever the endpoint hands back.
// That is correct for a local replica — whose root key is not the mainnet one, so an
// unpinned call raises `TrustError: Certificate verification failed` — and it is a
// catastrophic default anywhere else, because it means a mainnet caller accepts a root key
// from the network it is trying to verify.
//
// So the answer is derived from the host and nothing else, and the only host that may fetch
// is loopback. Absent host means the SDK default, which is mainnet: no fetch. This function
// returning true is the *only* way a fetch happens, so widening it is a visible change here
// rather than a stray call site.
export function shouldFetchRootKey(host: string | undefined): boolean {
  if (host === undefined) {
    return false;
  }
  let parsed: URL;
  try {
    parsed = new URL(host);
  } catch {
    // An unparseable host cannot be shown to be loopback, so it cannot fetch.
    return false;
  }
  return isLoopbackHostname(parsed.hostname);
}

// AuthClient makes its own calls to the identity provider to mint and revoke
// delegations. Those calls must go to the same replica as the actor and verify
// against the same root key; otherwise a local sign-in completes the ceremony
// and then fails certificate verification.
export function resolveIcpAuthAgentOptions(
  host: string | undefined,
): Pick<HttpAgentOptions, "host" | "shouldFetchRootKey"> | undefined {
  if (host === undefined) {
    return undefined;
  }
  return { host, shouldFetchRootKey: shouldFetchRootKey(host) };
}

// Resolve raw configuration into the options `AuthClient` takes.
//
// Returns `{}` for an absent derivation origin on purpose: that is the documented
// behaviour of requesting an identity for the canister's own origin, and it is *not* the
// same as inferring an origin. The test for that distinction exists because the two look
// identical at the call site.
// Resolve the host the canister actor talks to.
//
// This exists because of a measured 404, not a hypothesis. `HttpAgent` picks its host with:
//
//     if (location && knownHost) {
//         host = new URL(`${location.protocol}//${knownHost}...`);
//     } else {
//         host = new URL('https://icp-api.io');
//     }
//
// `knownHost` is derived from the boundary-node domain, so on `http://127.0.0.1:5173` there
// is none and the agent falls through to **mainnet**. The local canister `4fbx2-…` does not
// exist there, so the first call after a successful passkey sign-in answers `404 Not Found`
// with CORS echoing our own origin — a message that names no host and therefore no cause.
//
// So the host is configuration, like the derivation origin and the provider URL. Absent
// stays absent and the SDK default applies; that default is documented here because it is
// mainnet, and a local deployment that relies on it is the bug.
export function resolveIcpCanisterHost(raw: string | undefined): string | undefined {
  if (raw === undefined) {
    return undefined;
  }
  return parseOrigin(raw, "host");
}

export function resolveIcpAuthOptions(config: IcpAuthConfig = {}): IcpAuthOptions {
  const options: IcpAuthOptions = {};

  if (config.derivationOrigin !== undefined) {
    const derivationOrigin = parseOrigin(config.derivationOrigin, "derivationOrigin");

    if (config.currentOrigin !== undefined) {
      const currentOrigin = parseOrigin(config.currentOrigin, "currentOrigin");
      if (derivationOrigin !== currentOrigin && config.alternativeOriginsDeployed !== true) {
        throw new IcpConfigError(
          "alternative-origin-not-acknowledged",
          "derivationOrigin",
          `differs from currentOrigin (${currentOrigin}) but alternativeOriginsDeployed is ` +
            "not set. Internet Identity ignores an unlisted alternative origin and derives " +
            "for the canister origin instead, so the caller becomes a different principal " +
            "with no error anywhere",
        );
      }
    }

    options.derivationOrigin = derivationOrigin;
  }

  if (config.identityProvider !== undefined) {
    const canisterId = config.identityProvider.canisterId?.trim() ?? "";
    if (canisterId.length === 0) {
      throw new IcpConfigError(
        "canister-id-empty",
        "identityProvider.canisterId",
        "must be set when identityProvider is configured; a provider without a canister " +
          "authorizes against nothing",
      );
    }
    // The provider URL is required rather than defaulted here.
    //
    // The first version of this module supplied `https://identity.ic0.app` when a canister id
    // was configured without a URL. The SDK's actual default is `https://id.ai/authorize`, so
    // that fallback pointed whoever used it at a *different provider* than the one the SDK
    // would have chosen — silent, and the same substitution this module exists to prevent. A
    // measured browser sign-in caught it: the flow opened id.ai while this file claimed
    // ic0.app.
    //
    // So there is no default. Leaving `identityProvider` out entirely still uses the SDK
    // default, which is the honest way to ask for it.
    if (config.identityProvider.authorizeUrl === undefined) {
      throw new IcpConfigError(
        "provider-url-required",
        "identityProvider.authorizeUrl",
        "must be set when identityProvider is configured. Leaving identityProvider out entirely " +
          "uses the SDK default (https://id.ai/authorize); naming a canister without a URL is " +
          "neither, and this module will not invent one",
      );
    }

    options.identityProvider = {
      authorizeUrl: new URL(
        parseProviderUrl(config.identityProvider.authorizeUrl, "identityProvider.authorizeUrl"),
      ),
      canisterId,
    };
  }

  return options;
}
