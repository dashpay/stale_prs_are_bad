# Native stacks on the dashboard and in digests

GitHub can land several layers together. A reviewer needs the individual links, oldest outstanding action and policy verdicts for the layers they already see. Slot admission and occupancy count each PR separately.

## GitHub observation

The analyzer reads `GET /repos/{owner}/{repo}/stacks?per_page=100` after the existing dashboard and review observation reads. Each stack comes with an ordered roster. The scheduled GitHub App token already has Pull requests read access to every governed repository. Use the REST media type and API version 2026-03-10. Read up to two pages per repository, with one five-second deadline and a 1 MiB decoded-byte budget for both. Request the second page only if GitHub advertises it. Log remaining pagination, denied reads and malformed responses. A failed optional read leaves the regular dashboard intact. [REST reference](https://docs.github.com/en/rest/pulls/stacks)

On 2026-12-13 the list and individual stack endpoints put platform #6795 at the bottom and #6896 at the top of seven layers in stack 6913. The PR GraphQL stackEntry.position values were 1 and 7. The REST pull list also carried position and size. Reading stackEntry on the core paginated GraphQL query would couple its availability to the entire repository read and could mix old and new rosters across pages. Branch names and PR numbers alone cannot establish membership. [GitHub's stack APIs](https://docs.github.com/en/pull-requests/reference/stacked-pull-requests-apis-and-webhooks)

Add optional numeric `stack: {number, position, size, closed?}` to existing dashboard PRs. Repository plus stack number is the identity. Match open members by repository and PR number, which survives pushes. The size and one-based position describe the returned roster, including closed layers. Exclude closed stacks and mark the closed count when nonzero. Suppress duplicate stack numbers and overlapping PR claims across acquired pages. Refresh observations from scratch in each snapshot. Fit the actual serialized bytes with and without review evidence, stripping optional observations to fit the budget, then dropping stack data together if core and stack metadata alone exceed it. Legacy core-only historical backfills retain their existing size.

## Time and scope

Label membership as observed at the snapshot. A later verdict can update the stage of a visible layer but cannot attest membership. Suppress grouping for stale repositories and for a stack when a newer open list proves a previously seen layer has closed. Same-head relinks between samples become visible on the next analyzer snapshot. No changes to engine writes, pushes, slots, verdicts or authorization.

Validate positive numbers, unique positions, sizes up to 10,000 and consistent totals across the repository before filtering. Strip inconsistent groups before service persistence. Service assembly clears stale groups and the overlay clears groups affected by an observed closure. Group within each already filtered and sorted list, positioned at its first eligible member. The team's default board orders members by GitHub layer and explicit sorts retain their order inside a group. Action queues keep the oldest eligible action first within each group and label each PR with its GitHub position. Missing PR data in an owed list still renders the original reference. A partial roster reports how many are shown out of the observed size. Count only visible layers at the PR Hygiene ready-to-merge stage and identify that measure by name. An unknown verdict contributes no pass and is identified as unknown. Keep the existing people counters, charts and slot counts.

```text
Reviews you owe (3)
  ▸ platform stack 6913 (snapshot) · 2 of 7 layers shown · 0 of 2 policy-ready
    #6800: Review consensus changes
  On expansion:
    layer 2  #6800   Review consensus changes        waiting 6d
    layer 6  #6834   Re-review your objection        waiting 2d
  #7070              Review storage changes          waiting 1d
```

Apply to Team open PRs and close/revive, People/Me owed and authored sections, text digests and Slack DM/channel PR lists. Keep recipients' lists distinct. Cut existing capped lists by PR priority before grouping. Preserve the exact first three references in each existing priority order (oldest wait first in review queues), counts, bounds and individual links on expansion. On the dashboard, use a closed native details/summary per stack per filtered list. Select the first eligible actionable obligation or blocker before native layer sorting. In owed lists, use the reviewer’s own part. Use the recorded stage when no action is available. Opening it reveals the original rows with their own detail buttons and GitHub links. The j/k shortcuts focus the summary and skip folded members. Enter and Space toggle it. A search jump opens the target stack before focusing the PR.

In personal Slack DMs, first select the three oldest eligible PRs for each list, then group the selected PRs under short stack headings with linked, numbered layers. Each layer uses one preview place. The other PRs go inside that list’s single overflow control, where the stack heading repeats if more layers follow. Opening the control reveals each remaining PR once. See the [personal digest layout and payload limits](SLACK_DM_DISCLOSURE_SPEC.md).


## Verification

Budget the final displayed slices, including the compact fallback and truncated disclosures. If group decoration would displace an existing PR, use the original flat format within that budget. Test a younger bottom layer, an older top layer and an interleaved standalone.

Check mixed policy states, missing evidence, all seven layers, subsets, identity across repositories, duplicate/disagreeing memberships, changed heads, closure, replacement and stale retention. Compare identities, recipients, priority previews and slot totals before and after adding stack data. Exercise static and service routes, persisted ingestion/overlay and digest text, Block Kit and the scheduled Python sender against synthetic transport, including payload boundaries. Run workspace, site and engine suites. After merge the coordinator checks deploy, the next ordinary analyzer snapshot and read-only live rendering.
