// The URL hash is the page's whole state, so every view and filter is a link
// someone can share: "#/people/alice", "#/?repo=dashpay/platform&late=1".

import { LOGIN_RE, NO_MILESTONE, NO_PRIORITY, PRIORITIES, UNKNOWN_MILESTONE, UNKNOWN_PRIORITY, REPO_RE, appendMilestones } from "./model.js";

const WHO = new Set(["people", "human", "all", "bot"]);
const DIRS = new Set(["asc", "desc"]);
const FILTER_KEYS = ["repo", "milestone", "area", "stage", "priority", "owner", "who", "late", "q"];
const PRIORITY_KEYS = new Set([...PRIORITIES, NO_PRIORITY, UNKNOWN_PRIORITY]);

export function parseHash(hash, data) {
  const raw = hash.replace(/^#/, "");
  const cut = raw.indexOf("?");
  const path = cut < 0 ? raw : raw.slice(0, cut);
  const query = cut < 0 ? "" : raw.slice(cut + 1);
  const parts = path.split("/").filter(Boolean);
  let route = { view: "team" };
  if (parts[0] === "people" && parts.length === 1) route = { view: "people" };
  else if (parts[0] === "people" && parts.length === 2) {
    let login = null;
    try {
      login = decodeURIComponent(parts[1]);
    } catch {
      login = null;
    }
    route = { view: "person", login: login !== null && LOGIN_RE.test(login) ? login : null };
  } else if (parts[0] === "me") route = { view: "me" };
  else if (parts[0] === "privacy") route = { view: "privacy" };

  const q = new URLSearchParams(query);
  // The service sends a failed sign-in back to "#/me?signin=failed".
  if (route.view === "me") route.signinFailed = q.get("signin") === "failed";
  const get = (k) => q.get(k) ?? "";
  const unique = (values) => values.length ? [...new Set(values)].sort() : null;
  const validTitle = (s) => s.trim().length > 0 && [...s].length <= 1024;
  const titles = q.getAll("msTitle").filter(validTitle).map((s) => `title:${s}`);
  if (get("msNone") === "1") titles.push(NO_MILESTONE);
  if (get("msUnknown") === "1") titles.push(UNKNOWN_MILESTONE);
  if (!["msTitle", "msNone", "msUnknown"].some((k) => q.has(k)) && validTitle(get("milestone"))) {
    const m = get("milestone");
    titles.push(m === "none" ? NO_MILESTONE : `title:${m}`);
  }
  const areaId = /^[a-z0-9][a-z0-9-]*$/;
  const areas = q.getAll("areaIn").filter((key) => {
    const [repo, id, extra] = key.split(":");
    return id !== undefined && extra === undefined && REPO_RE.test(repo) && (id === "~unknown" || areaId.test(id));
  });
  areas.push(...q.getAll("areaAny").filter((s) => areaId.test(s)));
  if (!q.has("areaAny") && !q.has("areaIn") && areaId.test(get("area"))) areas.push(get("area"));
  const f = {
    repo: REPO_RE.test(get("repo")) ? get("repo") : "",
    milestone: unique(titles),
    area: route.view === "team" ? unique(areas) : null,
    stage: Object.hasOwn(data.stage, get("stage")) ? get("stage") : "",
    priority: route.view === "team" && PRIORITY_KEYS.has(get("priority")) ? get("priority") : "",
    owner: data.owners.some((o) => o.key === get("owner")) ? get("owner") : "",
    who: WHO.has(get("who")) ? get("who") : "",
    late: get("late") === "1",
    q: get("q").slice(0, 100),
    sort: /^[a-z-]{1,20}$/.test(get("sort")) ? get("sort") : "",
    dir: DIRS.has(get("dir")) ? get("dir") : "",
  };
  return { route, filters: f };
}

/** The hash for a view with these filters; empty values are left out. */
export function buildHash(path, filters, { keepSort = true } = {}) {
  const q = new URLSearchParams();
  for (const k of FILTER_KEYS) {
    const v = filters[k];
    if (k === "milestone") appendMilestones(q, v);
    else if (k === "area") {
      if (path === "/") for (const area of [...new Set(v || [])].sort()) {
        const wildcardKey = v.length > 1 ? "areaAny" : "area";
        q.append(area.includes(":") ? "areaIn" : wildcardKey, area);
      }
    } else if (k === "priority") {
      if (path === "/" && v) q.set(k, v);
    } else if (v === true) q.set(k, "1");
    else if (v) q.set(k, v);
  }
  if (keepSort && filters.sort) {
    q.set("sort", filters.sort);
    if (filters.dir) q.set("dir", filters.dir);
  }
  const s = q.toString();
  return `#${path}${s ? `?${s}` : ""}`;
}

/** Carry the active milestone scope across view jumps, alongside the destination's filters. */
export function scopedJump(hash, milestones) {
  const [path, query] = hash.split("?");
  if (!milestones?.length || !(path === "#/" || path === "#/me" || path === "#/people" || path.startsWith("#/people/"))) return hash;
  const params = new URLSearchParams(query);
  if (["milestone", "msTitle", "msNone", "msUnknown"].some((key) => params.has(key))) return hash;
  appendMilestones(params, milestones);
  return `${path}?${params}`;
}

/** Replace some filters and navigate; history keeps one entry per change. */
export function setFilters(path, filters, change, opts) {
  const next = { ...filters, ...change };
  location.hash = buildHash(path, next, opts);
}
