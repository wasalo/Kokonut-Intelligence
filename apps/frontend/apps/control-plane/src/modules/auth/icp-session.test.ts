// Every case here is a state the UI must not confuse with "signed in", because the failure
// this module guards against is silent: a wrong derivation origin yields a principal that
// owns nothing, and an anonymous identity renders as a name in a header.
//
// The deployed canister answers `whoami` with `2vxsx-fae` for any unauthenticated caller —
// that is measured, not assumed — so the anonymous case is the one most likely to be hit by
// a broken flow and the one most likely to be mistaken for success.

import { describe, expect, it } from "vitest";

import type { Profile } from "@kokonut/icp-client";

import {
  createIcpSession,
  type IcpAuthSurface,
  type IcpSessionActor,
  type IcpSessionState,
} from "./icp-session";

const ANONYMOUS = "2vxsx-fae";
const ALICE = "aaaaa-aa";
const BOB = "bbbbb-bb";

function profileOf(principal: string): Profile {
  return { principal_id: principal, created_at_ns: 1_700_000_000_000_000_000n } as unknown as Profile;
}

interface AuthOptions {
  principal?: string | undefined;
  signInFails?: boolean;
  identityFails?: boolean;
}

function fakeAuth(options: AuthOptions = {}): IcpAuthSurface & { signedOut: number } {
  const surface = {
    signedOut: 0,
    async signIn() {
      if (options.signInFails) {
        throw new Error("the sign-in window was closed");
      }
      return { fake: "identity" };
    },
    async signOut() {
      surface.signedOut += 1;
    },
    getPrincipal() {
      if (options.principal === undefined) {
        return undefined;
      }
      return { toText: () => options.principal as string };
    },
    isAuthenticated() {
      return options.principal !== undefined;
    },
    async getIdentity() {
      if (options.identityFails) {
        throw new Error("the stored session is unreadable");
      }
      return { fake: "identity" };
    },
  };
  return surface;
}

interface ActorOptions {
  seenByCanister?: string;
  profile?: { Ok: Profile } | { Err: Record<string, unknown> };
}

function fakeActor(options: ActorOptions = {}): IcpSessionActor {
  const seen = options.seenByCanister ?? ALICE;
  return {
    async whoami() {
      return { toText: () => seen };
    },
    async get_my_profile() {
      return (options.profile ?? { Ok: profileOf(seen) }) as Awaited<
        ReturnType<IcpSessionActor["get_my_profile"]>
      >;
    },
  };
}

function sessionWith(auth: IcpAuthSurface, actor: IcpSessionActor) {
  return createIcpSession({
    auth,
    createActor: async () => actor,
    returnTo: "https://control-plane.example",
  });
}

describe("an anonymous identity is not a session", () => {
  it("refuses the principal the deployed canister returns for unauthenticated callers", async () => {
    // Measured against the local replica: `whoami` answers `2vxsx-fae` when nothing is
    // signed in. Treating that as a user shows a principal in the header that owns no
    // records, and every subsequent read returns NotFound for reasons the user cannot see.
    const session = sessionWith(
      fakeAuth({ principal: ANONYMOUS }),
      fakeActor({ seenByCanister: ANONYMOUS }),
    );

    const state = await session.signIn();

    expect(state.status).toBe("error");
    expect(state).not.toHaveProperty("principal");
    expect(session.getState()).toEqual(state);
  });

  it("refuses a sign-in that produced no principal at all", async () => {
    const session = sessionWith(fakeAuth({ principal: undefined }), fakeActor());
    expect((await session.signIn()).status).toBe("error");
  });
});

describe("a canister that sees another principal is an error, not a detail", () => {
  it("names the derivation origin when whoami disagrees with the signed-in principal", async () => {
    // This is the runtime shape of the failure the config module can only prevent
    // statically. Signing in "successfully" while the canister sees someone else means the
    // user reads records that are not theirs, or nothing, with no explanation anywhere.
    const session = sessionWith(
      fakeAuth({ principal: ALICE }),
      fakeActor({ seenByCanister: BOB, profile: { Ok: profileOf(BOB) } }),
    );

    const state = await session.signIn();

    expect(state.status).toBe("error");
    if (state.status !== "error") {
      throw new Error("unreachable");
    }
    expect(state.message).toContain("derivation origin");
    // Both principals are in the message: "wrong user" is not actionable, "you are
    // aaaaa-aa and the canister sees bbbbb-bb" is.
    expect(state.message).toContain(ALICE);
    expect(state.message).toContain(BOB);
  });
});

describe("a signed-in principal with and without a profile", () => {
  it("carries the profile when one exists", async () => {
    const auth = fakeAuth({ principal: ALICE });
    const session = sessionWith(auth, fakeActor({ profile: { Ok: profileOf(ALICE) } }));

    const state = await session.signIn();

    expect(state.status).toBe("signed-in");
    if (state.status !== "signed-in") {
      throw new Error("unreachable");
    }
    expect(state.principal).toBe(ALICE);
    expect(state.profile).not.toBeNull();
  });

  it("is still signed in when the profile does not exist yet", async () => {
    // `profile: null` is a first-time user, not a broken one. Collapsing NotFound into an
    // error here would make every new account look like a failure at the exact moment it
    // is working.
    const auth = fakeAuth({ principal: ALICE });
    const session = sessionWith(auth, fakeActor({ profile: { Err: { NotFound: null } } }));

    const state = await session.signIn();

    expect(state.status).toBe("signed-in");
    if (state.status !== "signed-in") {
      throw new Error("unreachable");
    }
    expect(state.profile).toBeNull();
    expect(session.getActor()).not.toBeNull();
  });

  it("reports an error for a profile read that failed for another reason", async () => {
    const auth = fakeAuth({ principal: ALICE });
    const session = sessionWith(auth, fakeActor({ profile: { Err: { StorageError: null } } }));

    expect((await session.signIn()).status).toBe("error");
  });
});

describe("the transitions a subscriber sees", () => {
  it("announces signing-in before the outcome, so a button can be disabled honestly", async () => {
    const auth = fakeAuth({ principal: ALICE });
    const states: IcpSessionState[] = [];
    const session = sessionWith(auth, fakeActor({ profile: { Ok: profileOf(ALICE) } }));
    session.subscribe((state) => states.push(state));

    await session.signIn();

    expect(states.map((state) => state.status)).toEqual(["signing-in", "signed-in"]);
  });

  it("stops notifying an unsubscribed listener", async () => {
    const auth = fakeAuth({ principal: ALICE });
    const session = sessionWith(auth, fakeActor());
    let calls = 0;
    const unsubscribe = session.subscribe(() => {
      calls += 1;
    });

    unsubscribe();
    await session.signIn();

    expect(calls).toBe(0);
  });
});

describe("a failed or abandoned sign-in", () => {
  it("reports a closed window as an error rather than staying in signing-in", async () => {
    const session = sessionWith(fakeAuth({ signInFails: true }), fakeActor());
    const state = await session.signIn();
    expect(state.status).toBe("error");
    expect(state).not.toHaveProperty("principal");
  });

  it("returns to signed-out on sign-out and drops the profile with it", async () => {
    const auth = fakeAuth({ principal: ALICE });
    const session = sessionWith(auth, fakeActor({ profile: { Ok: profileOf(ALICE) } }));
    await session.signIn();

    const state = await session.signOut();

    expect(state).toEqual({ status: "signed-out" });
    // The sign-out call has to reach the auth client. Asserted because the first version
    // of this module referenced `window` and therefore never got here outside a browser,
    // while still reporting signed-out.
    expect(auth.signedOut).toBe(1);
    // The profile must not survive the session: leaving it would render the previous
    // user's name after sign-out.
    expect(session.getState()).toEqual({ status: "signed-out" });
    expect(session.getActor()).toBeNull();
  });
});

describe("restoring a stored delegation", () => {
  it("signs in without opening a window when AuthClient already holds a session", async () => {
    const auth = fakeAuth({ principal: ALICE });
    const session = sessionWith(auth, fakeActor({ profile: { Ok: profileOf(ALICE) } }));

    const state = await session.restore();

    expect(state.status).toBe("signed-in");
    expect(session.getActor()).not.toBeNull();
    // Restore must not call the interactive sign-in path.
    expect(auth.signedOut).toBe(0);
  });

  it("stays signed out when there is no stored session", async () => {
    const session = sessionWith(fakeAuth({ principal: undefined }), fakeActor());

    const state = await session.restore();

    expect(state).toEqual({ status: "signed-out" });
    expect(session.getActor()).toBeNull();
  });

  it("does not restore a delegation the canister sees as another principal", async () => {
    const auth = fakeAuth({ principal: ALICE });
    const session = sessionWith(auth, fakeActor({ seenByCanister: BOB }));

    const state = await session.restore();

    expect(state.status).toBe("error");
    expect(session.getActor()).toBeNull();
  });

  it("reports a stored session that cannot be read", async () => {
    const auth = fakeAuth({ principal: ALICE, identityFails: true });
    const session = sessionWith(auth, fakeActor());

    const state = await session.restore();

    expect(state.status).toBe("error");
    expect(session.getActor()).toBeNull();
  });

  it("shares one restore between concurrent callers", async () => {
    const auth = fakeAuth({ principal: ALICE });
    let identities = 0;
    const original = auth.getIdentity.bind(auth);
    auth.getIdentity = async () => {
      identities += 1;
      return original();
    };
    const session = sessionWith(auth, fakeActor());

    const [first, second] = await Promise.all([session.restore(), session.restore()]);

    expect(first.status).toBe("signed-in");
    expect(second).toEqual(first);
    expect(identities).toBe(1);
  });
});
