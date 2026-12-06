import { describe, expect, it } from "vitest";

import type { KokonutCoreActor, VetKeyConfig } from "@kokonut/icp-client";

import { CoreErrorFailure } from "./locationSetupData";
import { configureVetKeyPolicy, getVetKeyPolicy } from "./vetKeyPolicyData";

function actorWith(overrides: Record<string, unknown>): KokonutCoreActor {
  return overrides as unknown as KokonutCoreActor;
}

const config = {
  key_name: "key_1",
  production_mode: true,
  max_cycles_per_derivation: 30_000_000_000n,
  max_cycles_per_window: 1_000_000_000_000n,
  window_seconds: 86_400n,
};

describe("vetKey policy data", () => {
  it("maps the policy and usage into UI-ready records", async () => {
    const actor = actorWith({
      get_vetkey_policy: async () => ({
        Ok: {
          config,
          usage: { window_started_at_ns: 42n, cycles_reserved: 10_000_000_000n },
        },
      }),
    });

    await expect(getVetKeyPolicy(actor)).resolves.toEqual({
      keyName: "key_1",
      productionMode: true,
      maxCyclesPerDerivation: 30_000_000_000n,
      maxCyclesPerWindow: 1_000_000_000_000n,
      windowSeconds: 86_400n,
      usage: { windowStartedAtNs: 42n, cyclesReserved: 10_000_000_000n },
    });
  });

  it("sends the complete configuration and returns the stored record", async () => {
    let captured: VetKeyConfig | null = null;
    const actor = actorWith({
      configure_vetkey_policy: async (input: VetKeyConfig) => {
        captured = input;
        return { Ok: input };
      },
    });

    await expect(
      configureVetKeyPolicy(actor, {
        keyName: "key_1",
        productionMode: true,
        maxCyclesPerDerivation: 30_000_000_000n,
        maxCyclesPerWindow: 1_000_000_000_000n,
        windowSeconds: 86_400n,
      }),
    ).resolves.toEqual({
      keyName: "key_1",
      productionMode: true,
      maxCyclesPerDerivation: 30_000_000_000n,
      maxCyclesPerWindow: 1_000_000_000_000n,
      windowSeconds: 86_400n,
    });
    expect(captured).toEqual(config);
  });

  it("surfaces policy errors", async () => {
    const actor = actorWith({
      configure_vetkey_policy: async () => ({ Err: { NotFound: null } }),
    });

    await expect(
      configureVetKeyPolicy(actor, {
        keyName: "test_key_1",
        productionMode: false,
        maxCyclesPerDerivation: 1n,
        maxCyclesPerWindow: 1n,
        windowSeconds: 1n,
      }),
    ).rejects.toBeInstanceOf(CoreErrorFailure);
  });
});
