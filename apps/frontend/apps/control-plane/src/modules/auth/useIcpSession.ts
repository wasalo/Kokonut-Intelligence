import { useCallback, useEffect, useMemo, useState, useSyncExternalStore } from "react";
import {
  createIcpAuthClient,
  createKokonutCoreActor,
  resolveIcpAuthAgentOptions,
  resolveIcpAuthOptions,
  resolveIcpCanisterHost,
  shouldFetchRootKey,
  type KokonutCoreActor,
} from "@kokonut/icp-client";

import {
  createIcpSession,
  type IcpSession,
  type IcpSessionState,
} from "./icp-session";

// The configuration the control plane needs, as plain values.
//
// Passed in rather than read from `import.meta.env` here, so the hook is testable and the
// caller has to decide where configuration comes from. Nothing is inferred: an absent
// canister id is an absent canister id, not a default.
export interface IcpSessionConfig {
  canisterId?: string;
  // Optional integration canisters. They reuse the authenticated core agent
  // rather than creating a second identity/session.
  formsCanisterId?: string;
  opsCanisterId?: string;
  strategyCanisterId?: string;
  analyticsCanisterId?: string;
  fieldCanisterId?: string;
  importCanisterId?: string;
  providerCanisterId?: string;
  // The replica the canister lives on. Required in practice for anything but mainnet: the
  // agent defaults to https://icp-api.io, where a local canister answers 404.
  host?: string;
  derivationOrigin?: string;
  alternativeOriginsDeployed?: boolean;
  identityProvider?: {
    authorizeUrl?: string;
    canisterId?: string;
  };
}

export interface UseIcpSession {
  state: IcpSessionState;
  // The authenticated actor for the same identity the canister saw. Null in
  // every state except signed-in, so a caller cannot accidentally use an
  // actor left over from a previous session.
  actor: KokonutCoreActor | null;
  // True while an existing delegation is being restored on mount. Without it a
  // reload renders the signed-out UI for one frame before the session arrives.
  restoring: boolean;
  // Whether sign-in can even be attempted. False when configuration is missing, so the UI
  // can explain the absence instead of offering a button that fails for an unrelated reason.
  configured: boolean;
  signIn: () => Promise<void>;
  signOut: () => Promise<void>;
}

const SIGNED_OUT: IcpSessionState = { status: "signed-out" };

export function useIcpSession(config: IcpSessionConfig): UseIcpSession {
  const canisterId = (config.canisterId ?? "").trim();
  const configured = canisterId.length > 0;
  // Configuration is validated once, and a rejection is surfaced as state rather than thrown
  // during render: a bad derivation origin must not blank the page, it must say what is wrong.
  const configError = useMemo(() => {
    try {
      return {
        options: resolveIcpAuthOptions(config),
        host: resolveIcpCanisterHost(config.host),
        message: null as string | null,
      };
    } catch (error) {
      return {
        options: null,
        host: undefined,
        message: error instanceof Error ? error.message : "Auth configuration is invalid.",
      };
    }
  }, [
    config.canisterId,
    config.host,
    config.derivationOrigin,
    config.alternativeOriginsDeployed,
    config.identityProvider?.authorizeUrl,
    config.identityProvider?.canisterId,
  ]);

  // One session per configuration. Rebuilt when the canister or the resolved options change:
  // a session bound to a previous canister would answer `whoami` for it and compare against
  // the new one, which is exactly the mismatch the session treats as fatal.
  const session = useMemo<IcpSession<KokonutCoreActor> | null>(() => {
    if (!configured || configError.options === null) {
      return null;
    }
    const agentOptions = resolveIcpAuthAgentOptions(configError.host);
    return createIcpSession<KokonutCoreActor>({
      auth: createIcpAuthClient({
        ...configError.options,
        ...(agentOptions === undefined ? {} : { agentOptions }),
      }),
      createActor: (identity) =>
        createKokonutCoreActor(canisterId, {
          identity: identity as NonNullable<
            Parameters<typeof createKokonutCoreActor>[1]
          >["identity"],
          ...(configError.host === undefined ? {} : { host: configError.host }),
          // Derived from the host and nothing else, so a mainnet deployment cannot fetch.
          fetchRootKey: shouldFetchRootKey(configError.host),
        }),
      returnTo: typeof window === "undefined" ? undefined : window.location.origin,
    });
  }, [configured, canisterId, configError.options, configError.host]);

  // Restore an existing delegation once per session. This never opens the
  // Internet Identity window: it only asks AuthClient whether it already holds
  // a session, which is what makes a reload keep the user signed in.
  const [restoreSettled, setRestoreSettled] = useState(false);
  useEffect(() => {
    let active = true;
    setRestoreSettled(false);
    if (session === null) {
      setRestoreSettled(true);
      return () => {
        active = false;
      };
    }
    void session.restore().finally(() => {
      if (active) {
        setRestoreSettled(true);
      }
    });
    return () => {
      active = false;
    };
  }, [session]);

  const state = useSyncExternalStore(
    useCallback(
      (listener: () => void) => (session === null ? () => {} : session.subscribe(listener)),
      [session],
    ),
    () => (session === null ? SIGNED_OUT : session.getState()),
    () => SIGNED_OUT,
  );

  // A configuration rejection wins over the session's own state: the session was never
  // created, so it has nothing to say about why.
  const reportedState: IcpSessionState =
    configError.message === null ? state : { status: "error", message: configError.message };

  const signIn = useCallback(async () => {
    await session?.signIn();
  }, [session]);

  const signOut = useCallback(async () => {
    await session?.signOut();
  }, [session]);

  // Deliberately no sign-in on mount. The first version of this hook called `signIn()` in an
  // effect, which opens the Internet Identity window on every page load — a popup the user
  // did not ask for, dismissed as noise, and then indistinguishable from a session that
  // expired. `restore()` above is the different call: it only reuses a delegation the
  // AuthClient already holds and never opens a window.
  return {
    state: reportedState,
    actor:
      session !== null && reportedState.status === "signed-in" ? session.getActor() : null,
    restoring: session !== null && !restoreSettled,
    configured,
    signIn,
    signOut,
  };
}
