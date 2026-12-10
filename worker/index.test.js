import { test } from "node:test";
import assert from "node:assert/strict";
import worker from "./index.js";

const ORIGIN = "https://unipath.example";

test("the real curated data builds an index the guide can answer from", async () => {
  const env = {
    ASSETS: { fetch: async () => new Response("asset") },
    AI: {
      run: async (_model, input) => {
        const facts = JSON.parse(input.messages[1].content.split("FACTS (JSON):\n")[1]);
        return { response: { answer: "Grounded.", checklist: [], missing: [], cited_ids: facts.map((f) => f.id) } };
      },
    },
  };
  const res = await worker.fetch(
    new Request(`${ORIGIN}/api/guide`, {
      method: "POST",
      headers: { "content-type": "application/json", origin: ORIGIN },
      body: JSON.stringify({
        question: "Medicine at Colombo?",
        course_slugs: ["medicine-university-of-colombo"],
        programme_ids: ["sliate-hndit"],
      }),
    }),
    env,
  );
  assert.equal(res.status, 200);
  const body = await res.json();
  const urls = body.sources.map((s) => s.url);
  assert.ok(urls.includes("/courses/medicine-university-of-colombo/"));
  assert.ok(urls.some((u) => u.startsWith("https://www.sliate.ac.lk/")));
});

test("other /api/ paths are 404 and the rest goes to static assets", async () => {
  const env = { ASSETS: { fetch: async () => new Response("asset") } };
  assert.equal((await worker.fetch(new Request(`${ORIGIN}/api/other`), env)).status, 404);
  assert.equal(await (await worker.fetch(new Request(`${ORIGIN}/`), env)).text(), "asset");
});
