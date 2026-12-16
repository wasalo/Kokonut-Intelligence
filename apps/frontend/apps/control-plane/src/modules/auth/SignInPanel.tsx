import { useIcpSessionContext } from "./IcpSessionProvider";
import type { IcpSessionConfig } from "./useIcpSession";

// Where the configuration comes from, in one place.
//
// Read from Vite's environment rather than hardcoded, and every value stays optional: an
// unset canister id is reported as "not configured" instead of being replaced by a default
// that would sign the user in as a principal owning nothing. The local replica needs
// `VITE_KOKONUT_IDENTITY_PROVIDER_URL` because it is a different provider, not a different
// path — which is why it is configuration and not a branch on hostname.
export function configurationFromEnvironment(): IcpSessionConfig {
  const env = import.meta.env as Record<string, string | undefined>;
  return {
    canisterId: env.VITE_KOKONUT_CORE_CANISTER_ID,
    formsCanisterId: env.VITE_KOKONUT_FORMS_CANISTER_ID,
    opsCanisterId: env.VITE_KOKONUT_OPS_CANISTER_ID,
    strategyCanisterId: env.VITE_KOKONUT_STRATEGY_CANISTER_ID,
    analyticsCanisterId: env.VITE_KOKONUT_ANALYTICS_CANISTER_ID,
    fieldCanisterId: env.VITE_KOKONUT_FIELD_CANISTER_ID,
    importCanisterId: env.VITE_KOKONUT_IMPORT_CANISTER_ID,
    providerCanisterId: env.VITE_KOKONUT_PROVIDER_CANISTER_ID,
    // Without this the actor defaults to https://icp-api.io and a local canister answers
    // 404 after the passkey succeeds — measured, not hypothetical.
    host: env.VITE_KOKONUT_HOST,
    derivationOrigin: env.VITE_KOKONUT_DERIVATION_ORIGIN,
    alternativeOriginsDeployed: env.VITE_KOKONUT_ALTERNATIVE_ORIGINS_DEPLOYED === "true",
    identityProvider:
      env.VITE_KOKONUT_IDENTITY_CANISTER_ID === undefined
        ? undefined
        : {
            authorizeUrl: env.VITE_KOKONUT_IDENTITY_PROVIDER_URL,
            canisterId: env.VITE_KOKONUT_IDENTITY_CANISTER_ID,
          },
  };
}

// A principal is 63 characters of base32. Shown truncated with the full value in the title
// and in the copy affordance, because the truncated form is not the thing anyone verifies —
// it is only recognisable, and a user comparing accounts needs the whole string.
export function truncatePrincipal(principal: string): string {
  if (principal.length <= 15) {
    return principal;
  }
  return `${principal.slice(0, 8)}…${principal.slice(-5)}`;
}

export function SignInPanel({ config }: { config: IcpSessionConfig }) {
  const { state, configured, restoring, signIn, signOut } = useIcpSessionContext();
  if (!configured) {
    return (
      <section className="auth-panel" aria-labelledby="auth-panel-heading">
        <h2 id="auth-panel-heading">Session</h2>
        <p className="auth-panel__status">
          No core canister is configured, so there is nothing to sign in to. Set
          <code> VITE_KOKONUT_CORE_CANISTER_ID </code>
          to the deployed canister id. This is reported rather than defaulted: a sign-in
          against an assumed canister succeeds and then shows nothing.
        </p>
      </section>
    );
  }

  return (
    <section className="auth-panel" aria-labelledby="auth-panel-heading">
      <h2 id="auth-panel-heading">Session</h2>

      {/*
        The host and canister this page is actually using, named before anything is
        attempted. Added because a retry once hit a stale dev server with none of the fix in
        it, and the 404 was byte-identical to the one before the fix: nothing on the page said
        which address it was calling, so the two attempts were indistinguishable.
      */}
      <p className="auth-panel__target">
        Core canister <code>{config.canisterId ?? "(none configured)"}</code> on{" "}
        <code>{config.host ?? "https://icp-api.io (mainnet default)"}</code>
        {" · II "}
        {/*
          The identity provider, rendered for the same reason as the host: it failed to apply
          and the page said nothing, so the flow fell back to II's default canister and the
          error named a canister id that had never been configured.
        */}
        <code>
          {config.identityProvider?.canisterId ?? "(SDK default rdmx6-…)"}
        </code>
      </p>

      {restoring && state.status === "signed-out" && (
        <p className="auth-panel__status" role="status">Checking your ICP session…</p>
      )}

      {!restoring && state.status === "signed-out" && (
        <button type="button" className="auth-panel__button" onClick={() => void signIn()}>
          Sign in with Internet Identity
        </button>
      )}

      {state.status === "signing-in" && (
        <button type="button" className="auth-panel__button" disabled>
          Waiting for Internet Identity…
        </button>
      )}

      {state.status === "error" && (
        <p className="auth-panel__status auth-panel__status--error" role="alert">
          {state.message}
        </p>
      )}

      {state.status === "signed-in" && (
        <>
          <p className="auth-panel__principal" title={state.principal}>
            Signed in as <code>{truncatePrincipal(state.principal)}</code>
          </p>
          <p className="auth-panel__status">
            {state.profile === null
              ? "No profile exists for this principal yet."
              : "Profile found for this principal."}
          </p>
          <button type="button" className="auth-panel__button" onClick={() => void signOut()}>
            Sign out
          </button>
        </>
      )}
    </section>
  );
}
