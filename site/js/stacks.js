// Normalize the whole snapshot before a filter can hide a contradictory layer.
export function normalizeStacks(prs, repos) {
  const fresh = new Set(repos.filter((r) => !r.stale && !r.fetch_error).map((r) => r.repo));
  const groups = new Map();
  const claims = new Map();
  for (const p of prs) {
    const s = p.stack;
    if (!s || !Number.isSafeInteger(s.number) || s.number < 1 || s.number > 0xffffffff || !fresh.has(p.repo)) {
      p.stack = null;
      continue;
    }
    const key = `${p.repo}#${s.number}`;
    const group = groups.get(key) || { members: [], positions: new Set(), size: s.size, closed: s.closed ?? 0 };
    if (claims.has(p.key)) {
      claims.get(p.key).invalid = true;
      group.invalid = true;
    }
    claims.set(p.key, group);
    const closed = s.closed === undefined ? 0 : s.closed;
    if (!p.url || p.key !== `${p.repo}#${p.number}` || !Number.isSafeInteger(s.position) || !Number.isSafeInteger(s.size) ||
        !Number.isSafeInteger(closed) || closed < 0 || closed >= s.size || s.position < 1 ||
        s.position > s.size || s.size > 10000 || group.positions.has(s.position) || s.size !== group.size || closed !== group.closed) {
      group.invalid = true;
    }
    group.positions.add(s.position);
    group.members.push(p);
    groups.set(key, group);
  }
  for (const group of groups.values()) {
    if (group.invalid || group.members.length > group.size - group.closed) {
      for (const p of group.members) p.stack = null;
    }
  }
}

export function stackStage(pr) {
  if (pr.stage !== "mergeable") return pr.stage;
  return pr.engine_state === "ready-to-merge" ? "policy-ready" : "policy verdict unknown";
}

export function stackGroups(items, prOf) {
  const ordered = [];
  const byStack = new Map();
  for (const item of items) {
    const p = prOf(item);
    if (!p?.stack) {
      ordered.push({ items: [item] });
      continue;
    }
    const key = `${p.repo}#${p.stack.number}`;
    let group = byStack.get(key);
    if (!group) {
      group = { items: [], stack: p.stack, repo: p.repo, seen: new Set(), ready: 0, unknown: 0 };
      ordered.push(group);
      byStack.set(key, group);
    }
    group.items.push(item);
    if (group.seen.has(p.key)) continue;
    group.seen.add(p.key);
    if (stackStage(p) === "policy-ready") group.ready++;
    if (p.stage === "unknown" || !p.engine_state || stackStage(p) === "policy verdict unknown") group.unknown++;
  }
  return ordered;
}
