import { Actor, HttpAgent, type ActorSubclass } from "@icp-sdk/core/agent";
import { safeGetCanisterEnv } from "@icp-sdk/core/agent/canister-env";
import type { IDL } from "@icp-sdk/core/candid";
import type { Identity } from "@icp-sdk/core/agent";

export interface IcpActorOptions {
  identity?: Identity;
  host?: string | URL;
  rootKey?: Uint8Array;
  // Fetch the replica's root key before trusting any call.
  //
  // Callers must decide this from configuration (`shouldFetchRootKey`) and must not set it
  // for a non-loopback host: it replaces certificate verification with whatever the endpoint
  // returns, which on mainnet means trusting the network you are verifying.
  fetchRootKey?: boolean;
}

export async function createIcpActor<Service>(
  canisterId: string,
  interfaceFactory: IDL.InterfaceFactory,
  options: IcpActorOptions = {},
): Promise<ActorSubclass<Service>> {
  const canisterEnv = safeGetCanisterEnv();
  const agent = await HttpAgent.create({
    ...(options.identity ? { identity: options.identity } : {}),
    ...(options.host ? { host: options.host.toString() } : {}),
    rootKey: options.rootKey ?? canisterEnv?.IC_ROOT_KEY,
  });

  if (options.fetchRootKey === true) {
    // Only after the caller decided this, never from the host string here: an actor that
    // inferred it would make every non-loopback host one typo from a downgrade.
    await agent.fetchRootKey();
  }

  return Actor.createActor<Service>(interfaceFactory, { agent, canisterId });
}
