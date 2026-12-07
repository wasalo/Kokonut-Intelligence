import type { ActorSubclass } from "@icp-sdk/core/agent";
import {
  idlFactory,
  type _SERVICE,
} from "./generated/declarations/kokonut_core.did";
import { createIcpActor, type IcpActorOptions } from "./actor";

export type KokonutCoreActor = ActorSubclass<_SERVICE>;
export type {
  AuditEntry,
  AuditPage,
  CoreError,
  // `Farm`, `Location`, `MembershipRole` and their `Result*` wrappers were added to the
  // canister in increments 4 and 4c and never re-exported here. Nothing noticed because no
  // consumer named them yet; a UI that calls `get_my_location` cannot be written without
  // them, since the alternative is reaching into the generated declarations.
  EncryptedObservationInput,
  EncryptedObservationPayload,
  Farm,
  FarmInput,
  FarmPage,
  FarmSetupInput,
  FirstTimeThroughYieldInput,
  FormulaId,
  Location,
  LocationFarmSetup,
  LocationFarmSetupInput,
  LocationInput,
  LocationPage,
  LossRateInput,
  Membership,
  MembershipPage,
  MembershipRole,
  MetricComputationRequest,
  MetricDefinition,
  MetricInput,
  MetricInputPayload,
  MetricUnit,
  MetricValue,
  MetricValuePage,
  MetricValueStatus,
  Observation,
  ObservationInput,
  ObservationPage,
  ObservationRework,
  ObservationStatus,
  Organization,
  OrganizationPage,
  Profile,
  PublicObservation,
  RecoveryPolicy,
  ResultAuditPage,
  ResultBlob,
  ResultEncryptedObservationPayload,
  ResultFarm,
  ResultFarmPage,
  ResultLocation,
  ResultLocationFarmSetup,
  ResultLocationPage,
  ResultMembership,
  ResultMembershipPage,
  ResultMetricDefinition,
  ResultMetricDefinitionList,
  ResultMetricValue,
  ResultMetricValuePage,
  ResultObservation,
  ResultObservationPage,
  ResultObservationRework,
  ResultOrganization,
  ResultOrganizationPage,
  ResultProfile,
  ResultPublicObservation,
  ResultRecoveryPolicy,
  ResultVetKeyConfig,
  ResultVetKeyPolicy,
  SourceRecordRef,
  StorageState,
  VetKeyConfig,
  VetKeyPolicyView,
  VetKeyUsage,
  _SERVICE,
} from "./generated/declarations/kokonut_core.did";

export function createKokonutCoreActor(
  canisterId: string,
  options: IcpActorOptions = {},
): Promise<KokonutCoreActor> {
  return createIcpActor<_SERVICE>(canisterId, idlFactory, options);
}
