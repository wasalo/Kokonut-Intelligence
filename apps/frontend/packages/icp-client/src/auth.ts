import { AuthClient } from "@icp-sdk/auth/client";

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
}

export function createIcpAuthClient(options: IcpAuthOptions = {}): AuthClient {
  return new AuthClient({
    ...(options.identityProvider ? { identityProvider: options.identityProvider } : {}),
    ...(options.derivationOrigin ? { derivationOrigin: options.derivationOrigin } : {}),
  });
}

export { AuthClient };
