import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { prepare } from "../js/model.js";

const fixture = () => JSON.parse(readFileSync(new URL("../fixtures/dashboard.sample.json", import.meta.url), "utf8"));

test("malformed slot entries do not stop the dashboard or invent occupancy", () => {
  const raw = fixture();
  const person = raw.people.find((p) => p.login === "alice");
  person.review_slots = {
    "example/alpha": { occupied: 2, queued: 1, complete: true },
    "example/beta": null,
    "example/gamma": [],
    "example/delta": "unknown",
  };
  const parsed = prepare(raw).people.find((p) => p.login === "alice");
  assert.deepEqual(parsed.reviewSlots, [["example/alpha", { occupied: 2, queued: 1, complete: true }]]);
});

test("older exports retain unknown occupancy", () => {
  const raw = fixture();
  for (const person of raw.people) delete person.review_slots;
  assert.ok(prepare(raw).people.every((p) => p.reviewSlots.length === 0));
});
