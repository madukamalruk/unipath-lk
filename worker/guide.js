// POST /api/guide: retrieve facts from the curated data, let Workers AI
// explain them, then check its reply before anything reaches the student.
// Pure functions plus one handler; the data comes in as arguments so tests can
// run under `node --test worker/` without Cloudflare.

export const MODEL = "@cf/meta/llama-3.3-70b-instruct-fp8-fast";
export const MAX_QUESTION = 500;
export const MAX_BODY = 4096;
export const MAX_IDS = 10;
export const DISCLAIMER = "Historical 2025/26 facts — not a prediction. Verify official sources.";

const ALLOWED_KEYS = new Set(["question", "course_slugs", "programme_ids"]);
const ID_RE = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const URL_RE = /\b(?:https?:\/\/|www\.)\S+/gi;
const MAX_FACTS = 8;
const STOP = new Set(
  "the and for are with what which how can does that this from into have has was were will your you about after than then they them there when where who why not any all get got".split(
    " ",
  ),
);

/** Same rule as `unipath_core::text::course_slug`. */
export function courseSlug(course, university) {
  return `${course} ${university}`
    .split(/[^A-Za-z0-9]+/)
    .filter(Boolean)
    .map((w) => w.toLowerCase())
    .join("-");
}

/** Stored Z-scores are whole ten-thousandths: 22721 -> "2.2721". */
export function formatZ(v) {
  const sign = v < 0 ? "-" : "";
  const m = Math.abs(v);
  return `${sign}${Math.floor(m / 10000)}.${String(m % 10000).padStart(4, "0")}`;
}

function fail(status, error) {
  return { ok: false, status, error };
}

function idList(v) {
  if (v === undefined) return [];
  if (!Array.isArray(v) || v.length > MAX_IDS) return null;
  if (!v.every((s) => typeof s === "string" && s.length <= 120 && ID_RE.test(s))) return null;
  return [...new Set(v)];
}

/**
 * The only accepted body: `{question, course_slugs?, programme_ids?}`. Any other
 * key (a Z-score, district, grade or name) is refused rather than ignored, so a
 * client bug can never quietly send profile data.
 */
export function parseRequest(text) {
  if (typeof text !== "string" || text.length > MAX_BODY) return fail(413, "too_large");
  let body;
  try {
    body = JSON.parse(text);
  } catch {
    return fail(400, "bad_json");
  }
  if (!body || typeof body !== "object" || Array.isArray(body)) return fail(400, "bad_shape");
  if (Object.keys(body).some((k) => !ALLOWED_KEYS.has(k))) return fail(400, "unknown_key");
  if (typeof body.question !== "string") return fail(400, "bad_question");
  const question = body.question.trim();
  if (!question || question.length > MAX_QUESTION) return fail(400, "bad_question");
  const course_slugs = idList(body.course_slugs);
  const programme_ids = idList(body.programme_ids);
  if (!course_slugs || !programme_ids) return fail(400, "bad_ids");
  return { ok: true, value: { question, course_slugs, programme_ids } };
}

/**
 * One course as plain sentences. District minimums follow `cutoffs.districts`
 * (UGC order), and a missing minimum is written as NQC, never as a number.
 */
export function courseFact(c, cutoffs) {
  const slug = courseSlug(c.course, c.university);
  const names = cutoffs.districts || [];
  const name = (i) => names[i] || `District ${i + 1}`;
  const known = c.minimum_z.filter((z) => z !== null);
  const nqc = c.minimum_z.length - known.length;
  const plural = (n) => `${n} district${n === 1 ? "" : "s"}`;
  const parts = [];
  if (known.length === 0) {
    parts.push(`${cutoffs.academic_year} intake: No cut-off published in any district (NQC everywhere).`);
  } else if (c.all_island_merit && new Set(known).size === 1) {
    parts.push(
      `${cutoffs.academic_year} intake. All-island merit: one cut-off for every district, Z ${formatZ(known[0])}.` +
        (nqc ? ` NQC in ${plural(nqc)}.` : ""),
    );
  } else {
    const lo = Math.min(...known);
    const hi = Math.max(...known);
    const at = (v) =>
      c.minimum_z
        .map((z, i) => (z === v ? name(i) : null))
        .filter(Boolean)
        .join(", ");
    parts.push(
      `${cutoffs.academic_year} intake minimum Z-scores. Lowest: ${formatZ(lo)} (${at(lo)}). Highest: ${formatZ(hi)} (${at(hi)}).`,
    );
    parts.push(
      `By district: ${c.minimum_z.map((z, i) => `${name(i)} ${z === null ? "NQC" : formatZ(z)}`).join(", ")}.`,
    );
    if (nqc) parts.push(`NQC (no qualified candidates) in ${plural(nqc)}: no minimum to compare with there.`);
  }
  // Say the negatives too, so the model has no gap to fill with a guess.
  parts.push(c.all_island_merit ? "Selection on all-island merit, not by district." : "Selection by district, not all-island merit.");
  parts.push(c.aptitude_test ? "Needs an aptitude test pass." : "No aptitude test.");
  parts.push(`Source: UGC cut-off document, checked ${cutoffs.checked_on}.`);
  return {
    id: slug,
    kind: "course",
    label: `${c.course} · ${c.university}`,
    text: parts.join(" "),
    url: `/courses/${slug}/`,
  };
}

function programmeFact(p) {
  const parts = [];
  if (p.entry_text) parts.push(`Entry: ${p.entry_text}`);
  if (p.duration) parts.push(`Duration: ${p.duration}.`);
  if (p.intake) parts.push(`Intake: ${p.intake}.`);
  parts.push(p.fee_summary ? `Fees: ${p.fee_summary}.` : "Fees unverified: the provider has not published them in our sources.");
  parts.push(`Checked ${p.checked_on}.`);
  return {
    id: p.id,
    kind: "programme",
    label: `${p.name} · ${p.provider}`,
    text: parts.join(" "),
    url: p.source_url,
  };
}

/** Facts keyed by public ID, built once per isolate. */
export function buildIndex(cutoffs, programmes) {
  const courses = new Map();
  for (const c of cutoffs.courses) {
    const f = courseFact(c, cutoffs);
    courses.set(f.id, f);
  }
  const progs = new Map();
  for (const p of programmes.programmes) {
    if (typeof p.source_url === "string" && p.source_url.startsWith("https://")) {
      progs.set(p.id, programmeFact(p));
    }
  }
  return { courses, programmes: progs };
}

function words(text) {
  return new Set(
    text
      .toLowerCase()
      .split(/[^a-z0-9]+/)
      .filter((w) => w.length >= 3 && !STOP.has(w)),
  );
}

/** Picked IDs first (unknown ones dropped), then the best word matches. */
export function retrieve(index, req) {
  const out = [];
  const seen = new Set();
  const add = (f) => {
    if (f && !seen.has(f.id) && out.length < MAX_FACTS) {
      seen.add(f.id);
      out.push(f);
    }
  };
  req.course_slugs.forEach((id) => add(index.courses.get(id)));
  req.programme_ids.forEach((id) => add(index.programmes.get(id)));

  const q = words(req.question);
  if (q.size === 0) return out;
  const scored = [];
  for (const f of [...index.courses.values(), ...index.programmes.values()]) {
    if (seen.has(f.id)) continue;
    let score = 0;
    for (const w of words(f.label)) if (q.has(w)) score += 1;
    if (score > 0) scored.push([score, f]);
  }
  scored.sort((a, b) => b[0] - a[0] || a[1].id.localeCompare(b[1].id));
  scored.slice(0, 4).forEach(([, f]) => add(f));
  return out;
}

export const REPLY_SCHEMA = {
  type: "object",
  properties: {
    answer: { type: "string" },
    checklist: { type: "array", items: { type: "string" } },
    missing: { type: "array", items: { type: "string" } },
    cited_ids: { type: "array", items: { type: "string" } },
  },
  required: ["answer", "checklist", "missing", "cited_ids"],
};

export function buildMessages(question, facts) {
  const system = [
    "You are the UniPath LK study guide for Sri Lankan students after the G.C.E. (A/L).",
    "Answer only from the records given with the question: our 2025/26 records of UGC cut-offs and sourced programmes.",
    "If the records do not answer the question, say so plainly (for example: this is not listed in our data) and put what the student should check in `missing`.",
    "Never predict or promise selection. Cut-offs are the 2025/26 intake's minimums, historical facts only. NQC means no qualified candidates, never a zero.",
    "Never invent fees, dates, cut-offs, requirements or institutions. Do not write any URL or web address.",
    "Put the id of every relevant course or programme record you checked in `cited_ids`, even when the answer is that a fee, rule or date is not published.",
    "`checklist` holds up to 5 short next steps the student can take; every step must follow from the records, and never mention a rule they do not state.",
    "Write for the student in calm, plain English, short sentences, at most 150 words in `answer`. Say \"our 2025/26 records\" or \"not listed in our data\"; never write field or format names such as cited_ids, checklist, missing, answer, JSON or FACTS in the text.",
  ].join("\n");
  const records = facts.map(({ id, kind, label, text }) => ({ id, kind, label, text }));
  const user = `Question:\n${question}\n\nOur 2025/26 records:\n${JSON.stringify(records)}`;
  return [
    { role: "system", content: system },
    { role: "user", content: user },
  ];
}

/**
 * Removes prompt and schema words a model sometimes echoes ("The FACTS say",
 * "`missing`: ..."), so the student reads plain English.
 */
function tidy(s) {
  return s
    .split(/(?<=[.!?])\s+/)
    .filter((sentence) => !/cited_ids/i.test(sentence))
    .join(" ")
    .replace(/`?\b(?:checklist|missing|answer)\b`?\s*:\s*/gi, "")
    .replace(/\s*\(?\bJSON\b\)?/g, "")
    .replace(/\b(?:[Tt]he )?FACTS\b/g, "our records")
    .replace(/`/g, "")
    .replace(/(^|[.!?]\s+)our records/g, "$1Our records");
}

function clean(s, max) {
  return tidy(s)
    .replace(URL_RE, "[link removed]").replace(/\s+/g, " ").trim().slice(0, max);
}

function cleanList(v, max) {
  if (!Array.isArray(v)) return [];
  return v
    .filter((s) => typeof s === "string")
    .map((s) => clean(s, 240))
    .filter(Boolean)
    .slice(0, max);
}

/**
 * Deterministic check of the model's reply: URLs out, sources only from the
 * retrieved facts, the historical disclaimer always on. Throws on a reply that
 * cannot be used.
 */
export function verify(raw, facts) {
  const r = typeof raw === "string" ? JSON.parse(raw) : raw;
  if (!r || typeof r !== "object" || typeof r.answer !== "string") throw new Error("no answer");
  const answer = clean(r.answer, 1500);
  if (!answer) throw new Error("empty answer");
  const byId = new Map(facts.map((f) => [f.id, f]));
  const cited = Array.isArray(r.cited_ids) ? [...new Set(r.cited_ids)] : [];
  const sources = cited
    .filter((id) => typeof id === "string" && byId.has(id))
    .map((id) => ({ label: byId.get(id).label, url: byId.get(id).url }));
  return {
    answer,
    checklist: cleanList(r.checklist, 5),
    missing: cleanList(r.missing, 5),
    sources,
    disclaimer: DISCLAIMER,
  };
}

function json(status, body, extra = {}) {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "content-type": "application/json; charset=utf-8",
      "cache-control": "no-store",
      "x-content-type-options": "nosniff",
      ...extra,
    },
  });
}

/** Nothing from the request is logged or stored. */
export async function handleGuide(request, env, index) {
  if (request.method !== "POST") return json(405, { error: "method" }, { allow: "POST" });
  const origin = request.headers.get("origin");
  if (!origin || origin !== new URL(request.url).origin) return json(403, { error: "origin" });
  if (!(request.headers.get("content-type") || "").toLowerCase().startsWith("application/json")) {
    return json(415, { error: "type" });
  }
  const declared = Number(request.headers.get("content-length") || 0);
  if (declared > MAX_BODY) return json(413, { error: "too_large" });

  if (env.GUIDE_LIMIT) {
    // The address is only a counter key inside Cloudflare's limiter; it is not kept here.
    const key = request.headers.get("cf-connecting-ip") || "anonymous";
    const { success } = await env.GUIDE_LIMIT.limit({ key });
    if (!success) return json(429, { error: "rate_limited" }, { "retry-after": "60" });
  }

  const parsed = parseRequest(await request.text());
  if (!parsed.ok) return json(parsed.status, { error: parsed.error });
  if (!env.AI) return json(503, { error: "guide_offline" });

  const facts = retrieve(index, parsed.value);
  let result;
  try {
    result = await env.AI.run(MODEL, {
      messages: buildMessages(parsed.value.question, facts),
      response_format: { type: "json_schema", json_schema: REPLY_SCHEMA },
      max_tokens: 600,
      temperature: 0.2,
    });
  } catch {
    return json(503, { error: "guide_offline" });
  }
  try {
    return json(200, verify(result && result.response, facts));
  } catch {
    return json(502, { error: "bad_reply" });
  }
}
