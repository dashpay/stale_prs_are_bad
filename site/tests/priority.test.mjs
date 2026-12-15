import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import { prepare, priorityKey, priorityLabel, priorityRank } from "../js/model.js";
import { buildHash, parseHash } from "../js/state.js";
import { filterPrs, matchesPriority } from "../js/filters.js";
import { priorityBadge } from "../js/ui.js";
import { renderTree } from "../../tests/dom-fixture.mjs";

// The analyzer's own output, as GitHub Pages serves it beside the page.
const snap = readFileSync(new URL("../../tests/snapshots/end_to_end__dashboard.snap", import.meta.url), "utf8");
const staticBoard = JSON.parse(snap.split("---\n").slice(2).join("---\n"));

// The same snapshot as the service's `/dashboard.json` serves it: the merged
// view, whose repositories carry their freshness instead of the analyzer's
// status fields, and whose PRs are the analyzer's own.
function serviceBoard(board) {
  return {
    schema_version: board.schema_version,
    generated_at: board.generated_at,
    commit: board.commit,
    repos: board.repos.map((r) => ({
      repo: r.repo, mode: "shadow", stale: !!r.fetch_error || !r.engine_state_available,
      data_as_of: board.generated_at, checked_at: board.generated_at, fetch_error: r.fetch_error,
      engine_state_available: r.engine_state_available, stage_times_error: r.stage_times_error,
      slot_limit: r.slot_limit,
    })),
    idle_days: board.idle_days,
    stages: board.stages,
    prs: board.prs,
    people: board.people,
  };
}

const sample = JSON.parse(readFileSync(new URL("../fixtures/dashboard.sample.json", import.meta.url)));

test("both the static and the service-backed page read a priority, none and unknown apart", () => {
  const expected = {
    "dashpay/platform#3000": "critical",
    "dashpay/platform#7000": "high",
    // Labels cut short without a critical one, and a PR GitHub was not read for.
    "dashpay/platform#1234": "unknown",
    "dashpay/platform#9100": "unknown",
  };
  for (const [name, raw] of [["static", staticBoard], ["service", serviceBoard(staticBoard)]]) {
    const data = prepare(raw);
    assert.equal(data.prs.length, staticBoard.prs.length, name);
    for (const pr of data.prs) {
      assert.equal(priorityKey(pr), expected[pr.key] ?? "none", `${name}: ${pr.key}`);
    }
    const f = (hash) => filterPrs(data.prs, parseHash(hash, data).filters).map((p) => p.key);
    assert.deepEqual(f("#/?priority=critical&who=all"), ["dashpay/platform#3000"], name);
    assert.deepEqual(f("#/?priority=high&stage=bots&who=all"), ["dashpay/platform#7000"], name);
    assert.deepEqual(f("#/?priority=critical&stage=bots&who=all"), [], name);
    assert.deepEqual(f("#/?priority=unknown&who=all"), ["dashpay/platform#1234", "dashpay/platform#9100"], name);
    const none = f("#/?priority=none&who=all");
    assert.equal(none.length, data.prs.length - 4, name);
    assert.ok(!none.includes("dashpay/platform#1234"), name);
  }
});

test("a snapshot without priorities, or with a value the page does not know, matches no priority", () => {
  const old = structuredClone(sample);
  for (const p of old.prs) delete p.priority;
  const data = prepare(old);
  assert.ok(data.prs.every((p) => priorityKey(p) === "unknown" && !p.priorityRead));
  const all = parseHash("#/?who=all", data).filters;
  for (const key of ["critical", "none"]) {
    assert.deepEqual(filterPrs(data.prs, { ...all, priority: key }), []);
  }
  assert.equal(filterPrs(data.prs, all).length, data.prs.length);

  const odd = structuredClone(sample);
  odd.prs[0].priority = "Critical";
  odd.prs[1].priority = 3;
  odd.prs[2].priority = { level: "high" };
  const [a, b, c] = prepare(odd).prs;
  for (const pr of [a, b, c]) assert.equal(priorityKey(pr), "unknown");

  const fixture = prepare(sample);
  const key = (n) => priorityKey(fixture.prs.find((p) => p.key === `example/alpha#${n}`));
  assert.deepEqual([101, 102, 103, 104, 105, 106, 113].map(key), ["critical", "high", "medium", "low", "none", "unknown", "critical"]);
  assert.equal(priorityKey(fixture.prs.find((p) => p.key === "example/gamma#7")), "unknown");
});

test("the priority filter lives in the team hash only and drops anything else", () => {
  const data = prepare(sample);
  const parse = (hash) => parseHash(hash, data).filters.priority;
  for (const key of ["critical", "high", "medium", "low", "none", "unknown"]) {
    assert.equal(parse(`#/?priority=${key}`), key);
    assert.equal(buildHash("/", { priority: key }), `#/?priority=${key}`);
  }
  for (const bad of ["urgent", "Critical", "", "constructor", "critical%20"]) assert.equal(parse(`#/?priority=${bad}`), "");
  assert.equal(parse("#/people?priority=critical"), "");
  assert.equal(buildHash("/people", { priority: "critical" }), "#/people");
  const f = parseHash("#/?repo=example%2Falpha&priority=high&stage=review", data).filters;
  assert.equal(buildHash("/", f), "#/?repo=example%2Falpha&stage=review&priority=high");
  assert.ok(matchesPriority({ priority: "high", priorityRead: true }, ""));
});

test("urgent PRs sort first, and a row's badge names its level as text", () => {
  const data = prepare(sample);
  const ranked = [...data.prs].sort((a, b) => priorityRank(a) - priorityRank(b)).map(priorityKey);
  const order = ["critical", "high", "medium", "low", "none", "unknown"];
  assert.deepEqual(ranked, [...ranked].sort((a, b) => order.indexOf(a) - order.indexOf(b)));
  assert.equal(ranked[0], "critical");
  assert.equal(ranked.at(-1), "unknown");

  const critical = data.prs.find((p) => p.priority === "critical");
  const badge = renderTree(() => priorityBadge(critical));
  assert.equal(badge.textContent, "Priority: critical");
  assert.equal(badge.attributes.class, "badge prio prio-critical");
  for (const p of data.prs.filter((p) => !p.priority)) assert.equal(renderTree(() => priorityBadge(p)), null);
  assert.deepEqual(["none", "unknown", "low"].map(priorityLabel), ["No priority", "Priority unavailable", "Low"]);
});
