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

function source(pr, type, id, label) {
  if (!pr.url || typeof id !== "string" || !/^[1-9][0-9]{0,18}$/.test(id)) return label;
  return h("a", { href: `${pr.url}#${type}${id}`, target: "_blank", rel: "noopener noreferrer" }, label);
}

const oid = (s) => typeof s === "string" && /^[0-9a-f]{40}$/i.test(s);
const short = (s) => s.slice(0, 8);

function finding(pr, f, head) {
  const state = f.resolved ? `GitHub resolved${f.resolved_by ? " by " + f.resolved_by : ""}` : "GitHub open";
  let status = f.replies_complete ? dispositions.get(f.disposition) || "Unknown disposition" : "Reply history partial";
  if (f.reported_by && f.disposition === "fix_reported") status += ` by ${f.reported_by}`;
  if (f.replies_complete && f.disposition === "confirmed") {
    if (typeof f.revision !== "string") status = "Confirmation revision unknown";
    else {
      const endpoint = f.revision.split(" to ").at(-1);
      status += ` on ${f.revision}${oid(endpoint) && endpoint === head ? " (displayed head)" : ""}`;
    }
  }
  return h("li", {}, source(pr, "discussion_r", f.root, state), f.outdated ? " · outdated hunk" : "",
    " · ", source(pr, "discussion_r", f.source, status));
}

function reviewer(pr, label, p, head) {
  if (!p || !Array.isArray(p.findings)) return h("p", {}, label, " · Evidence unavailable");
  const r = p.review;
  const inRound = p.findings.filter((f) => f && f.in_round);
  const historical = p.findings.filter((f) => f && !f.in_round);
  const exact = p.threads_complete && p.latest_known;
  const summary = [h("strong", {}, label), " · "];
  if (r && typeof r === "object") {
    const round = r.ordinal && p.history_complete ? `Round ${r.ordinal}` : p.latest_known ? "Latest full review" : "Observed review";
    summary.push(source(pr, "pullrequestreview-", r.id, round), " · ", verdicts.get(r.verdict) || "Verdict unknown",
      ` · ${r.submitted_at}`);
    if (oid(r.attached)) summary.push(` · Submitted on ${short(r.attached)}`);
    if (label === "PastaClaw") {
      if (r.phase === "final" && oid(r.reviewed)) {
        summary.push(r.reviewed === head ? " · Reviewed displayed head" : ` · Reviewed different SHA ${short(r.reviewed)}`);
      } else summary.push(` · ${r.phase && r.phase !== "final" ? "Non-final phase · " : ""}Reviewed head unknown`);
    }
    summary.push(h("p", {}, source(pr, "pullrequestreview-", r.id,
      r.body_feedback ? "Feedback in review body" : "Read review body · body findings unclassified")));
    if (exact || inRound.length) summary.push(h("p", {}, `${exact ? "" : "At least "}${inRound.length} observed finding threads in this review`));
    else summary.push(h("p", {}, "Finding thread count unknown"));
  } else summary.push(p.history_complete ? "No full review observed" : "Review history incomplete");
  if (!p.history_complete || !p.threads_complete) summary.push(h("p", {}, "Partial evidence"));
  return h("section", { "aria-label": label }, summary,
    inRound.length ? h("ul", {}, inRound.map((f) => finding(pr, f, head))) : null,
    historical.length ? h("details", {}, h("summary", {}, `Earlier threads (${historical.length} observed)`),
      h("ul", {}, historical.map((f) => finding(pr, f, head)))) : null);
}

export function reviewDetails(pr) {
  const obs = pr.reviewEvidence;
  if (!obs || !oid(obs.head) || typeof obs.observed_at !== "string") return "Review evidence unavailable";
  return h("div", {}, h("p", {}, `Observed ${obs.observed_at} · displayed head ${short(obs.head)}`),
    reviewer(pr, "PastaClaw", obs.pasta, obs.head), reviewer(pr, "CodeRabbit", obs.rabbit, obs.head));
}
