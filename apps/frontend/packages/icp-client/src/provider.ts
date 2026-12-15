import {
  createActor,
  type Kokonut_provider,
} from "./generated/kokonut_provider";

export type KokonutProviderActor = Kokonut_provider;

export function createKokonutProviderActor(
  canisterId: string,
  options: Parameters<typeof createActor>[1] = {},
): KokonutProviderActor {
  return createActor(canisterId, options);
}

export {
  AdapterDeliveryState,
  HttpMethod,
  HumanDisposition,
  ProviderKind,
  ProviderOperation,
  ProviderRetryDecision,
  ReconciliationResult as ProviderReconciliationResult,
} from "./generated/kokonut_provider";
export type {
  ProviderAuditEntry,
  ProviderAuditPage,
  ProviderCanisterError,
  ProviderConfig,
  ProviderConfigInput,
  ProviderConfigRecord,
  ProviderDispositionInput,
  ProviderHumanReview,
  ProviderRequest,
  ProviderRequestInput,
  ProviderRequestRecord,
  ProviderRequestSpec,
  ProviderResponse,
  SandboxResponse,
} from "./generated/kokonut_provider";
