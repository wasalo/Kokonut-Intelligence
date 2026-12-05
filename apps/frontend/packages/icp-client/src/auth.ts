import { AuthClient } from "@icp-sdk/auth/client";
import type { HttpAgentOptions } from "@icp-sdk/core/agent";

export interface IcpAuthOptions {
  /**
   * Set explicitly for local replica or staging environments. Production uses
   * Internet Identity's default provider and the canister origin for derivation.
   */
  identityProvider?: {
    authorizeUrl: string | URL;
    canisterId: string;
  };
  /**
   * Set only after the corresponding Internet Identity alternative-origin
   * document and CORS behavior have been deployed and verified.
   */
  derivationOrigin?: string;
  /**
   * Agent options for the calls AuthClient makes to the identity provider.
   *
   * A local delegation is signed by the local replica's root key, so AuthClient
   * must verify against that key rather than the mainnet one. The actor already
   * has this decision; the auth client needs the same host and root-key policy
   * or a local sign-in fails certificate verification after the ceremony.
   */
  agentOptions?: Omit<HttpAgentOptions, "identity">;
}

export function createIcpAuthClient(options: IcpAuthOptions = {}): AuthClient {
  return new AuthClient({
    ...(options.identityProvider ? { identityProvider: options.identityProvider } : {}),
    ...(options.derivationOrigin ? { derivationOrigin: options.derivationOrigin } : {}),
    ...(options.agentOptions ? { agentOptions: options.agentOptions } : {}),
  });
}

export { AuthClient };
