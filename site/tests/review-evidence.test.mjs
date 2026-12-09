import assert from "node:assert/strict";
import test from "node:test";
import { validProducer } from "../js/review-evidence.js";

const at = "2026-12-09T02:28:22Z";
const review = { id: "6253123337", ordinal: 2, submitted_at: at, verdict: "APPROVED", body_feedback: false,
  attached: "d".repeat(40), phase: "final", reviewed: "a".repeat(40) };
const finding = { root: "4850612990", source: "4850744328", root_review: "6252971064", in_round: false, resolved: true,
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
