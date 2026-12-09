import { h } from "./dom.js";

const verdicts = new Map(Object.entries({
  APPROVED: "Approved", CHANGES_REQUESTED: "Changes requested", COMMENTED: "Commented", DISMISSED: "Dismissed",
}));
const dispositions = new Map(Object.entries({
  open: "Open thread", fix_reported: "Fix reported", awaiting_confirmation: "Awaiting reviewer confirmation",
  marked_resolved: "Reviewer marked resolved", confirmed: "Reviewer confirmed", carried: "Still open from earlier round",
  disputed: "Disputed", deferred: "Deferred or awaiting tracking", withdrawn: "Withdrawn",
  no_longer_applies: "No longer applies", unknown: "Confirmation unobserved",
}));

const numericId = (s) => typeof s === "string" && /^[1-9][0-9]{0,18}$/.test(s);
const bool = (s) => typeof s === "boolean";
const validTime = (s) => typeof s === "string" && Number.isFinite(Date.parse(s));
const login = (s) => typeof s === "string" && /^[a-zA-Z0-9-]{1,39}(?:\[bot\])?$/.test(s);

function distinctFindings(findings) {
  const roots = new Set(findings.map((f) => f?.root));
  const threads = new Set(findings.map((f) => f?.thread));
  return roots.size === findings.length && threads.size === findings.length;
}

export function validProducer(p, pasta, observedAt) {
  if (!p || ![p.history_complete, p.threads_complete, p.latest_known].every(bool) ||
      !Array.isArray(p.findings) || p.findings.length > 1000 || !distinctFindings(p.findings)) return false;
  const r = p.review;
  if (r !== null && (!r || !numericId(r.id) || !verdicts.has(r.verdict) || !validTime(r.submitted_at) ||
      Date.parse(r.submitted_at) > Date.parse(observedAt) ||
      (r.ordinal !== null && !(pasta && p.history_complete && Number.isSafeInteger(r.ordinal) && r.ordinal > 0)) ||
      ![null, "final", "preliminary", "other"].includes(r.phase) || (!pasta && (r.phase || r.reviewed)) ||
      (r.attached !== null && !oid(r.attached)) || (r.reviewed !== null && !(r.phase && oid(r.reviewed))) ||
      !bool(r.body_feedback))) return false;
  return p.findings.every((f) => f && typeof f.thread === "string" && /^[a-zA-Z0-9+/=_-]{1,255}$/.test(f.thread) &&
    [f.root, f.root_review, f.source].every(numericId) &&
    [f.resolved, f.replies_complete, f.in_round, f.outdated, f.source_is_review].every(bool) &&
    dispositions.has(f.disposition) && (f.resolved_by === null || login(f.resolved_by)) &&
    ((f.reported_by === null && f.reported_reply === null) || (login(f.reported_by) && numericId(f.reported_reply))) &&
    (!f.in_round || (r && (pasta || r.id === f.root_review))) &&
    (!f.source_is_review || (pasta && r && f.source === r.id)) &&
    (f.revision === null || (typeof f.revision === "string" &&
      (pasta ? oid(f.revision) : /^[a-f0-9]{7,40}(?: to [a-f0-9]{7,40})?$/i.test(f.revision)))) &&
    (f.disposition !== "confirmed" || (f.resolved && f.replies_complete && f.revision)));
}

function source(pr, type, id, label) {
  if (!pr.url || typeof id !== "string" || !/^[1-9][0-9]{0,18}$/.test(id)) return label;
  return h("a", { href: `${pr.url}#${type}${id}`, target: "_blank", rel: "noopener noreferrer" }, label);
}

const oid = (s) => typeof s === "string" && /^[0-9a-f]{40}$/i.test(s);
const short = (s) => s.slice(0, 8);

function finding(pr, f, head, complete) {
  const state = f.resolved ? `GitHub resolved${f.resolved_by ? " by " + f.resolved_by : ""}` : "GitHub open";
  let status = f.replies_complete ? dispositions.get(f.disposition) || "Unknown disposition" : "Reply history partial";
  if (f.reported_by && f.disposition === "fix_reported") status += ` by ${f.reported_by} · reviewer confirmation unobserved`;
  if (f.disposition === "confirmed" && !complete) status = "Linked reviewer answer · partial evidence";
  else if (f.replies_complete && f.disposition === "confirmed") {
    if (typeof f.revision !== "string") status = "Confirmation revision unknown";
    else {
      const endpoint = f.revision.split(" to ").at(-1);
      status += ` on ${f.revision}${oid(endpoint) && endpoint.toLowerCase() === head.toLowerCase() ? " (displayed head)" : ""}`;
    }
  }
  return h("li", {}, source(pr, "discussion_r", f.root, state), f.outdated ? " · outdated hunk" : "",
    " · ", source(pr, f.source_is_review ? "pullrequestreview-" : "discussion_r", f.source, status),
    f.reported_reply && f.source !== f.reported_reply ? [" · ", source(pr, "discussion_r", f.reported_reply, `Fix reported by ${f.reported_by}`)] : null);
}

function reviewer(pr, label, p, head) {
  if (!p) return h("p", {}, label, " · Evidence unavailable");
  const r = p.review;
  const inRound = p.findings.filter((f) => f && f.in_round);
  const historical = p.findings.filter((f) => f && !f.in_round);
  const exact = p.history_complete && p.threads_complete && p.latest_known;
  const summary = [h("strong", {}, label), " · "];
  if (r && typeof r === "object") {
    const round = r.ordinal && p.history_complete ? `Round ${r.ordinal}` : p.latest_known ? "Latest full review" : "Observed review";
    summary.push(source(pr, "pullrequestreview-", r.id, round), " · ", verdicts.get(r.verdict) || "Verdict unknown",
      ` · ${r.submitted_at}`);
    if (oid(r.attached)) summary.push(` · Submitted on ${short(r.attached)}`);
    if (label === "PastaClaw") {
      if (r.phase === "final" && oid(r.reviewed)) {
        summary.push(r.reviewed.toLowerCase() === head.toLowerCase() ? " · Reviewed displayed head" : ` · Reviewed different SHA ${short(r.reviewed)}`);
      } else summary.push(` · ${r.phase && r.phase !== "final" ? "Non-final phase · " : ""}Reviewed head unknown`);
    }
    summary.push(h("p", {}, source(pr, "pullrequestreview-", r.id,
      r.body_feedback ? "Feedback in review body" : "Read review body · body findings unclassified")));
    if (exact || inRound.length) summary.push(h("p", {}, `${exact ? "" : "At least "}${inRound.length} observed finding threads in this review`));
    else summary.push(h("p", {}, "Finding thread count unknown"));
  } else summary.push(p.history_complete ? "No full review observed" : "Review history incomplete");
  if (!p.history_complete || !p.threads_complete) summary.push(h("p", {}, "Partial evidence"));
  return h("section", { "aria-label": label }, summary,
    inRound.length ? h("ul", {}, inRound.map((f) => finding(pr, f, head, exact))) : null,
    historical.length ? h("details", {}, h("summary", {}, `Earlier threads (${historical.length} observed)`),
      h("ul", {}, historical.map((f) => finding(pr, f, head, exact)))) : null);
}

export function reviewDetails(pr) {
  const obs = pr.reviewEvidence;
  if (!obs || !oid(obs.head) || !validTime(obs.observed_at)) return "Review evidence unavailable";
  const pasta = validProducer(obs.pasta, true, obs.observed_at) ? obs.pasta : null;
  const rabbit = validProducer(obs.rabbit, false, obs.observed_at) ? obs.rabbit : null;
  if (pasta && rabbit && !distinctFindings([...pasta.findings, ...rabbit.findings])) return "Review evidence unavailable";
  return h("div", {}, h("p", {}, `Observed ${obs.observed_at} · displayed head ${short(obs.head)}`),
    reviewer(pr, "PastaClaw", pasta, obs.head), reviewer(pr, "CodeRabbit", rabbit, obs.head));
}
