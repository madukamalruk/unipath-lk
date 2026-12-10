import { test } from "node:test";
import assert from "node:assert/strict";
import worker from "./index.js";

const ORIGIN = "https://unipath.example";

test("the real curated data builds an index the guide can answer from", async () => {
  const seen = [];
  const env = {
    ASSETS: { fetch: async () => new Response("asset") },
    AI: {
      run: async (_model, input) => {
        const facts = JSON.parse(input.messages[1].content.split("Our 2025/26 records:\n")[1]);
        seen.push(...facts);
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

  // Every one of the 25 districts, in UGC order, with its own minimum or NQC.
  const med = seen.find((f) => f.id === "medicine-university-of-colombo");
  const list = med.text.match(/By district: (.*?)\.(?: |$)/)[1].split(", ");
  assert.equal(list.length, 25);
  assert.match(list[0], /^Colombo (\d\.\d{4}|NQC)$/);
  assert.match(list[24], /^Ratnapura (\d\.\d{4}|NQC)$/);
});

test("other /api/ paths are 404 and the rest goes to static assets", async () => {
  const env = { ASSETS: { fetch: async () => new Response("asset") } };
  assert.equal((await worker.fetch(new Request(`${ORIGIN}/api/other`), env)).status, 404);
  assert.equal(await (await worker.fetch(new Request(`${ORIGIN}/`), env)).text(), "asset");
});
