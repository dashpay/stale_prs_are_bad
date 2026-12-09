import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import { prepare, personHref, milestoneKey } from "../js/model.js";
import { buildHash, parseHash, scopedJump } from "../js/state.js";
import { facetCounts, filterPrs, rememberControl } from "../js/filters.js";
import { summarize } from "../js/people.js";

const raw = JSON.parse(readFileSync(new URL("../fixtures/dashboard.sample.json", import.meta.url)));
const data = prepare(raw);
const parse = (hash) => parseHash(hash, data).filters;

test("legacy links keep their scope when a repo disappears or a title collides with none", () => {
  const absent = parse("#/?repo=example/gone&milestone=v5.0.0");
  assert.deepEqual(filterPrs(data.prs, absent), []);
  assert.deepEqual(parse("#/?milestone=none").milestone, ["none"]);
  const f = parse("#/?msTitle=none&msTitle=v5%2C%2B&msUnknown=1&msNone=1&msTitle=none");
  assert.deepEqual(parse(buildHash("/", f)).milestone, ["none", "title:none", "title:v5,+", "unknown"]);
  assert.deepEqual(parse(personHref("alice", f.milestone)).milestone, f.milestone);
});

test("repo-qualified unions count overlapping PRs and shared obligations once", () => {
  const f = parse("#/?areaIn=example%2Falpha%3Adrive&areaIn=example%2Falpha%3Acore&who=all");
  const visible = filterPrs(data.prs, f);
  assert.ok(visible.some((p) => p.areas.includes("drive") && p.areas.includes("core")));
  assert.ok(visible.every((p) => p.repo === "example/alpha"));
  assert.equal(new Set(visible.map((p) => p.key)).size, visible.length);
  assert.deepEqual(parse(buildHash("/", f)).area, f.area);
  assert.deepEqual(parse("#/?area=core").area, ["core"]);
  assert.equal(parse(buildHash("/people", f)).area, null);
  const twice = [...visible, ...visible];
  assert.equal(facetCounts(twice, (p) => [p.repo]).get("example/alpha"), visible.length);
});

test("malformed milestone snapshots and duplicate PR keys cannot widen or inflate a filter", () => {
  const sample = structuredClone(raw);
  sample.prs[0].milestone = " ";
  sample.prs.push(sample.prs[0]);
  const rows = prepare(sample).prs;
  assert.equal(milestoneKey(rows[0]), "unknown");
  assert.equal(rows.length, sample.prs.length - 1);
});

test("editing a missing legacy area preserves that selection with a qualified area", () => {
  const areas = ["gone", "example/alpha:core"];
  assert.deepEqual(parse(buildHash("/", { area: areas })).area, areas.sort());
});

test("multibyte titles accepted in a snapshot can be selected", () => {
  const title = "😀".repeat(513);
  assert.deepEqual(parse(buildHash("/", { milestone: ["title:" + title] })).milestone, ["title:" + title]);
});

test("milestone unavailable is distinct from unassigned and leaves review slots independent", () => {
  const p = data.people.find((p) => p.login === "alice");
  const all = summarize(data, p);
  for (const key of ["unknown", "none", "title:v5.0.0"]) {
    const s = summarize(data, p, { milestone: [key] });
    assert.deepEqual(s.reviewSlots, all.reviewSlots);
    assert.deepEqual(s.wip, all.wip);
    assert.ok(s.prs.every((pr) => milestoneKey(pr) === key));
  }
  assert.equal(milestoneKey({ milestoneRead: false, milestone: null }), "unknown");
  assert.equal(milestoneKey({ milestoneRead: true, milestone: null }), "none");
});

test("palette repository and late jumps keep legacy and multiselect milestone scopes", () => {
  for (const source of ["#/?milestone=none", "#/?msTitle=gone&msTitle=v5.0.0"]) {
    const { milestone } = parse(source);
    for (const target of [{ repo: "example/alpha" }, { late: true }]) {
      const destination = parse(scopedJump(buildHash("/", target), milestone));
      assert.deepEqual(destination.milestone, milestone);
      for (const [key, value] of Object.entries(target)) assert.equal(destination[key], value);
    }
    assert.equal(scopedJump("#/privacy", milestone), "#/privacy");
    assert.equal(scopedJump("#/me?msNone=1", milestone), "#/me?msNone=1");
  }
});

test("a selected option that disappears on redraw returns focus to its own facet disclosure", () => {
  const controls = new Map();
  const facet = { id: "f-milestone" };
  const active = { id: "f-milestone-title%3Agone", closest: () => facet, ownerDocument: { getElementById: (id) => controls.get(id) } };
  const toggle = { id: "f-milestone-toggle" };
  controls.set(active.id, active);
  controls.set(toggle.id, toggle);
  const afterRedraw = rememberControl(active);
  assert.equal(afterRedraw(), active);
  controls.delete(active.id);
  assert.equal(afterRedraw(), toggle);
});
