// Worker entry. Only /api/* reaches this script (`run_worker_first` in
// wrangler.jsonc); every other path is served from static assets first.
import cutoffs from "../data/curated/cutoffs-2025-2026.json" with { type: "json" };
import programmes from "../data/curated/programmes/programmes-2026.json" with { type: "json" };
import { buildIndex, handleGuide } from "./guide.js";

const index = buildIndex(cutoffs, programmes);

export default {
  async fetch(request, env) {
    const { pathname } = new URL(request.url);
    if (pathname === "/api/guide") return handleGuide(request, env, index);
    if (pathname.startsWith("/api/")) {
      return new Response(JSON.stringify({ error: "not_found" }), {
        status: 404,
        headers: { "content-type": "application/json; charset=utf-8", "cache-control": "no-store" },
      });
    }
    return env.ASSETS.fetch(request);
  },
};
