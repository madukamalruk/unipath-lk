// Run: node --test worker/
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  DISCLAIMER,
  MAX_BODY,
  buildIndex,
  buildMessages,
  courseFact,
  courseSlug,
  formatZ,
  handleGuide,
  parseRequest,
  retrieve,
  verify,
} from "./guide.js";

const cutoffs = {
  academic_year: "2025/2026",
  source_url: "https://www.ugc.ac.lk/cop.pdf",
  checked_on: "2026-12-05",
  districts: ["Colombo", "Gampaha", "Kandy"],
  courses: [
    {
      course: "MEDICINE",
      university: "University of Colombo",
      all_island_merit: false,
      aptitude_test: false,
      minimum_z: [22721, null, 20500],
    },
    {
      course: "ARCHITECTURE",
      university: "University of Moratuwa",
      all_island_merit: true,
      aptitude_test: true,
      minimum_z: [null, null, null],
    },
  ],
};
const programmes = {
  programmes: [
    {
      id: "sliate-hndit",
      name: "Higher National Diploma in Information Technology (HNDIT)",
      provider: "SLIATE",
      provider_kind: "sliate",
      duration: "2½ years",
      intake: "Academic year 2026",
      entry_text: "Passed the G.C.E. (A/L) examination in one sitting in any stream.",
      fee_summary: "Free of charge for full-time programmes",
      source_url: "https://www.sliate.ac.lk/guide.pdf",
      checked_on: "2026-12-05",
    },
    {
      id: "acme-bsc",
      name: "BSc in Business",
      provider: "Acme Campus",
      provider_kind: "private",
      entry_text: "Three A/L passes.",
      source_url: "https://acme.example/bsc",
      checked_on: "2026-12-01",
    },
  ],
};
const index = buildIndex(cutoffs, programmes);

test("course slugs match the Rust course_slug", () => {
  assert.equal(courseSlug("ENGINEERING", "University of Moratuwa"), "engineering-university-of-moratuwa");
  assert.equal(courseSlug("FOOD SCIENCE & NUTRITION", "Wayamba  University"), "food-science-nutrition-wayamba-university");
  assert.equal(courseSlug("APPLIED SCIENCES (BIO.SC)", "U"), "applied-sciences-bio-sc-u");
});

test("Z-scores keep four decimals and their sign", () => {
  assert.equal(formatZ(22721), "2.2721");
  assert.equal(formatZ(-1234), "-0.1234");
  assert.equal(formatZ(5), "0.0005");
});

test("requests: only the question and public IDs, nothing else", () => {
  const ok = parseRequest(JSON.stringify({ question: "  What is NQC? ", course_slugs: [], programme_ids: ["sliate-hndit"] }));
  assert.deepEqual(ok, { ok: true, value: { question: "What is NQC?", course_slugs: [], programme_ids: ["sliate-hndit"] } });
  assert.equal(parseRequest(JSON.stringify({ question: "Q" })).ok, true);

  const bad = [
    "not json",
    "[]",
    JSON.stringify({}),
    JSON.stringify({ question: "" }),
    JSON.stringify({ question: "   " }),
    JSON.stringify({ question: "x".repeat(501) }),
    JSON.stringify({ question: "Q", z: "1.2345" }),
    JSON.stringify({ question: "Q", district: "Colombo" }),
    JSON.stringify({ question: 5 }),
    JSON.stringify({ question: "Q", course_slugs: "medicine" }),
    JSON.stringify({ question: "Q", course_slugs: ["Has Space"] }),
    JSON.stringify({ question: "Q", programme_ids: Array(11).fill("a") }),
  ];
  for (const b of bad) {
    const r = parseRequest(b);
    assert.equal(r.ok, false, b);
    assert.equal(r.status, 400, b);
  }
  assert.equal(parseRequest("x".repeat(MAX_BODY + 1)).status, 413);
});

test("retrieval keeps known picked IDs, drops unknown ones, and matches words", () => {
  const facts = retrieve(index, {
    question: "Is architecture hard to get?",
    course_slugs: ["medicine-university-of-colombo", "made-up-course"],
    programme_ids: ["nope"],
  });
  const ids = facts.map((f) => f.id);
  assert.equal(ids[0], "medicine-university-of-colombo");
  assert.ok(ids.includes("architecture-university-of-moratuwa"));
  assert.ok(!ids.includes("made-up-course"));
  assert.ok(!ids.includes("nope"));

  const med = facts.find((f) => f.id === "medicine-university-of-colombo");
  assert.match(med.text, /Lowest: 2\.0500 \(Kandy\)\. Highest: 2\.2721 \(Colombo\)/);
  assert.match(med.text, /NQC \(no qualified candidates\) in 1 district/);
  assert.equal(med.url, "/courses/medicine-university-of-colombo/");
  assert.match(med.text, /Selection by district/);
  assert.match(med.text, /No aptitude test/);

  const arch = facts.find((f) => f.id === "architecture-university-of-moratuwa");
  assert.match(arch.text, /No cut-off published/);
  assert.match(arch.text, /aptitude test/);
});

test("unknown fees stay unknown, never zero", () => {
  const [acme] = retrieve(index, { question: "?", course_slugs: [], programme_ids: ["acme-bsc"] });
  assert.match(acme.text, /Fees unverified/);
  assert.doesNotMatch(acme.text, /\b0\b/);
  const [hnd] = retrieve(index, { question: "?", course_slugs: [], programme_ids: ["sliate-hndit"] });
  assert.match(hnd.text, /Free of charge/);
  assert.equal(hnd.url, "https://www.sliate.ac.lk/guide.pdf");
});

test("the prompt carries the question and facts, and forbids guessing", () => {
  const facts = retrieve(index, { question: "medicine", course_slugs: [], programme_ids: [] });
  const [sys, user] = buildMessages("medicine?", facts);
  assert.equal(sys.role, "system");
  assert.match(sys.content, /only from the records/i);
  assert.match(sys.content, /never predict/i);
  assert.match(user.content, /medicine\?/);
  assert.match(user.content, /medicine-university-of-colombo/);
});

test("course facts name the lowest and highest districts and list every district", () => {
  const f = courseFact(cutoffs.courses[0], cutoffs);
  assert.match(f.text, /Lowest: 2\.0500 \(Kandy\)/);
  assert.match(f.text, /Highest: 2\.2721 \(Colombo\)/);
  assert.match(f.text, /By district: Colombo 2\.2721, Gampaha NQC, Kandy 2\.0500\./);
  // NQC is its own value, never a zero.
  assert.doesNotMatch(f.text, /Gampaha 0/);

  const tie = courseFact({ ...cutoffs.courses[0], minimum_z: [20500, 20500, 21000] }, cutoffs);
  assert.match(tie.text, /Lowest: 2\.0500 \(Colombo, Gampaha\)/);
  assert.match(tie.text, /Highest: 2\.1000 \(Kandy\)/);
});

test("all-island courses state one cut-off, and NQC everywhere stays NQC", () => {
  const merit = courseFact({ ...cutoffs.courses[1], minimum_z: [16989, 16989, 16989] }, cutoffs);
  assert.match(merit.text, /All-island merit: one cut-off for every district, Z 1\.6989\./);
  assert.doesNotMatch(merit.text, /By district|Lowest/);

  const none = courseFact(cutoffs.courses[1], cutoffs);
  assert.match(none.text, /NQC/);
  assert.doesNotMatch(none.text, /\d\.\d{4}/);
});

test("the prompt uses student words and asks for every relevant ID", () => {
  const facts = retrieve(index, { question: "medicine", course_slugs: [], programme_ids: [] });
  const [sys, user] = buildMessages("medicine?", facts);
  assert.match(sys.content, /our 2025\/26 records/);
  assert.match(sys.content, /not listed in our data/);
  assert.match(sys.content, /every relevant/i);
  assert.match(sys.content, /even when/i);
  // The records block itself carries no schema words for the model to echo.
  assert.doesNotMatch(user.content, /FACTS|JSON/);
});

test("verify removes prompt words the model echoed and keeps a cited course link", () => {
  const facts = retrieve(index, { question: "", course_slugs: ["medicine-university-of-colombo"], programme_ids: [] });
  const out = verify(
    {
      answer: "The FACTS do not specify the fee. `missing`: published fee. See cited_ids.",
      checklist: ["Check the `checklist` item: confirm with the UGC"],
      missing: ["`missing`: district values in the FACTS (JSON)"],
      cited_ids: ["medicine-university-of-colombo", "medicine-university-of-colombo"],
    },
    facts,
  );
  for (const s of [out.answer, ...out.checklist, ...out.missing]) {
    assert.doesNotMatch(s, /FACTS|JSON|cited_ids|`/);
  }
  assert.match(out.answer, /our records/i);
  assert.deepEqual(out.sources, [
    { label: "MEDICINE · University of Colombo", url: "/courses/medicine-university-of-colombo/" },
  ]);
});

test("verify strips URLs and unknown IDs and always adds the disclaimer", () => {
  const facts = retrieve(index, { question: "", course_slugs: ["medicine-university-of-colombo"], programme_ids: [] });
  const out = verify(
    JSON.stringify({
      answer: "See https://evil.example/x and www.bad.example for more.",
      checklist: ["Check the handbook http://x.y", 7, "Apply on time"],
      missing: ["Your district"],
      cited_ids: ["medicine-university-of-colombo", "invented-id"],
    }),
    facts,
  );
  assert.doesNotMatch(out.answer, /evil|bad\.example|http/);
  assert.deepEqual(out.checklist, ["Check the handbook [link removed]", "Apply on time"]);
  assert.deepEqual(out.missing, ["Your district"]);
  assert.deepEqual(out.sources, [
    { label: "MEDICINE · University of Colombo", url: "/courses/medicine-university-of-colombo/" },
  ]);
  assert.equal(out.disclaimer, DISCLAIMER);
  assert.throws(() => verify("{}", facts));
  assert.throws(() => verify("garbage", facts));
});

// --- the HTTP handler -------------------------------------------------------

const ORIGIN = "https://unipath.example";
function req(body, headers = {}, method = "POST") {
  return new Request(`${ORIGIN}/api/guide`, {
    method,
    headers: { "content-type": "application/json", origin: ORIGIN, ...headers },
    body: method === "POST" ? body : undefined,
  });
}
const goodBody = JSON.stringify({ question: "What does NQC mean for medicine?" });
const aiReply = {
  answer: "NQC means no qualified candidates.",
  checklist: ["Read the handbook"],
  missing: [],
  cited_ids: ["medicine-university-of-colombo"],
};
function env({ ai = true, allowed = true, seen = [] } = {}) {
  return {
    AI: ai
      ? {
          run: async (model, input) => {
            seen.push({ model, input });
            return { response: aiReply };
          },
        }
      : undefined,
    GUIDE_LIMIT: { limit: async () => ({ success: allowed }) },
  };
}

test("handler: a good request gets a grounded answer and stores nothing", async () => {
  const seen = [];
  const res = await handleGuide(req(goodBody), env({ seen }), index);
  assert.equal(res.status, 200);
  assert.equal(res.headers.get("cache-control"), "no-store");
  const json = await res.json();
  assert.equal(json.answer, "NQC means no qualified candidates.");
  assert.equal(json.disclaimer, DISCLAIMER);
  assert.equal(seen.length, 1);
  assert.equal(seen[0].input.response_format.type, "json_schema");
});

test("handler: refuses other methods, origins, types and sizes", async () => {
  assert.equal((await handleGuide(req(null, {}, "GET"), env(), index)).status, 405);
  assert.equal((await handleGuide(req(goodBody, { origin: "https://evil.example" }), env(), index)).status, 403);
  const noOrigin = new Request(`${ORIGIN}/api/guide`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: goodBody,
  });
  assert.equal((await handleGuide(noOrigin, env(), index)).status, 403);
  assert.equal((await handleGuide(req(goodBody, { "content-type": "text/plain" }), env(), index)).status, 415);
  assert.equal((await handleGuide(req("x".repeat(MAX_BODY + 10)), env(), index)).status, 413);
  assert.equal((await handleGuide(req(JSON.stringify({ question: "Q", z: 2 })), env(), index)).status, 400);
});

test("handler: rate limit gives 429, missing or failing AI gives 503", async () => {
  assert.equal((await handleGuide(req(goodBody), env({ allowed: false }), index)).status, 429);
  const off = await handleGuide(req(goodBody), env({ ai: false }), index);
  assert.equal(off.status, 503);
  assert.equal((await off.json()).error, "guide_offline");
  const broken = env();
  broken.AI.run = async () => {
    throw new Error("down");
  };
  assert.equal((await handleGuide(req(goodBody), broken, index)).status, 503);
  const nonsense = env();
  nonsense.AI.run = async () => ({ response: "not json at all" });
  assert.equal((await handleGuide(req(goodBody), nonsense, index)).status, 502);
});
