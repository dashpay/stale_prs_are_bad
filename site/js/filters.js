// One filter row above everything it scopes. Every control writes the URL;
// the page re-renders from it.

import { h } from "./dom.js";
import { NO_PRIORITY, PRIORITIES, UNKNOWN_PRIORITY, milestoneKey, areaLabel, milestoneLabel, ownerLabel, priorityKey, priorityLabel, shortRepo } from "./model.js";
import { buildHash, setFilters } from "./state.js";

/** Which PRs or people a view shows when the URL does not say. */
export function effectiveWho(f, fallback) {
  return f.who || fallback;
}

/** Title, author, PR key, and everyone the PR waits on: area approvers and objectors. */
export function matchesText(pr, q) {
  const needle = q.trim().toLowerCase();
  if (!needle) return true;
  const hay = [pr.title, pr.author, pr.key, ...pr.reviewers].map((s) => String(s ?? "").toLowerCase());
  return hay.some((s) => s.includes(needle));
}

/** Whether a PR is in milestone `m`; a PR GitHub was not read for is in none of them. */
export function matchesMilestone(pr, m) {
  if (!m) return true;
  return m.includes(milestoneKey(pr));
}

/** Whether a PR has priority `p`; a PR whose labels were not read has none of them. */
export function matchesPriority(pr, p) {
  return !p || priorityKey(pr) === p;
}

/**
 * PRs left after the filters. By default the Team view keeps what people must
 * act on: humans' PRs, and bots' PRs waiting on reviewers or maintainers.
 * `ignoreOwner` keeps the whose-move tiles counting every owner.
 */
export function filterPrs(prs, f, { ignoreOwner = false } = {}) {
  const who = effectiveWho(f, "people");
  return prs.filter((p) =>
    (!f.repo || p.repo === f.repo) &&
    matchesMilestone(p, f.milestone) &&
    (!f.area || areaKeys(p).some((key) => f.area.includes(key)) || p.areas.some((id) => f.area.includes(id))) &&
    (!f.stage || p.stage === f.stage) &&
    matchesPriority(p, f.priority) &&
    (ignoreOwner || !f.owner || p.owner === f.owner) &&
    (who === "all" || (who === "bot" ? p.isBot : who === "human" ? !p.isBot : p.needsPeople)) &&
    (!f.late || p.lateRank >= 2) &&
    matchesText(p, f.q));
}

function areaKeys(pr) {
  return (pr.areas.length ? [...new Set(pr.areas)] : ["~unknown"]).map((id) => `${pr.repo}:${id}`);
}

export function facetCounts(prs, keys) {
  const counts = new Map();
  const seen = new Set();
  for (const pr of prs) {
    if (seen.has(pr.key)) continue;
    seen.add(pr.key);
    for (const key of new Set(keys(pr))) counts.set(key, (counts.get(key) || 0) + 1);
  }
  return counts;
}

/** Locate the equivalent control after a redraw, including a facet whose selected option disappeared. */
export function rememberControl(active) {
  const doc = active?.ownerDocument;
  const id = active?.id;
  const facet = active?.closest("details.facet")?.id;
  return () => (id && doc.getElementById(id)) || (facet && doc.getElementById(`${facet}-toggle`)) || null;
}

function checklist(id, name, selected, groups, change) {
  const clear = () => change(null);
  const details = h("details", { class: "field facet", id },
    h("summary", { id: `${id}-toggle` }, name, selected?.length ? ` (${selected.length})` : " (all)"),
    h("div", { class: "facet-options" }, groups.map(([label, entries]) =>
      h("fieldset", {}, h("legend", {}, label), entries.map(([key, title, count, checked]) =>
        h("label", {}, h("input", { type: "checkbox", id: `${id}-${encodeURIComponent(key)}`, checked,
          on: { change: (e) => {
            const values = groups.flatMap(([, opts]) => opts.filter(([k,,, on]) => k === key ? e.target.checked : on).map(([k]) => k));
            change(values.length ? values : null);
          } },
        }), ` ${title} (${count})`)))),
      selected ? h("button", { type: "button", id: `${id}-clear`, on: { click: clear } }, `Clear ${name.toLowerCase()}`) : null));
  return details;
}

const WHO_OPTIONS = {
  // Team: which PRs.
  people: [["people", "Waiting on people"], ["all", "All PRs, with bots' own"], ["bot", "Only bots' PRs"]],
  // People: which tables.
  all: [["all", "Humans and bots"], ["human", "Humans"], ["bot", "Bots"]],
};

/**
 * The filter row, or null when none of its controls has anything to offer.
 * `path` is the view's route; `show` lists the controls that mean something
 * on this view; `whoDefault` is what an empty "who" means here.
 */
export function filterBar(data, path, f, { show, whoDefault, onText, searchHint, people = [] }) {
  const go = (change) => setFilters(path, f, change, { keepSort: true });
  const controls = [];

  if (show.includes("repo")) {
    controls.push(field("Repository", "f-repo", select("f-repo",
      [["", "All repositories"], ...[...new Set([...data.repoSet, ...(f.repo ? [f.repo] : [])])].map((r) => [r, shortRepo(r)])],
      f.repo, (v) => go({ repo: v }))));
  }
  const team = path === "/";
  const scopedPeople = people.filter((p) => path !== "/people" || (
    (!f.q || p.login.toLowerCase().includes(f.q.trim().toLowerCase())) &&
    (f.who !== "bot" || p.isBot) && (f.who !== "human" || !p.isBot)));
  const personPrs = scopedPeople.flatMap((p) => [...p.authoredPrs, ...p.owesList.map((o) => o.prData)])
    .filter((p) => p && (path !== "/people" || !f.repo || p.repo === f.repo));
  if (show.includes("milestone")) {
    const candidates = team ? filterPrs(data.prs, { ...f, milestone: null }) : personPrs;
    const counts = facetCounts(candidates, (p) => [milestoneKey(p)]);
    const keys = [...new Set([...counts.keys(), ...(f.milestone || [])])].sort();
    const options = keys.map((key) => [key, milestoneLabel(key), counts.get(key) || 0, f.milestone?.includes(key)]);
    if (options.length) controls.push(checklist("f-milestone", "Milestones", f.milestone,
      [["Milestones", options]], (v) => go({ milestone: v })));
  }
  if (show.includes("area")) {
    const candidates = filterPrs(data.prs, { ...f, area: null });
    const counts = facetCounts(candidates, areaKeys);
    const totals = facetCounts(candidates, (p) => [p.repo]);
    const all = new Set(data.prs.flatMap(areaKeys));
    for (const key of f.area || []) {
      if (key.includes(":") || ![...all].some((k) => k.endsWith(`:${key}`))) all.add(key);
    }
    const repos = new Map([...data.repoSet].filter((r) => !f.repo || r === f.repo).map((r) => [r, []]));
    for (const key of [...all].sort()) {
      const [repo, id] = key.includes(":") ? key.split(":") : ["", key];
      const selected = f.area?.includes(key) || f.area?.includes(id);
      if (f.repo && repo !== f.repo && !selected) continue;
      if (!repos.has(repo)) repos.set(repo, []);
      repos.get(repo).push([key, id === "~unknown" ? "Area unavailable" : areaLabel(id), counts.get(key) || 0, selected]);
    }
    const groups = [...repos].map(([repo, entries]) => {
      const status = data.repos.find((r) => r.repo === repo);
      const unread = status && (status.fetch_error || status.stale) && status.dataAsOf === null;
      const count = unread ? "count unavailable" : `${totals.get(repo) || 0} PRs`;
      return [repo ? `${shortRepo(repo)} (${count})` : "All repositories", entries];
    });
    controls.push(checklist("f-area", "Areas", f.area, groups, (v) => go({ area: v })));
  }
  if (show.includes("stage")) {
    controls.push(field("Stage", "f-stage", select("f-stage",
      [["", "All stages"], ...data.stages.map((s) => [s.key, s.inFlow ? s.label : `${s.label} (parked)`])],
      f.stage, (v) => go({ stage: v }))));
  }
  if (show.includes("priority")) {
    const counts = facetCounts(filterPrs(data.prs, { ...f, priority: "" }), (p) => [priorityKey(p)]);
    const keys = [...PRIORITIES, NO_PRIORITY, UNKNOWN_PRIORITY].filter((k) => counts.has(k) || k === f.priority);
    controls.push(field("Priority", "f-priority", select("f-priority",
      [["", "All priorities"], ...keys.map((k) => [k, `${priorityLabel(k)} (${counts.get(k) || 0})`])],
      f.priority, (v) => go({ priority: v }))));
  }
  if (show.includes("who")) {
    const label = whoDefault === "people" ? "Show" : "Authors";
    controls.push(field(label, "f-who", select("f-who", WHO_OPTIONS[whoDefault], effectiveWho(f, whoDefault),
      (v) => go({ who: v === whoDefault ? "" : v }))));
  }
  if (show.includes("late")) {
    const box = h("input", { type: "checkbox", id: "f-late", checked: f.late, on: { change: (e) => go({ late: e.target.checked }) } });
    controls.push(h("div", { class: "field field-check" }, box, h("label", { for: "f-late" }, "Late only")));
  }
  if (show.includes("q")) {
    const input = h("input", {
      type: "search", id: "f-q", value: f.q, placeholder: searchHint,
      autocomplete: "off", spellcheck: "false",
    });
    let timer = 0;
    input.addEventListener("input", () => {
      clearTimeout(timer);
      // Typing replaces the history entry instead of adding one per keystroke.
      // The text is kept as typed (a trailing space is the start of the next
      // word); matching trims it. A page that moved on meanwhile is left alone.
      timer = setTimeout(() => {
        if (!input.isConnected) return;
        history.replaceState(null, "", buildHash(path, { ...f, q: input.value.slice(0, 100) }));
        onText();
      }, 150);
    });
    controls.push(field("Search", "f-q", input));
  }
  if (show.includes("owner") && f.owner) {
    controls.push(h("div", { class: "field" },
      h("span", { class: "chip" }, `Whose move: ${ownerLabel(f.owner)} `,
        h("a", { href: buildHash(path, { ...f, owner: "" }), "aria-label": "clear whose-move filter" }, "✕"))));
  }
  if (!controls.length) return null;
  const resultCount = team ? null : new Set(personPrs.filter((p) => matchesMilestone(p, f.milestone)).map((p) => p.key)).size;
  return h("form", { class: "filters", role: "search", "data-result-count": resultCount, on: { submit: (e) => e.preventDefault() } }, controls);
}

function field(label, id, control) {
  return h("div", { class: "field" }, h("label", { for: id }, label), control);
}

function select(id, options, value, onChange) {
  return h("select", { id, on: { change: (e) => onChange(e.target.value) } },
    options.map(([v, label]) => h("option", { value: v, selected: v === value }, label)));
}
