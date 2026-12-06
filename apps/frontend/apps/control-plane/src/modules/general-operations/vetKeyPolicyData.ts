import type {
  KokonutCoreActor,
  VetKeyConfig,
  VetKeyPolicyView,
} from "@kokonut/icp-client";

import { unwrap } from "./locationSetupData";

export interface VetKeyConfigRecord {
  keyName: string;
  productionMode: boolean;
  maxCyclesPerDerivation: bigint;
  maxCyclesPerWindow: bigint;
  windowSeconds: bigint;
}

export interface VetKeyPolicyRecord extends VetKeyConfigRecord {
  usage: {
    windowStartedAtNs: bigint;
    cyclesReserved: bigint;
  };
}

function toConfigRecord(config: VetKeyConfig): VetKeyConfigRecord {
  return {
    keyName: config.key_name,
    productionMode: config.production_mode,
    maxCyclesPerDerivation: config.max_cycles_per_derivation,
    maxCyclesPerWindow: config.max_cycles_per_window,
    windowSeconds: config.window_seconds,
  };
}

function toPolicyRecord(view: VetKeyPolicyView): VetKeyPolicyRecord {
  return {
    ...toConfigRecord(view.config),
    usage: {
      windowStartedAtNs: view.usage.window_started_at_ns,
      cyclesReserved: view.usage.cycles_reserved,
    },
  };
}

export async function getVetKeyPolicy(
  actor: KokonutCoreActor,
): Promise<VetKeyPolicyRecord> {
  return toPolicyRecord(unwrap(await actor.get_vetkey_policy()));
}

export async function configureVetKeyPolicy(
  actor: KokonutCoreActor,
  config: VetKeyConfigRecord,
): Promise<VetKeyConfigRecord> {
  const input: VetKeyConfig = {
    key_name: config.keyName,
    production_mode: config.productionMode,
    max_cycles_per_derivation: config.maxCyclesPerDerivation,
    max_cycles_per_window: config.maxCyclesPerWindow,
    window_seconds: config.windowSeconds,
  };
  return toConfigRecord(unwrap(await actor.configure_vetkey_policy(input)));
}