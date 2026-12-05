export { createIcpAuthClient, AuthClient, type IcpAuthOptions } from "./auth";
export { createIcpActor, type IcpActorOptions } from "./actor";
export {
  createKokonutCoreActor,
  type KokonutCoreActor,
  // The record types the canister exchanges. Re-exported because a consumer that can call
  // `get_my_profile` but cannot name `Profile` has to reach into the generated declarations
  // to type the answer — which is how a UI ends up parsing its own backend.
  type AuditEntry,
  type AuditPage,
  type CoreError,
  type Farm,
  type FarmInput,
  type FarmPage,
  type FarmSetupInput,
  type Location,
  type LocationFarmSetup,
  type LocationFarmSetupInput,
  type LocationInput,
  type LocationPage,
  type Membership,
  type MembershipPage,
  type MembershipRole,
  type Organization,
  type OrganizationPage,
  type Profile,
  type ResultAuditPage,
  type ResultFarm,
  type ResultFarmPage,
  type ResultLocation,
  type ResultLocationFarmSetup,
  type ResultLocationPage,
  type ResultMembership,
  type ResultMembershipPage,
  type ResultOrganization,
  type ResultOrganizationPage,
  type ResultProfile,
  type StorageState,
} from "./core";
export {
  IcpConfigError,
  resolveIcpAuthAgentOptions,
  resolveIcpAuthOptions,
  resolveIcpCanisterHost,
  shouldFetchRootKey,
  type IcpAuthConfig,
  type IcpConfigErrorCode,
} from "./config";
