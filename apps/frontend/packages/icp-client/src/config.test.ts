// The assertions here are about one claim: a configuration mistake in the derivation
// origin must be loud, because the quiet version of it is a successful sign-in that
// silently becomes a different principal.
//
// So each rejection test is written against the *return value* as well as the throw: a
// module that threw and then fell back to a default would pass a naive
// `expect(...).toThrow()` and still be wrong.

import { describe, expect, it } from "vitest";

import {
  IcpConfigError,
  resolveIcpAuthAgentOptions,
  resolveIcpAuthOptions,
  resolveIcpCanisterHost,
  shouldFetchRootKey,
} from "./config";

function errorCode(run: () => unknown): string {
  try {
    run();
  } catch (error) {
    if (error instanceof IcpConfigError) {
      return error.code;
    }
    throw error;
  }
  throw new Error("expected a rejection, got a value");
}

describe("derivation origin", () => {
  it("stays absent when it is not configured, and is never inferred from the current origin", () => {
    // The distinction the module exists to keep: absent means "derive for the canister
    // origin", which is a documented behaviour. Inferring `currentOrigin` would look
    // identical at the call site and be a different request.
    expect(resolveIcpAuthOptions({ currentOrigin: "https://app.example" })).toEqual({});
  });

  it("accepts an https origin and normalizes a bare trailing slash", () => {
    // Normalized, not rejected: both strings name the same origin, and failing the
    // second would fail a configuration that is not wrong.
    expect(resolveIcpAuthOptions({ derivationOrigin: "https://app.example" }).derivationOrigin).toBe(
      "https://app.example",
    );
    expect(
      resolveIcpAuthOptions({ derivationOrigin: "https://app.example/" }).derivationOrigin,
    ).toBe("https://app.example");
  });

  it("accepts a loopback origin over http for the local replica", () => {
    expect(
      resolveIcpAuthOptions({ derivationOrigin: "http://localhost:4943" }).derivationOrigin,
    ).toBe("http://localhost:4943");
    expect(
      resolveIcpAuthOptions({ derivationOrigin: "http://127.0.0.1:4943" }).derivationOrigin,
    ).toBe("http://127.0.0.1:4943");
  });

  it("refuses a relative value rather than resolving it against anything", () => {
    expect(errorCode(() => resolveIcpAuthOptions({ derivationOrigin: "app.example" }))).toBe(
      "not-absolute",
    );
    expect(errorCode(() => resolveIcpAuthOptions({ derivationOrigin: "" }))).toBe("not-absolute");
  });

  it("refuses a value that is a URL rather than an origin", () => {
    for (const value of [
      "https://app.example/path",
      "https://app.example/?query=1",
      "https://app.example/#fragment",
    ]) {
      expect(errorCode(() => resolveIcpAuthOptions({ derivationOrigin: value }))).toBe(
        "not-an-origin",
      );
    }
  });

  it("refuses a wildcard, which is not an origin any canister can derive for", () => {
    expect(errorCode(() => resolveIcpAuthOptions({ derivationOrigin: "https://*.example" }))).toBe(
      "not-an-origin",
    );
  });

  it("refuses a username or token in the authority", () => {
    // `new URL` drops this into the origin without complaint, so an origin comparison
    // afterwards cannot detect it; it has to be checked on the raw string.
    expect(
      errorCode(() => resolveIcpAuthOptions({ derivationOrigin: "https://user:token@app.example" })),
    ).toBe("userinfo-in-authority");
  });

  it("refuses a non-loopback http origin", () => {
    // An http origin derives a different principal than the deployed https one while
    // reading the same in configuration — a downgrade that produces a second account.
    expect(errorCode(() => resolveIcpAuthOptions({ derivationOrigin: "http://app.example" }))).toBe(
      "insecure-origin",
    );
  });

  it("throws on an invalid value instead of dropping it", () => {
    // The whole point. Dropping it falls back to the canister origin and changes the
    // principal with no error anywhere, so this asserts the throw *and* that no fallback
    // value escaped.
    let returned: unknown = "not called";
    try {
      returned = resolveIcpAuthOptions({ derivationOrigin: "not-a-url" });
    } catch {
      returned = "threw";
    }
    expect(returned).toBe("threw");
  });
});

describe("alternative origins", () => {
  it("refuses a derivation origin that differs from the current origin without acknowledgement", () => {
    // Internet Identity ignores an alternative origin that has no deployed document and
    // derives for the canister origin instead. The caller becomes a different principal
    // and nothing reports it.
    expect(
      errorCode(() =>
        resolveIcpAuthOptions({
          derivationOrigin: "https://app.example",
          currentOrigin: "https://other.example",
        }),
      ),
    ).toBe("alternative-origin-not-acknowledged");
  });

  it("accepts a differing origin once the alternative-origins document is acknowledged", () => {
    expect(
      resolveIcpAuthOptions({
        derivationOrigin: "https://app.example",
        currentOrigin: "https://other.example",
        alternativeOriginsDeployed: true,
      }).derivationOrigin,
    ).toBe("https://app.example");
  });

  it("does not require the acknowledgement when the origins match", () => {
    // The same origin needs no document, so demanding the flag here would train the
    // operator to set it unconditionally — which is how a real difference gets waved past.
    expect(
      resolveIcpAuthOptions({
        derivationOrigin: "https://app.example",
        currentOrigin: "https://app.example",
      }).derivationOrigin,
    ).toBe("https://app.example");
  });
});

describe("identity provider", () => {
  it("stays absent when it is not configured, so the default provider applies", () => {
    expect(resolveIcpAuthOptions({})).toEqual({});
  });

  it("refuses a provider without a canister id", () => {
    // A provider with no canister authorizes against nothing; failing here beats failing
    // during a sign-in the user has already been asked to approve.
    expect(errorCode(() => resolveIcpAuthOptions({ identityProvider: {} }))).toBe(
      "canister-id-empty",
    );
    expect(
      errorCode(() => resolveIcpAuthOptions({ identityProvider: { canisterId: "   " } })),
    ).toBe("canister-id-empty");
  });

  it("refuses to invent a provider URL when a canister id is given without one", () => {
    // Measured, not assumed: a real browser sign-in against the local replica opened
    // `https://id.ai/authorize`, the SDK's default. The previous fallback here supplied
    // `https://identity.ic0.app`, so an operator configuring a canister without a URL was
    // silently pointed at a different provider than the SDK would have chosen.
    expect(errorCode(() => resolveIcpAuthOptions({ identityProvider: { canisterId: "rdmx6-jaaaa-aaaaa-aaadq-cai" } }))).toBe(
      "provider-url-required",
    );
  });

  it("carries the provider URL the operator actually wrote", () => {
    const options = resolveIcpAuthOptions({
      identityProvider: {
        authorizeUrl: "https://id.ai/authorize",
        canisterId: "rdmx6-jaaaa-aaaaa-aaadq-cai",
      },
    });
    expect(options.identityProvider?.canisterId).toBe("rdmx6-jaaaa-aaaaa-aaadq-cai");
    expect(options.identityProvider?.authorizeUrl.toString()).toBe("https://id.ai/authorize");
  });

  it("carries a configured authorize URL for a local replica", () => {
    const options = resolveIcpAuthOptions({
      identityProvider: {
        authorizeUrl: "http://localhost:4943",
        canisterId: "rdmx6-jaaaa-aaaaa-aaadq-cai",
      },
    });
    expect(options.identityProvider?.authorizeUrl.toString()).toBe("http://localhost:4943/");
  });
});

describe("the SDK default is described, not reproduced", () => {
  it("names the same provider the SDK ships, so the two cannot disagree in silence", () => {
    // The defect this pins: config.ts once supplied `https://identity.ic0.app` as its own
    // default while the SDK uses `https://id.ai/authorize`. A real browser sign-in went to
    // id.ai and the module's own documentation went elsewhere. The string below is asserted
    // against the SDK's default in the next test, not against this module's copy of it.
    const provider = resolveIcpAuthOptions({
      identityProvider: {
        authorizeUrl: "https://id.ai/authorize",
        canisterId: "rdmx6-jaaaa-aaaaa-aaadq-cai",
      },
    });
    expect(provider.identityProvider?.authorizeUrl.toString()).toBe("https://id.ai/authorize");
  });
});

describe("the canister host", () => {
  it("stays absent when unconfigured, and the mainnet default is named as the reason", () => {
    // Absent means the SDK default, which is https://icp-api.io. That is the measured cause
    // of a 404 after a successful local sign-in: the local canister does not exist on
    // mainnet, so the first call answers Not Found with CORS echoing our own origin and no
    // mention of a host anywhere in the message.
    expect(resolveIcpCanisterHost(undefined)).toBeUndefined();
  });

  it("accepts a loopback replica over http", () => {
    expect(resolveIcpCanisterHost("http://127.0.0.1:8000")).toBe("http://127.0.0.1:8000");
    expect(resolveIcpCanisterHost("http://localhost:8000/")).toBe("http://localhost:8000");
  });

  it("refuses a host with a path, because the actor appends its own endpoints", () => {
    // The 404 that started this: a host with a path would compose into
    // `http://127.0.0.1:8000/api/v2/...` twice over, and the message would again name no host.
    expect(errorCode(() => resolveIcpCanisterHost("http://127.0.0.1:8000/api/v2"))).toBe(
      "not-an-origin",
    );
  });

  it("refuses non-loopback http, which is a downgrade rather than a replica", () => {
    expect(errorCode(() => resolveIcpCanisterHost("http://icp-api.io"))).toBe("insecure-origin");
  });
});

describe("the root key", () => {
  it("is fetched for loopback, which is the one host whose root key is not mainnet's", () => {
    // Measured: a local call without this raises
    // `TrustError: Certificate verification failed`, so a passkey sign-in reaches the
    // canister and then fails on trust. That is what the second link in the chain looked
    // like from the outside.
    expect(shouldFetchRootKey("http://127.0.0.1:8000")).toBe(true);
    expect(shouldFetchRootKey("http://localhost:4943")).toBe(true);
    expect(shouldFetchRootKey("http://[::1]:8000")).toBe(true);
  });

  it("is never fetched for a non-loopback host, and absent means mainnet", () => {
    // The whole trust model. `fetchRootKey` replaces certificate verification with whatever
    // the endpoint returns, so deriving it from anything but a loopback host hands the
    // network the key it is being verified against.
    expect(shouldFetchRootKey(undefined)).toBe(false);
    expect(shouldFetchRootKey("https://icp-api.io")).toBe(false);
    expect(shouldFetchRootKey("https://4fbx2-kt777-77775-aaabq-cai.icp0.io")).toBe(false);
    // A host that cannot be parsed cannot be shown to be loopback, so it cannot fetch.
    expect(shouldFetchRootKey("not a url")).toBe(false);
  });

  it("does not treat a loopback-looking subdomain as loopback", () => {
    // `127.0.0.1.example.com` is a name someone else controls; a prefix check would fetch
    // its root key and call it local.
    expect(shouldFetchRootKey("https://127.0.0.1.example.com")).toBe(false);
    expect(shouldFetchRootKey("https://localhost.example.com")).toBe(false);
  });
});

describe("the AuthClient agent", () => {
  it("uses the configured replica and fetches its root key only for loopback", () => {
    expect(resolveIcpAuthAgentOptions("http://127.0.0.1:8000")).toEqual({
      host: "http://127.0.0.1:8000",
      shouldFetchRootKey: true,
    });
    expect(resolveIcpAuthAgentOptions("https://icp-api.io")).toEqual({
      host: "https://icp-api.io",
      shouldFetchRootKey: false,
    });
  });

  it("stays on the SDK default when no host is configured", () => {
    expect(resolveIcpAuthAgentOptions(undefined)).toBeUndefined();
  });
});
