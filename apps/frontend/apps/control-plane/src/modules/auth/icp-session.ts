// The Internet Identity session, as a state machine rather than a hook.
//
// Kept free of React so the transitions can be tested without a renderer: the interesting
// behaviour here is not rendering, it is what the session refuses to call "signed in".
//
// Two refusals are the reason this file exists at all.
//
// 1. An anonymous identity is not a session. `signIn` can resolve to the anonymous
//    principal — the deployed canister answers `whoami` with `2vxsx-fae` for any
//    unauthenticated caller — and rendering that as a signed-in user produces a principal
//    in the header that owns nothing.
//
// 2. A canister that sees a different principal than the one we signed in as is an error,
//    not a detail. This is the runtime shape of the failure that
//    `resolveIcpAuthOptions` can only prevent statically: a wrong derivation origin does
//    not fail, it silently becomes a different principal. Here it becomes visible, because
//    `whoami` is asked and compared instead of assumed to match.

import type { Profile } from "@kokonut/icp-client";

// The subset of `AuthClient` this module uses. Narrow on purpose: a test can supply the
// four methods and nothing else, and the module cannot reach for ambient session state it
// was not given.
export interface IcpAuthSurface {
  signIn(): Promise<unknown>;
  signOut(options?: { returnTo?: string }): Promise<void>;
  getPrincipal(): { toText(): string } | undefined;
  isAuthenticated(): boolean;
  // Restores the delegation AuthClient already holds. Used on mount so a
  // reload does not silently drop a signed-in user back to signed-out.
  getIdentity(): Promise<unknown>;
}

// The two canister calls this module makes, and nothing else.
export interface IcpSessionActor {
  whoami(): Promise<{ toText(): string }>;
  get_my_profile(): Promise<
    { Ok: Profile } | { Err: { NotFound: null } | Record<string, unknown> }
  >;
}

export type IcpSessionState =
  | { status: "signed-out" }
  | { status: "signing-in" }
  | { status: "signed-in"; principal: string; profile: Profile | null }
  | { status: "error"; message: string };

export interface IcpSessionDeps<TActor extends IcpSessionActor = IcpSessionActor> {
  auth: IcpAuthSurface;
  createActor: (identity: unknown) => Promise<TActor>;
  // Where Internet Identity should send the browser after sign-out.
  //
  // Passed in rather than read from `window.location` here. The first version of this
  // module reached for the global inside the same `try` as the sign-out call, so outside a
  // browser the reference threw, the `catch` swallowed it, and the state said signed-out
  // while the sign-out never ran. A test caught it; a browser never would have.
  returnTo?: string;
}

const ANONYMOUS_PRINCIPAL = "2vxsx-fae";

export interface IcpSession<TActor extends IcpSessionActor = IcpSessionActor> {
  getState(): IcpSessionState;
  // The actor is present only while signed in. It is the same actor that
  // answered whoami/get_my_profile, so a caller cannot pair a session with a
  // different identity's actor.
  getActor(): TActor | null;
  subscribe(listener: (state: IcpSessionState) => void): () => void;
  signIn(): Promise<IcpSessionState>;
  signOut(): Promise<IcpSessionState>;
  // Restores an existing delegation without opening a sign-in window.
  restore(): Promise<IcpSessionState>;
}

export function createIcpSession<TActor extends IcpSessionActor = IcpSessionActor>(
  deps: IcpSessionDeps<TActor>,
): IcpSession<TActor> {
  let state: IcpSessionState = { status: "signed-out" };
  let actor: TActor | null = null;
  let restoreInFlight: Promise<IcpSessionState> | null = null;
  const listeners = new Set<(state: IcpSessionState) => void>();

  function set(next: IcpSessionState): IcpSessionState {
    state = next;
    if (next.status !== "signed-in") {
      actor = null;
    }
    for (const listener of listeners) {
      listener(state);
    }
    return state;
  }

  // The shared half of sign-in and restore: verify the canister sees the
  // principal the browser authenticated, then load the profile.
  async function establish(identity: unknown): Promise<IcpSessionState> {
    const principal = deps.auth.getPrincipal()?.toText();
    if (principal === undefined || principal === ANONYMOUS_PRINCIPAL) {
      return set({
        status: "error",
        message:
          "Sign-in completed without a principal. An anonymous identity is not a session.",
      });
    }

    let candidate: TActor;
    let seenByCanister: string;
    try {
      candidate = await deps.createActor(identity);
      seenByCanister = (await candidate.whoami()).toText();
    } catch (error) {
      return set({
        status: "error",
        message:
          error instanceof Error ? error.message : "The canister did not answer whose call it was.",
      });
    }

    if (seenByCanister !== principal) {
      // The state the derivation-origin mistake produces: we hold a principal and the
      // canister holds a different one. Signing in "successfully" here would show records
      // that are not ours, or nothing at all, with no explanation.
      return set({
        status: "error",
        message:
          `The canister sees ${seenByCanister} but this browser signed in as ${principal}. ` +
          "The identity is being derived for a different origin than the canister expects — " +
          "check the derivation origin configuration.",
      });
    }

    let profile: Profile | null = null;
    try {
      const result = await candidate.get_my_profile();
      if ("Ok" in result) {
        profile = result.Ok;
      } else if (!("NotFound" in result.Err)) {
        return set({
          status: "error",
          message: "The canister answered the profile read with an error.",
        });
      }
    } catch (error) {
      return set({
        status: "error",
        message: error instanceof Error ? error.message : "The profile read was rejected.",
      });
    }

    // `profile: null` is a real state, not a failure: a principal with no profile yet can
    // create one. Collapsing it into an error would make a first-time user look broken.
    actor = candidate;
    return set({ status: "signed-in", principal, profile });
  }

  async function signIn(): Promise<IcpSessionState> {
    set({ status: "signing-in" });

    let identity: unknown;
    try {
      identity = await deps.auth.signIn();
    } catch (error) {
      // A dismissed sign-in window is not a failure worth alarming the user about, but it
      // is also not a session: the state says signed-out, not signed-in-with-no-profile.
      return set({
        status: "error",
        message: error instanceof Error ? error.message : "Sign-in did not complete.",
      });
    }
    return establish(identity);
  }

  async function restore(): Promise<IcpSessionState> {
    if (state.status === "signed-in") {
      return state;
    }
    if (restoreInFlight !== null) {
      return restoreInFlight;
    }
    restoreInFlight = (async () => {
      let authenticated = false;
      try {
        authenticated = deps.auth.isAuthenticated();
      } catch {
        return set({ status: "signed-out" });
      }
      if (!authenticated) {
        return set({ status: "signed-out" });
      }
      let identity: unknown;
      try {
        identity = await deps.auth.getIdentity();
      } catch (error) {
        return set({
          status: "error",
          message:
            error instanceof Error ? error.message : "The stored session could not be restored.",
        });
      }
      return establish(identity);
    })();
    try {
      return await restoreInFlight;
    } finally {
      restoreInFlight = null;
    }
  }

  async function signOut(): Promise<IcpSessionState> {
    try {
      await deps.auth.signOut(deps.returnTo === undefined ? undefined : { returnTo: deps.returnTo });
    } catch (error) {
      // The browser session is gone either way once the user asked; reporting a failure
      // here would leave the UI claiming to be signed in when the delegation is not.
      void error;
    }
    actor = null;
    return set({ status: "signed-out" });
  }

  return {
    getState: () => state,
    getActor: () => actor,
    subscribe(listener) {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    signIn,
    signOut,
    restore,
  };
}
