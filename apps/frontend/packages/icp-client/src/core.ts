import type { ActorSubclass } from "@icp-sdk/core/agent";
import {
  idlFactory,
  type _SERVICE,
} from "./generated/declarations/kokonut_core.did";
import { createIcpActor, type IcpActorOptions } from "./actor";

export type KokonutCoreActor = ActorSubclass<_SERVICE>;
export type {
  CoreError,
  Membership,
  Organization,
  Profile,
  ResultMembership,
  ResultOrganization,
  ResultProfile,
  _SERVICE,
} from "./generated/declarations/kokonut_core.did";

export function createKokonutCoreActor(
  canisterId: string,
  options: IcpActorOptions = {},
): Promise<KokonutCoreActor> {
  return createIcpActor<_SERVICE>(canisterId, idlFactory, options);
}
