import { readFileSync } from "node:fs";

import { describe, expect, it } from "vitest";

// The asset canister must serve the app shell for client-side routes. Without
// this rule the certified asset canister answers its default 404 for /session
// and every deep link, so the SPA never loads even though the same routes work
// under Vite.
function redirectRules(): string[][] {
  const contents = readFileSync(new URL("../public/_redirects", import.meta.url), "utf-8");
  return contents
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line !== "" && !line.startsWith("#"))
    .map((line) => line.split(/\s+/));
}

describe("the deployed SPA fallback", () => {
  it("serves index.html for client-side routes", () => {
    expect(redirectRules()).toContainEqual(["/*", "/index.html", "200"]);
  });

  it("keeps missing build output as an honest 404, declared before the catch-all", () => {
    const rules = redirectRules();
    const assets = ["/assets/*", "/404.html", "404"];
    const indexOf = (expected: string[]) =>
      rules.findIndex((rule) => rule.join(" ") === expected.join(" "));

    expect(rules).toContainEqual(assets);
    expect(indexOf(assets)).toBeGreaterThanOrEqual(0);
    expect(indexOf(assets)).toBeLessThan(indexOf(["/*", "/index.html", "200"]));
    expect(readFileSync(new URL("../public/404.html", import.meta.url), "utf-8")).toContain(
      "404",
    );
  });
});