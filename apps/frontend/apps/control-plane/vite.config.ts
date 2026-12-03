import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

const appRoot = fileURLToPath(new URL(".", import.meta.url));
const gatewayTarget = process.env.KOKONUT_GATEWAY_DEV_TARGET ?? "http://127.0.0.1:8000";

export default defineConfig({
  root: appRoot,
  base: "/",
  plugins: [react()],
  server: {
    host: "127.0.0.1",
    proxy: {
      // The IC HTTP API, proxied so the actor reaches the replica on the page's own origin.
      //
      // Measured cause of a 404 that read as a missing canister: the call went to
      // `http://127.0.0.1:5173/api/v2/...`, which this dev server answered with
      // `Access-Control-Allow-Origin: http://127.0.0.1:5173`, `Vary: Origin`,
      // `Keep-Alive: timeout=5` and an empty body — Vite's signature, not the replica's.
      // Proxying removes both the missing route and the cross-origin preflight that
      // motivated setting a host in the first place.
      "/api/v2": { target: gatewayTarget, changeOrigin: false },
      "/operator": { target: gatewayTarget, changeOrigin: false },
      "/api/mobile": { target: gatewayTarget, changeOrigin: false },
      "/participation": { target: gatewayTarget, changeOrigin: false },
      "/api/participation": { target: gatewayTarget, changeOrigin: false },
    },
  },
  build: {
    outDir: "dist",
    emptyOutDir: true,
  },
});
