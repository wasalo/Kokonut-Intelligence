import {
  createActor,
  type Kokonut_ops,
} from "./generated/kokonut_ops";

export type KokonutOpsActor = Kokonut_ops;

export function createKokonutOpsActor(
  canisterId: string,
  options: Parameters<typeof createActor>[1] = {},
): KokonutOpsActor {
  return createActor(canisterId, options);
}

export {
  RecoveryAction,
  RecoveryRequestStatus,
} from "./generated/kokonut_ops";
export type {
  BreakGlassInput,
  BreakGlassRecord,
  BreakGlassRequest,
  CanisterError as OpsCanisterError,
  ControllerPolicy,
  ControllerPolicyInput,
  OpsAuditEntry,
  OpsAuditPage,
  OwnershipTransferInput,
  OwnershipTransferRecord,
  OwnershipTransferRequest,
} from "./generated/kokonut_ops";
