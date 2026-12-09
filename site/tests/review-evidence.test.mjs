import assert from "node:assert/strict";
import test from "node:test";
import { renderText } from "../../tests/dom-fixture.mjs";
import { validProducer, reviewDetails } from "../js/review-evidence.js";

const at = "2026-12-09T02:28:22Z";
const review = { id: "6253123337", ordinal: 2, submitted_at: at, verdict: "APPROVED", body_feedback: false,
  attached: "d".repeat(40), phase: "final", reviewed: "a".repeat(40) };
const finding = { thread: "PRRT_kwDOGUlHz87BiFVH", root: "4850612990", source: "4850744328", root_review: "6252971064", in_round: false, resolved: true,
  resolved_by: "QuantumExplorer", outdated: false, reported_by: "QuantumExplorer", reported_reply: "4850687992",
  replies_complete: true, disposition: "confirmed", revision: "a".repeat(40), source_is_review: false };
const result = () => ({history_complete: true, threads_complete: true, latest_known: true, findings: [{...finding}], review: {...review}});

test("static input must establish typed observations before showing an affirmative label", () => {
  assert.equal(validProducer(result(), true, at), true);
  for (const key of ["resolved", "replies_complete", "in_round", "source_is_review"]) {
    const p = result();
    p.findings[0][key] = "false";
    assert.equal(validProducer(p, true, at), false);
  }
  const p = result();
  p.findings[0].source = "4850744328#foreign";
  assert.equal(validProducer(p, true, at), false);
});

const rabbit = () => {
  const p = result();
  p.review = { ...p.review, ordinal: null, phase: null, reviewed: null };
  p.findings[0] = { ...p.findings[0], root_review: p.review.id, in_round: true };
  return p;
};

function details(pasta, rabbit) {
  return renderText(() => reviewDetails({ reviewEvidence: { pasta, rabbit, observed_at: at, head: "a".repeat(40) } }));
}
const empty = () => ({ ...result(), review: null, findings: [] });

test("reopened threads cannot present a retained confirmed disposition", () => {
  const p = result();
  p.findings[0].resolved = false;
  assert.equal(validProducer(p, true, at), false);
});

test("duplicate roots or thread IDs cannot inflate counts within or across reviewers", () => {
  for (const field of ["root", "thread"]) {
    const p = rabbit();
    const next = { ...p.findings[0], root: "123", thread: "other" };
    next[field] = p.findings[0][field];
    p.findings.push(next);
    assert.doesNotMatch(details(empty(), p), /observed finding threads/);
    p.findings.shift();
    assert.doesNotMatch(details(result(), p), /observed finding threads|Reviewer confirmed/);
  }
  for (const id of [null, "bad id", "x".repeat(256)]) {
    const p = result();
    p.findings[0].thread = id;
    assert.equal(validProducer(p, true, at), false);
  }
});

test("CodeRabbit displays the original revision text and compares a full endpoint case-insensitively", () => {
  const p = rabbit();
  p.findings[0].revision = "ABCDEF1 to " + "A".repeat(40);
  assert.ok(details(empty(), p).includes(p.findings[0].revision + " (displayed head)"));
  p.findings[0].revision = "ABCDEF1 to AAAAAAA";
  assert.ok(details(empty(), p).includes(p.findings[0].revision));
  assert.doesNotMatch(details(empty(), p), /\(displayed head\)/);
});

test("partial review history qualifies positive counts and cannot establish a zero", () => {
  const p = rabbit();
  assert.match(details(empty(), p), /CodeRabbit.*?1 observed finding threads/);
  p.history_complete = false;
  assert.match(details(empty(), p), /At least 1 observed finding threads/);
  p.findings = [];
  assert.match(details(empty(), p), /Finding thread count unknown/);
});
