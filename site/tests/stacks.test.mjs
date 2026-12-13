import assert from "node:assert/strict";
import test from "node:test";
import { readFileSync } from "node:fs";
import { prepare } from "../js/model.js";
import { stackGroups } from "../js/stacks.js";
import { prListRows } from "../js/rows.js";
import { renderText, renderTree } from "../../tests/dom-fixture.mjs";

const fixture = JSON.parse(readFileSync(new URL("../fixtures/dashboard.sample.json", import.meta.url)));
const layers = [6795, 6800, 6810, 6821, 6830, 6834, 6896];

function board() {
  const raw = structuredClone(fixture);
  const p = raw.prs[0];
  raw.prs = layers.map((number, i) => ({
    ...p, number, key: `${p.repo}#${number}`,
    stage: i === 0 ? "mergeable" : "unknown", engine_state: i === 0 ? "ready-to-merge" : null,
    stack: { number: 6913, size: 7, position: i + 1 },
  }));
  return raw;
}

test("only eligible layers enter a group, with native order on the board and priority order in queues", () => {
  const data = prepare(board());
  const stale = { ...data.prs[1], stack: null };
  const items = [data.prs[6], stale, data.prs[0]];
  const tree = (native) => renderTree(() => prListRows(items, (p) => ` #${p.number} `, "", "PRs", (p) => p, native));
  const [details] = tree(true).children[0].children;
  assert.match(details.children[0].textContent, /2 of 7 layers shown · 1 of 2 policy-ready · 1 unknown/);
  assert.equal(details.children[1].textContent, " #6795  #6896 ");
  const [group, standalone] = tree(false).children;
  assert.equal(group.children[0].children[1].textContent, " #6896  #6795 ");
  assert.equal(standalone.textContent, " #6800 ");
  const all = stackGroups(data.prs, (p) => p);
  assert.deepEqual(all[0].items.map((p) => p.number), layers);
  assert.equal(all[0].ready, 1);
  const other = { ...data.prs[0], repo: "other/repo" };
  assert.equal(stackGroups([...items, other, null, undefined], (p) => p).length, 5);
});

test("hidden conflicting positions, malformed claims and retained stale data do not group PRs", () => {
  for (const alter of [
    (r) => { r.prs[6].stack.position = 1; },
    (r) => { r.prs[6].stack.size = 6; },
    (r) => { r.prs[6].stack.closed = 2; },
    (r) => { r.prs[6].stack.position = "7"; },
    (r) => { r.repos.find((repo) => repo.repo === r.prs[0].repo).stale = true; },
  ]) {
    const raw = board();
    alter(raw);
    const data = prepare(raw);
    assert.equal(data.prs.length, 7);
    assert.ok(data.prs.every((p) => !p.stack));
  }
});

test("repeated actions on one layer keep both rows and count its verdict once", () => {
  const { prs } = prepare(board());
  const view = renderText(() => prListRows([prs[0], prs[0], prs[1]], (p) => ` #${p.number} `, "", "Owed"));
  assert.match(view, /2 of 7 layers shown · 1 of 2 policy-ready · 1 unknown.*#6795.*#6795.*#6800/);
});

test("the folded summary names an actionable layer before native layer sorting", () => {
  const { prs } = prepare(board());
  prs[0].stage = "self-review";
  prs[0].next_action = "Update affected files";
  prs[6].stage = "self-review";
  prs[6].next_action = "Confirm self-review";
  const list = renderTree(() => prListRows([prs[6], prs[0]], (p) => ` layer ${p.number}`, "", "PRs", (p) => p, true));
  const [details] = list.children[0].children;
  assert.equal(details.tag, "details");
  assert.equal(details.attributes.open, undefined);
  const [summary, members] = details.children;
  assert.equal(summary.tag, "summary");
  assert.equal(members.tag, "ul");
  assert.match(summary.textContent, /#6896.*Confirm self-review/);
  assert.match(members.textContent, /layer 6795.*layer 6896/);
});
