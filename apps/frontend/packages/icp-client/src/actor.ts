import { Actor, HttpAgent, type ActorSubclass } from "@icp-sdk/core/agent";
import { safeGetCanisterEnv } from "@icp-sdk/core/agent/canister-env";
import type { IDL } from "@icp-sdk/core/candid";
import type { Identity } from "@icp-sdk/core/agent";

export interface IcpActorOptions {
  identity?: Identity;
  host?: string | URL;
  rootKey?: Uint8Array;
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

  return Actor.createActor<Service>(interfaceFactory, { agent, canisterId });
}
