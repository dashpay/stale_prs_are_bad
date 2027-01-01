---
---
# PR Hygiene Report
*Last updated: 2027-01-01 14:32 UTC · commit c6818bd*

## Summary
- Open PRs: **152** (28 clean · 15 CI failing · 8 changes requested · 19 unresolved comments · 3 deferred · 36 draft · 43 stale)
- PRs needing author action: **28**
- Total unresolved comments: **148**
- dashpay/platform: **63** open (14 clean · 11 CI failing · 0 changes requested · 4 unresolved comments · 1 deferred · 8 draft · 25 stale) · engine: 16 draft · 1 ready-to-merge · 6 waiting-author · 5 waiting-bots · 21 waiting-self-review · 14 no verdict
- dashpay/rust-dashcore: **38** open (5 clean · 4 CI failing · 8 changes requested · 1 unresolved comments · 0 deferred · 18 draft · 2 stale) · engine: 17 draft · 2 ready-for-human · 15 waiting-author · 1 waiting-self-review · 3 no verdict
- dashpay/tenderdash: **14** open (2 clean · 0 CI failing · 0 changes requested · 4 unresolved comments · 1 deferred · 4 draft · 3 stale) · engine: 6 draft · 1 ready-for-human · 1 ready-to-merge · 3 waiting-author · 2 waiting-self-review · 1 no verdict
- dashpay/grovedb: **16** open (6 clean · 0 CI failing · 0 changes requested · 1 unresolved comments · 0 deferred · 2 draft · 7 stale) · engine: 1 draft · 5 ready-for-human · 1 too-many-open-prs · 1 waiting-self-review · 8 no verdict
- dashpay/dash-evo-tool: **21** open (1 clean · 0 CI failing · 0 changes requested · 9 unresolved comments · 1 deferred · 4 draft · 6 stale) · engine: 4 draft · 9 waiting-author · 2 waiting-self-review · 6 no verdict

## Scoreboard
_Sort: unresolved-comments desc → needs-action desc → ready-for-review desc. Click any number to jump to the specific PRs it covers._

| Author | Open | Clean | CI failing | Unresolved Comments | Changes Requested | Deferred | Draft | Stale | Needs action | Ready for human | Total Unresolved Comments | Ready for Review | Δ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [@Claudius-Maginificent](#claudius-maginificent) | [24](#claudius-maginificent-open) | [1](#claudius-maginificent-clean) | — | [9](#claudius-maginificent-unresolved-comments) | — | — | [7](#claudius-maginificent-draft) | [7](#claudius-maginificent-stale) | [9](#claudius-maginificent-needs-action) | [1](#claudius-maginificent-ready-for-human) | [47](#claudius-maginificent-unresolved-comments) | — | ↓ 7 |
| [@QuantumExplorer](#quantumexplorer) | [41](#quantumexplorer-open) | [10](#quantumexplorer-clean) | [11](#quantumexplorer-ci-failing) | [5](#quantumexplorer-unresolved-comments) | — | — | [1](#quantumexplorer-draft) | [14](#quantumexplorer-stale) | [6](#quantumexplorer-needs-action) | — | [72](#quantumexplorer-unresolved-comments) | [10](#quantumexplorer-ready-for-review) | ↑ 1 |
| [@lklimek](#lklimek) | [7](#lklimek-open) | — | — | [2](#lklimek-unresolved-comments) | — | [2](#lklimek-deferred) | [2](#lklimek-draft) | [1](#lklimek-stale) | [2](#lklimek-needs-action) | — | [5](#lklimek-unresolved-comments) | [6](#lklimek-ready-for-review) | ↓ 4 |
| [@PastaPastaPasta](#pastapastapasta) | [32](#pastapastapasta-open) | [8](#pastapastapasta-clean) | [3](#pastapastapasta-ci-failing) | [1](#pastapastapasta-unresolved-comments) | [1](#pastapastapasta-changes-requested) | — | [7](#pastapastapasta-draft) | [12](#pastapastapasta-stale) | [2](#pastapastapasta-needs-action) | [7](#pastapastapasta-ready-for-human) | [11](#pastapastapasta-unresolved-comments) | — | ↓ 1 |
| [@romchornyi](#romchornyi) | [5](#romchornyi-open) | — | — | [1](#romchornyi-unresolved-comments) | — | — | [1](#romchornyi-draft) | [3](#romchornyi-stale) | [1](#romchornyi-needs-action) | — | [5](#romchornyi-unresolved-comments) | [11](#romchornyi-ready-for-review) | ↑ 1 |
| [@llbartekll](#llbartekll) | [9](#llbartekll-open) | [7](#llbartekll-clean) | [1](#llbartekll-ci-failing) | [1](#llbartekll-unresolved-comments) | — | — | — | — | [1](#llbartekll-needs-action) | [2](#llbartekll-ready-for-human) | [1](#llbartekll-unresolved-comments) | [5](#llbartekll-ready-for-review) | ↓ 2 |
| [@ZocoLini](#zocolini) | [7](#zocolini-open) | [2](#zocolini-clean) | — | — | [4](#zocolini-changes-requested) | — | [1](#zocolini-draft) | — | [4](#zocolini-needs-action) | — | — | [11](#zocolini-ready-for-review) | ↓ 4 |
| [@xdustinface](#xdustinface) | [13](#xdustinface-open) | — | — | — | [2](#xdustinface-changes-requested) | — | [10](#xdustinface-draft) | [1](#xdustinface-stale) | [2](#xdustinface-needs-action) | — | — | [5](#xdustinface-ready-for-review) | ↑ 1 |
| [@kwvg](#kwvg) | [2](#kwvg-open) | — | — | — | [1](#kwvg-changes-requested) | [1](#kwvg-deferred) | — | — | [1](#kwvg-needs-action) | — | — | — | ↑ 1 |
| [@HashEngineering](#hashengineering) | [1](#hashengineering-open) | — | — | — | — | — | — | [1](#hashengineering-stale) | — | — | — | [12](#hashengineering-ready-for-review) | ↓ 1 |
| [@shumkov](#shumkov) | [8](#shumkov-open) | — | — | — | — | — | [5](#shumkov-draft) | [3](#shumkov-stale) | — | — | — | [12](#shumkov-ready-for-review) | ↓ 1 |
| [@ktechmidas](#ktechmidas) | — | — | — | — | — | — | — | — | — | — | — | [2](#ktechmidas-ready-for-review) | ↓ 1 |
| [@bfoss765](#bfoss765) | [2](#bfoss765-open) | — | — | — | — | — | [2](#bfoss765-draft) | — | — | — | [7](#bfoss765-unresolved-comments) | — | — |
| [@DCG-Claude](#dcg-claude) | [1](#dcg-claude-open) | — | — | — | — | — | — | [1](#dcg-claude-stale) | — | — | — | — | ↓ 1 |

## Per-author detail

<a id="claudius-maginificent"></a>
### @Claudius-Maginificent
<a id="claudius-maginificent-open"></a>
#### Open (24)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 42 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 42 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 22 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 22 days old
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 6 unresolved (6 bot) · 11 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
  - Top thread: "🟡 Suggestion: The two-wallet regression test passes if the managing wallet is prompted twice and the older wallet is ski…" — 11 days old
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 44 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 44 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 11 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 4 unresolved (3 CodeRabbit, 1 bot) · 10 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 14 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 14 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 44 days stale · ✋ changes requested · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 44 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 24 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 24 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 20 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 20 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 11 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1353 fix(wallet): spend only final coins and top up other wallets' identities](https://github.com/dashpay/dash-evo-tool/pull/1353) — 1 unresolved (1 bot) · 11 days stale · 🐢 targets chore/bump-platform-e6456e49 · areas: fallback
  - Top thread: "🟡 Suggestion: A rejected broadcast can be treated as saved funding when the lock list is unreadable**" — 11 days old
- [dashpay/dash-evo-tool#1359 ci(release): add swap and a memory report to the arm64 release build](https://github.com/dashpay/dash-evo-tool/pull/1359) — 1 unresolved (1 CodeRabbit) · 10 days stale · areas: github · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1673 docs(spec): draft prunable signatures for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 1 unresolved (1 bot) · 10 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The draft status still presents the merged trust anchor as unimplemented**" — 10 days old
  - Blocker: Author response is required after the latest human objection
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/dash-evo-tool#1360 chore!: remove Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1360) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1761 fix(consensus): prevote a late re-proposal that has a POL majority](https://github.com/dashpay/tenderdash/pull/1761) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1762 fix(p2p): account received messages at decoded size and share channel limits between peers](https://github.com/dashpay/tenderdash/pull/1762) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1763 fix(consensus): propose the valid block again however late it was learned](https://github.com/dashpay/tenderdash/pull/1763) — 📝 draft · 🐢 targets fix/consensus-pol-reproposal-timeliness · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1769 fix(p2p): let the priority queue carry block responses over 20 MB](https://github.com/dashpay/tenderdash/pull/1769) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-needs-action"></a>
#### Needs action (9)
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 44 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 44 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 11 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 4 unresolved (3 CodeRabbit, 1 bot) · 10 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 14 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 14 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 24 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 24 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 20 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 20 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 11 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1359 ci(release): add swap and a memory report to the arm64 release build](https://github.com/dashpay/dash-evo-tool/pull/1359) — 1 unresolved (1 CodeRabbit) · 10 days stale · areas: github · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1673 docs(spec): draft prunable signatures for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 1 unresolved (1 bot) · 10 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The draft status still presents the merged trust anchor as unimplemented**" — 10 days old
  - Blocker: Author response is required after the latest human objection

<a id="claudius-maginificent-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-unresolved-comments"></a>
#### Unresolved Comments (9)
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 44 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 44 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 11 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 4 unresolved (3 CodeRabbit, 1 bot) · 10 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 14 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 14 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 24 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 24 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 20 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 20 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 11 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1359 ci(release): add swap and a memory report to the arm64 release build](https://github.com/dashpay/dash-evo-tool/pull/1359) — 1 unresolved (1 CodeRabbit) · 10 days stale · areas: github · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1673 docs(spec): draft prunable signatures for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 1 unresolved (1 bot) · 10 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The draft status still presents the merged trust anchor as unimplemented**" — 10 days old
  - Blocker: Author response is required after the latest human objection

<a id="claudius-maginificent-draft"></a>
#### Draft (7)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 42 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 42 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 44 days stale · ✋ changes requested · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 44 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1360 chore!: remove Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1360) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1761 fix(consensus): prevote a late re-proposal that has a POL majority](https://github.com/dashpay/tenderdash/pull/1761) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1762 fix(p2p): account received messages at decoded size and share channel limits between peers](https://github.com/dashpay/tenderdash/pull/1762) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1769 fix(p2p): let the priority queue carry block responses over 20 MB](https://github.com/dashpay/tenderdash/pull/1769) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-stale"></a>
#### Stale (7)
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 22 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 22 days old
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 6 unresolved (6 bot) · 11 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
  - Top thread: "🟡 Suggestion: The two-wallet regression test passes if the managing wallet is prompted twice and the older wallet is ski…" — 11 days old
- [dashpay/dash-evo-tool#1353 fix(wallet): spend only final coins and top up other wallets' identities](https://github.com/dashpay/dash-evo-tool/pull/1353) — 1 unresolved (1 bot) · 11 days stale · 🐢 targets chore/bump-platform-e6456e49 · areas: fallback
  - Top thread: "🟡 Suggestion: A rejected broadcast can be treated as saved funding when the lock list is unreadable**" — 11 days old
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/tenderdash#1763 fix(consensus): propose the valid block again however late it was learned](https://github.com/dashpay/tenderdash/pull/1763) — 📝 draft · 🐢 targets fix/consensus-pol-reproposal-timeliness · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-clean"></a>
#### Clean (1)
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="quantumexplorer"></a>
### @QuantumExplorer
<a id="quantumexplorer-open"></a>
#### Open (41)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 30 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 30 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 59 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 59 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 59 days stale · ⚠ merge conflict · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 59 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 58 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 58 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 27 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 27 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/platform#8388 fix(sdk)!: keep writing to a contract after nodes refuse batches on arrival](https://github.com/dashpay/platform/pull/8388) — 8 unresolved (8 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: \`firstNonceConsumed\` does not tell JavaScript callers whether the batch executed**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 34 days stale · ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 34 days old
- [dashpay/platform#8373 fix(platform-wallet): do not send an interrupted registration lock that became too small](https://github.com/dashpay/platform/pull/8373) — 5 unresolved (5 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A resumed withheld lock can dispatch using inputs already returned to another payment**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 56 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 56 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 26 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 26 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 26 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 26 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 26 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 26 days old
- [dashpay/platform#8355 feat(kotlin-example-app): add screens for address withdrawals, paying others and exact shielded fees](https://github.com/dashpay/platform/pull/8355) — 2 unresolved (2 bot) · 0 days stale · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`fbb6d7d6\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/grovedb#1137 docs(book): bind the note detection tag to the note's rho](https://github.com/dashpay/grovedb/pull/1137) — 1 unresolved (1 bot) · 4 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The copied-tag rule incorrectly implies that only address holders can create matching tags**" — 4 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 40d2c56fdca1ba727aad22773d6e0b4870ee1e70
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#8350 feat(kotlin-example-app): add screens for wallet masternodes, masternode votes and Core signing](https://github.com/dashpay/platform/pull/8350) — areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3abfc3061774ac924b4b240a371fd8a07976e6e4
- [dashpay/platform#8351 feat(kotlin-example-app): add the missing token and shielded token screens](https://github.com/dashpay/platform/pull/8351) — 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0befb5ac5b73d5b994615433a90b65642a3fb103
- [dashpay/platform#8352 feat(swift-example-app): screens for passphrase wallets, message signing, coin locks, signed payments and masternode transactions](https://github.com/dashpay/platform/pull/8352) — 🔴 CI failing · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f0b067a96e8d97a14238bbe9722a3009f035d5ee
- [dashpay/platform#8353 feat(swift-example-app): show exact shielded fees and pay other people](https://github.com/dashpay/platform/pull/8353) — 🔴 CI failing · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3de52ec6f3266994df7b967fcf0bbaa536d39150
- [dashpay/platform#8354 feat(swift-example-app): show contact payment fees and private key exchanges](https://github.com/dashpay/platform/pull/8354) — areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0db45365510937a5b079ec69085cab9cb4c25792
- [dashpay/platform#8356 feat(swift-example-app): screens for bound keys, proved keys, name contests, emergency switch votes, app transitions and write evidence](https://github.com/dashpay/platform/pull/8356) — 🔴 CI failing · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9a1b089640d7bc9886ed5a3dfaef0d635cc1acaf
- [dashpay/platform#8357 fix(kotlin-sdk): return a completed payment's result to a cancelled caller](https://github.com/dashpay/platform/pull/8357) — areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 2e4040c56c7b4ea5a0208a0d4ad028453a57e80b
- [dashpay/platform#8360 fix(dashmate): let a node check a refused transaction again when it is resent](https://github.com/dashpay/platform/pull/8360) — areas: rust-sdk, dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed d86a647ab0c886c532c7ae35c2ff7461ef195013
- [dashpay/platform#8361 fix(drive)!: list descending epoch infos newest first at protocol version 16](https://github.com/dashpay/platform/pull/8361) — 🔴 CI failing · areas: rs-drive, rs-drive-abci, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 951af56dfaa6ac2dc5ddcf62c83b6cc1613ffd3e
- [dashpay/platform#8364 fix(sdk)!: say in the type whether a batch carries its signature inside](https://github.com/dashpay/platform/pull/8364) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 201a449616f252c38ce01db0fb8536bafdbaa5af
- [dashpay/platform#8365 feat(sdk): list and acknowledge unfinished asset locks in Kotlin and React Native](https://github.com/dashpay/platform/pull/8365) — areas: kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 065f394ea6fa0c345bc58839bd1a39d348e67a67
- [dashpay/platform#8368 fix(platform-wallet)!: count the user fee increase in the wallet's fee reserves](https://github.com/dashpay/platform/pull/8368) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5652a3e7dd1c67027beb0be0ea6e9c0431087ef6
- [dashpay/platform#8369 fix(drive-abci): refuse a stale anchor and meter pool reads for a single-item shielded batch in check tx](https://github.com/dashpay/platform/pull/8369) — 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5725f1192c6eb8d0c7fc955d833f463a78312a6f
- [dashpay/platform#8370 fix(drive)!: remove the has_raw_enabled setting, which changed metered costs](https://github.com/dashpay/platform/pull/8370) — 🔴 CI failing · areas: rs-drive, rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 56a3f0a0af083460fb660893df6bcc675c43e00c
- [dashpay/platform#8374 feat(kotlin-example-app): add the missing moderation, identity key and document screens](https://github.com/dashpay/platform/pull/8374) — 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed cd9876ed17acdfdadc7b61f538371fefd1041f41
- [dashpay/platform#8375 docs(book): use a pattern example that protocol version 16 registers](https://github.com/dashpay/platform/pull/8375) — 🔴 CI failing · areas: dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b32e165216bfb8c0cae21419c552c577ad26f688
- [dashpay/platform#8376 feat(sdk)!: report a batch that went through as sent, even when its outcome cannot be read](https://github.com/dashpay/platform/pull/8376) — 🔴 CI failing · areas: swift-sdk, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 1b1d339685f81490a91d638ab1850f0bcae2ea38
- [dashpay/platform#8377 fix(wasm-sdk)!: answer undefined for every lookup that finds nothing](https://github.com/dashpay/platform/pull/8377) — areas: js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a79edab6d50e8d0cd74a40dee337d0a13a4f565f
- [dashpay/platform#8378 feat(sdk)!: let the C layer and the Swift SDK agree to a document action fee](https://github.com/dashpay/platform/pull/8378) — areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f69ab5c6d7a8667f347a56f0acbe2e9b5ad1d816
- [dashpay/platform#8379 feat(kotlin-sdk)!: agree to a document action fee](https://github.com/dashpay/platform/pull/8379) — 🐢 targets feat/sdk-hosts-agree-to-action-fee · areas: kotlin-sdk, sdk-parity, fallback
- [dashpay/platform#8381 feat(react-native-sdk): agree to a document action fee](https://github.com/dashpay/platform/pull/8381) — 🐢 targets feat/kotlin-agrees-to-action-fee · areas: sdk-parity, fallback
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-needs-action"></a>
#### Needs action (6)
- [dashpay/platform#8388 fix(sdk)!: keep writing to a contract after nodes refuse batches on arrival](https://github.com/dashpay/platform/pull/8388) — 8 unresolved (8 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: \`firstNonceConsumed\` does not tell JavaScript callers whether the batch executed**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#8373 fix(platform-wallet): do not send an interrupted registration lock that became too small](https://github.com/dashpay/platform/pull/8373) — 5 unresolved (5 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A resumed withheld lock can dispatch using inputs already returned to another payment**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 56 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 56 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#8355 feat(kotlin-example-app): add screens for address withdrawals, paying others and exact shielded fees](https://github.com/dashpay/platform/pull/8355) — 2 unresolved (2 bot) · 0 days stale · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`fbb6d7d6\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/grovedb#1137 docs(book): bind the note detection tag to the note's rho](https://github.com/dashpay/grovedb/pull/1137) — 1 unresolved (1 bot) · 4 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The copied-tag rule incorrectly implies that only address holders can create matching tags**" — 4 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 40d2c56fdca1ba727aad22773d6e0b4870ee1e70
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-unresolved-comments"></a>
#### Unresolved Comments (5)
- [dashpay/platform#8388 fix(sdk)!: keep writing to a contract after nodes refuse batches on arrival](https://github.com/dashpay/platform/pull/8388) — 8 unresolved (8 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: \`firstNonceConsumed\` does not tell JavaScript callers whether the batch executed**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#8373 fix(platform-wallet): do not send an interrupted registration lock that became too small](https://github.com/dashpay/platform/pull/8373) — 5 unresolved (5 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A resumed withheld lock can dispatch using inputs already returned to another payment**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 56 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 56 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#8355 feat(kotlin-example-app): add screens for address withdrawals, paying others and exact shielded fees](https://github.com/dashpay/platform/pull/8355) — 2 unresolved (2 bot) · 0 days stale · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`fbb6d7d6\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/grovedb#1137 docs(book): bind the note detection tag to the note's rho](https://github.com/dashpay/grovedb/pull/1137) — 1 unresolved (1 bot) · 4 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The copied-tag rule incorrectly implies that only address holders can create matching tags**" — 4 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 40d2c56fdca1ba727aad22773d6e0b4870ee1e70

<a id="quantumexplorer-ci-failing"></a>
#### CI Failing (11)
- [dashpay/platform#8351 feat(kotlin-example-app): add the missing token and shielded token screens](https://github.com/dashpay/platform/pull/8351) — 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0befb5ac5b73d5b994615433a90b65642a3fb103
- [dashpay/platform#8352 feat(swift-example-app): screens for passphrase wallets, message signing, coin locks, signed payments and masternode transactions](https://github.com/dashpay/platform/pull/8352) — 🔴 CI failing · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f0b067a96e8d97a14238bbe9722a3009f035d5ee
- [dashpay/platform#8353 feat(swift-example-app): show exact shielded fees and pay other people](https://github.com/dashpay/platform/pull/8353) — 🔴 CI failing · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3de52ec6f3266994df7b967fcf0bbaa536d39150
- [dashpay/platform#8356 feat(swift-example-app): screens for bound keys, proved keys, name contests, emergency switch votes, app transitions and write evidence](https://github.com/dashpay/platform/pull/8356) — 🔴 CI failing · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9a1b089640d7bc9886ed5a3dfaef0d635cc1acaf
- [dashpay/platform#8361 fix(drive)!: list descending epoch infos newest first at protocol version 16](https://github.com/dashpay/platform/pull/8361) — 🔴 CI failing · areas: rs-drive, rs-drive-abci, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 951af56dfaa6ac2dc5ddcf62c83b6cc1613ffd3e
- [dashpay/platform#8364 fix(sdk)!: say in the type whether a batch carries its signature inside](https://github.com/dashpay/platform/pull/8364) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 201a449616f252c38ce01db0fb8536bafdbaa5af
- [dashpay/platform#8369 fix(drive-abci): refuse a stale anchor and meter pool reads for a single-item shielded batch in check tx](https://github.com/dashpay/platform/pull/8369) — 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5725f1192c6eb8d0c7fc955d833f463a78312a6f
- [dashpay/platform#8370 fix(drive)!: remove the has_raw_enabled setting, which changed metered costs](https://github.com/dashpay/platform/pull/8370) — 🔴 CI failing · areas: rs-drive, rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 56a3f0a0af083460fb660893df6bcc675c43e00c
- [dashpay/platform#8374 feat(kotlin-example-app): add the missing moderation, identity key and document screens](https://github.com/dashpay/platform/pull/8374) — 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed cd9876ed17acdfdadc7b61f538371fefd1041f41
- [dashpay/platform#8375 docs(book): use a pattern example that protocol version 16 registers](https://github.com/dashpay/platform/pull/8375) — 🔴 CI failing · areas: dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b32e165216bfb8c0cae21419c552c577ad26f688
- [dashpay/platform#8376 feat(sdk)!: report a batch that went through as sent, even when its outcome cannot be read](https://github.com/dashpay/platform/pull/8376) — 🔴 CI failing · areas: swift-sdk, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 1b1d339685f81490a91d638ab1850f0bcae2ea38

<a id="quantumexplorer-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="quantumexplorer-stale"></a>
#### Stale (14)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 30 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 30 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 59 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 59 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 59 days stale · ⚠ merge conflict · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 59 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 58 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 58 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 27 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 27 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 34 days stale · ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 34 days old
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 26 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 26 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 26 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 26 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 26 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 26 days old
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#8379 feat(kotlin-sdk)!: agree to a document action fee](https://github.com/dashpay/platform/pull/8379) — 🐢 targets feat/sdk-hosts-agree-to-action-fee · areas: kotlin-sdk, sdk-parity, fallback
- [dashpay/platform#8381 feat(react-native-sdk): agree to a document action fee](https://github.com/dashpay/platform/pull/8381) — 🐢 targets feat/kotlin-agrees-to-action-fee · areas: sdk-parity, fallback

<a id="quantumexplorer-clean"></a>
#### Clean (10)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#8350 feat(kotlin-example-app): add screens for wallet masternodes, masternode votes and Core signing](https://github.com/dashpay/platform/pull/8350) — areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3abfc3061774ac924b4b240a371fd8a07976e6e4
- [dashpay/platform#8354 feat(swift-example-app): show contact payment fees and private key exchanges](https://github.com/dashpay/platform/pull/8354) — areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0db45365510937a5b079ec69085cab9cb4c25792
- [dashpay/platform#8357 fix(kotlin-sdk): return a completed payment's result to a cancelled caller](https://github.com/dashpay/platform/pull/8357) — areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 2e4040c56c7b4ea5a0208a0d4ad028453a57e80b
- [dashpay/platform#8360 fix(dashmate): let a node check a refused transaction again when it is resent](https://github.com/dashpay/platform/pull/8360) — areas: rust-sdk, dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed d86a647ab0c886c532c7ae35c2ff7461ef195013
- [dashpay/platform#8365 feat(sdk): list and acknowledge unfinished asset locks in Kotlin and React Native](https://github.com/dashpay/platform/pull/8365) — areas: kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 065f394ea6fa0c345bc58839bd1a39d348e67a67
- [dashpay/platform#8368 fix(platform-wallet)!: count the user fee increase in the wallet's fee reserves](https://github.com/dashpay/platform/pull/8368) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5652a3e7dd1c67027beb0be0ea6e9c0431087ef6
- [dashpay/platform#8377 fix(wasm-sdk)!: answer undefined for every lookup that finds nothing](https://github.com/dashpay/platform/pull/8377) — areas: js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a79edab6d50e8d0cd74a40dee337d0a13a4f565f
- [dashpay/platform#8378 feat(sdk)!: let the C layer and the Swift SDK agree to a document action fee](https://github.com/dashpay/platform/pull/8378) — areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f69ab5c6d7a8667f347a56f0acbe2e9b5ad1d816
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-ready-for-review"></a>
#### Ready for Review (10)
- [dashpay/grovedb#1106 perf(merk): stop allocating room for 10,000 nodes on every commit](https://github.com/dashpay/grovedb/pull/1106) — by @PastaPastaPasta · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1108 perf(storage): serve a transaction's own pending writes from memory](https://github.com/dashpay/grovedb/pull/1108) — by @PastaPastaPasta · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1112 perf(proof): stop formatting the whole query at every proof layer](https://github.com/dashpay/grovedb/pull/1112) — by @PastaPastaPasta · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1113 perf(commitment-tree): derive the note tree root once per batch, not once per note](https://github.com/dashpay/grovedb/pull/1113) — by @PastaPastaPasta · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1121 perf(commitment-tree): stop rehashing the whole note pool for every wallet witness](https://github.com/dashpay/grovedb/pull/1121) — by @PastaPastaPasta · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1135 fix(proof)!: refuse V0 proof envelopes from GROVE_V3](https://github.com/dashpay/grovedb/pull/1135) — by @PastaPastaPasta · areas: fallback · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
- [dashpay/platform#8362 refactor(platform-wallet): order unconfirmed sends for the replay in one place](https://github.com/dashpay/platform/pull/8362) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#8367 fix(swift-sdk): let Rust decide which unconfirmed sends are replayed at start](https://github.com/dashpay/platform/pull/8367) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8382 feat(platform-wallet): store a Core payment before sending it](https://github.com/dashpay/platform/pull/8382) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8386 fix(platform-wallet-storage): replay unconfirmed sends at start from the SQLite store](https://github.com/dashpay/platform/pull/8386) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="lklimek"></a>
### @lklimek
<a id="lklimek-open"></a>
#### Open (7)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 29 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 29 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 2 unresolved (2 bot) · 10 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Version-3 genesis and activation can still be documented with witness limits that the implementation rejec…" — 10 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6469 fix(platform-wallet)!: count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 1 unresolved (1 bot) · 10 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The rewritten shutdown test no longer covers cancellation while a snapshot read is running**" — 10 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 95696082f0aa604655ed9be58e661d9177282f14
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — ⏸ deferred · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 4c21c169291a0c4ac92a0d4d2e413ecb43b4597b
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · areas: dpp, rs-platform-wallet, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6676 ci: scan the commits a pull request adds for secrets with gitleaks](https://github.com/dashpay/platform/pull/6676) — 📝 draft · ⏸ deferred · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-needs-action"></a>
#### Needs action (2)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 29 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 29 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 2 unresolved (2 bot) · 10 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Version-3 genesis and activation can still be documented with witness limits that the implementation rejec…" — 10 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="lklimek-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 29 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 29 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 2 unresolved (2 bot) · 10 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Version-3 genesis and activation can still be documented with witness limits that the implementation rejec…" — 10 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="lklimek-deferred"></a>
#### Deferred (2)
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — ⏸ deferred · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 4c21c169291a0c4ac92a0d4d2e413ecb43b4597b
- [dashpay/platform#6676 ci: scan the commits a pull request adds for secrets with gitleaks](https://github.com/dashpay/platform/pull/6676) — 📝 draft · ⏸ deferred · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-draft"></a>
#### Draft (2)
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · areas: dpp, rs-platform-wallet, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-stale"></a>
#### Stale (1)
- [dashpay/platform#6469 fix(platform-wallet)!: count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 1 unresolved (1 bot) · 10 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The rewritten shutdown test no longer covers cancellation while a snapshot read is running**" — 10 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 95696082f0aa604655ed9be58e661d9177282f14

<a id="lklimek-ready-for-review"></a>
#### Ready for Review (6)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#8360 fix(dashmate): let a node check a refused transaction again when it is resent](https://github.com/dashpay/platform/pull/8360) — by @QuantumExplorer · areas: rust-sdk, dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed d86a647ab0c886c532c7ae35c2ff7461ef195013
- [dashpay/platform#8368 fix(platform-wallet)!: count the user fee increase in the wallet's fee reserves](https://github.com/dashpay/platform/pull/8368) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5652a3e7dd1c67027beb0be0ea6e9c0431087ef6
- [dashpay/platform#8378 feat(sdk)!: let the C layer and the Swift SDK agree to a document action fee](https://github.com/dashpay/platform/pull/8378) — by @QuantumExplorer · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f69ab5c6d7a8667f347a56f0acbe2e9b5ad1d816
- [dashpay/platform#8386 fix(platform-wallet-storage): replay unconfirmed sends at start from the SQLite store](https://github.com/dashpay/platform/pull/8386) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta"></a>
### @PastaPastaPasta
<a id="pastapastapasta-open"></a>
#### Open (32)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state](https://github.com/dashpay/platform/pull/4648) — 4 unresolved (4 bot) · 88 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 88 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 9 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 9 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1779 ci: run only the bottom and the top of a stack](https://github.com/dashpay/tenderdash/pull/1779) — 2 unresolved (2 bot) · 8 days stale · 🐢 targets ci/tiered-checks · areas: github, fallback
  - Top thread: "✅ **Resolved** at \`12a40ce3\`; see the replies below." — 8 days old
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 34 days stale · 📝 draft · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 34 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 33 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 33 days old
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 🔴 CI failing · 📝 draft · areas: github, fallback
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/grovedb#1106 perf(merk): stop allocating room for 10,000 nodes on every commit](https://github.com/dashpay/grovedb/pull/1106) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1108 perf(storage): serve a transaction's own pending writes from memory](https://github.com/dashpay/grovedb/pull/1108) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1109 perf(storage): write a batch straight into its transaction](https://github.com/dashpay/grovedb/pull/1109) — 🐢 targets perf/tx-pending-point-reads · areas: fallback
- [dashpay/grovedb#1110 perf(storage): move keys and values through a storage batch](https://github.com/dashpay/grovedb/pull/1110) — 🐢 targets perf/apply-batch-into-transaction · areas: fallback
- [dashpay/grovedb#1112 perf(proof): stop formatting the whole query at every proof layer](https://github.com/dashpay/grovedb/pull/1112) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1113 perf(commitment-tree): derive the note tree root once per batch, not once per note](https://github.com/dashpay/grovedb/pull/1113) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1121 perf(commitment-tree): stop rehashing the whole note pool for every wallet witness](https://github.com/dashpay/grovedb/pull/1121) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1135 fix(proof)!: refuse V0 proof envelopes from GROVE_V3](https://github.com/dashpay/grovedb/pull/1135) — areas: fallback · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7349 feat(platform): explore a Rust consensus engine that matches Tenderdash](https://github.com/dashpay/platform/pull/7349) — 📝 draft · areas: rs-drive-abci, dashmate, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7422 feat(platform)!: run smart contracts on Dash Platform (DashVM)](https://github.com/dashpay/platform/pull/7422) — ✋ changes requested · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7811 feat(platform)!: let contracts publish messages and check BLS12-381 signatures](https://github.com/dashpay/platform/pull/7811) — ⚠ merge conflict · 📝 draft · 🐢 targets feat/dashvm · areas: rs-drive-abci, dpp, swift-sdk, kotlin-sdk, fallback
- [dashpay/platform#8324 feat(platform)!: charge contracts for memory that no cache holds](https://github.com/dashpay/platform/pull/8324) — 📝 draft · 🐢 targets feat/dashvm · areas: fallback
- [dashpay/platform#8345 feat(platform)!: bring the prices of some operations closer to the time they take](https://github.com/dashpay/platform/pull/8345) — 📝 draft · 🐢 targets feat/dashvm-memory-price · areas: rs-drive-abci, fallback
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1724 ci: run Linux jobs on self-hosted runners](https://github.com/dashpay/rust-dashcore/pull/1724) — 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1752 feat: add \`rdashd\`, a Dash full node in Rust](https://github.com/dashpay/rust-dashcore/pull/1752) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: github, fallback
- [dashpay/rust-dashcore#1768 feat(dash-spv): keep stored filters for an older scan](https://github.com/dashpay/rust-dashcore/pull/1768) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Automatic review paused); post \`/manki review\` to resume it
- [dashpay/rust-dashcore#1769 feat(key-wallet)!: give wallet backups a version](https://github.com/dashpay/rust-dashcore/pull/1769) — areas: key-wallet, key-wallet-manager, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1774 fix(key-wallet): limit the search of \`OptimalConsolidation\`](https://github.com/dashpay/rust-dashcore/pull/1774) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1777 fix(key-wallet-manager)!: import extended keys for the manager's network](https://github.com/dashpay/rust-dashcore/pull/1777) — 🔴 CI failing · areas: key-wallet-manager · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/tenderdash#1780 feat(consensus)!: block seeds, a random value released once a block is final](https://github.com/dashpay/tenderdash/pull/1780) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-needs-action"></a>
#### Needs action (2)
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 9 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 9 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="pastapastapasta-ready-for-human"></a>
#### Ready for human (7)
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 9 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 9 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/grovedb#1106 perf(merk): stop allocating room for 10,000 nodes on every commit](https://github.com/dashpay/grovedb/pull/1106) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1108 perf(storage): serve a transaction's own pending writes from memory](https://github.com/dashpay/grovedb/pull/1108) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1112 perf(proof): stop formatting the whole query at every proof layer](https://github.com/dashpay/grovedb/pull/1112) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1113 perf(commitment-tree): derive the note tree root once per batch, not once per note](https://github.com/dashpay/grovedb/pull/1113) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1121 perf(commitment-tree): stop rehashing the whole note pool for every wallet witness](https://github.com/dashpay/grovedb/pull/1121) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1774 fix(key-wallet): limit the search of \`OptimalConsolidation\`](https://github.com/dashpay/rust-dashcore/pull/1774) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 9 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 9 days old
  - Blocker: All policy requirements are satisfied

<a id="pastapastapasta-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="pastapastapasta-ci-failing"></a>
#### CI Failing (3)
- [dashpay/rust-dashcore#1724 ci: run Linux jobs on self-hosted runners](https://github.com/dashpay/rust-dashcore/pull/1724) — 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1768 feat(dash-spv): keep stored filters for an older scan](https://github.com/dashpay/rust-dashcore/pull/1768) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Automatic review paused); post \`/manki review\` to resume it
- [dashpay/rust-dashcore#1777 fix(key-wallet-manager)!: import extended keys for the manager's network](https://github.com/dashpay/rust-dashcore/pull/1777) — 🔴 CI failing · areas: key-wallet-manager · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="pastapastapasta-draft"></a>
#### Draft (7)
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 🔴 CI failing · 📝 draft · areas: github, fallback
- [dashpay/platform#7349 feat(platform): explore a Rust consensus engine that matches Tenderdash](https://github.com/dashpay/platform/pull/7349) — 📝 draft · areas: rs-drive-abci, dashmate, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7422 feat(platform)!: run smart contracts on Dash Platform (DashVM)](https://github.com/dashpay/platform/pull/7422) — ✋ changes requested · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1752 feat: add \`rdashd\`, a Dash full node in Rust](https://github.com/dashpay/rust-dashcore/pull/1752) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: github, fallback
- [dashpay/tenderdash#1780 feat(consensus)!: block seeds, a random value released once a block is final](https://github.com/dashpay/tenderdash/pull/1780) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-stale"></a>
#### Stale (12)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state](https://github.com/dashpay/platform/pull/4648) — 4 unresolved (4 bot) · 88 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 88 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1779 ci: run only the bottom and the top of a stack](https://github.com/dashpay/tenderdash/pull/1779) — 2 unresolved (2 bot) · 8 days stale · 🐢 targets ci/tiered-checks · areas: github, fallback
  - Top thread: "✅ **Resolved** at \`12a40ce3\`; see the replies below." — 8 days old
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 34 days stale · 📝 draft · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 34 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 33 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 33 days old
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/grovedb#1109 perf(storage): write a batch straight into its transaction](https://github.com/dashpay/grovedb/pull/1109) — 🐢 targets perf/tx-pending-point-reads · areas: fallback
- [dashpay/grovedb#1110 perf(storage): move keys and values through a storage batch](https://github.com/dashpay/grovedb/pull/1110) — 🐢 targets perf/apply-batch-into-transaction · areas: fallback
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7811 feat(platform)!: let contracts publish messages and check BLS12-381 signatures](https://github.com/dashpay/platform/pull/7811) — ⚠ merge conflict · 📝 draft · 🐢 targets feat/dashvm · areas: rs-drive-abci, dpp, swift-sdk, kotlin-sdk, fallback
- [dashpay/platform#8324 feat(platform)!: charge contracts for memory that no cache holds](https://github.com/dashpay/platform/pull/8324) — 📝 draft · 🐢 targets feat/dashvm · areas: fallback
- [dashpay/platform#8345 feat(platform)!: bring the prices of some operations closer to the time they take](https://github.com/dashpay/platform/pull/8345) — 📝 draft · 🐢 targets feat/dashvm-memory-price · areas: rs-drive-abci, fallback

<a id="pastapastapasta-clean"></a>
#### Clean (8)
- [dashpay/grovedb#1106 perf(merk): stop allocating room for 10,000 nodes on every commit](https://github.com/dashpay/grovedb/pull/1106) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1108 perf(storage): serve a transaction's own pending writes from memory](https://github.com/dashpay/grovedb/pull/1108) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1112 perf(proof): stop formatting the whole query at every proof layer](https://github.com/dashpay/grovedb/pull/1112) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1113 perf(commitment-tree): derive the note tree root once per batch, not once per note](https://github.com/dashpay/grovedb/pull/1113) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1121 perf(commitment-tree): stop rehashing the whole note pool for every wallet witness](https://github.com/dashpay/grovedb/pull/1121) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1135 fix(proof)!: refuse V0 proof envelopes from GROVE_V3](https://github.com/dashpay/grovedb/pull/1135) — areas: fallback · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
- [dashpay/rust-dashcore#1769 feat(key-wallet)!: give wallet backups a version](https://github.com/dashpay/rust-dashcore/pull/1769) — areas: key-wallet, key-wallet-manager, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1774 fix(key-wallet): limit the search of \`OptimalConsolidation\`](https://github.com/dashpay/rust-dashcore/pull/1774) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi"></a>
### @romchornyi
<a id="romchornyi-open"></a>
#### Open (5)
- [dashpay/platform#7920 feat(platform-wallet)!: state machine recording transfers to the wallets' identities](https://github.com/dashpay/platform/pull/7920) — 3 unresolved (2 CodeRabbit, 1 bot) · 4 days stale · ⚠ merge conflict · areas: rs-platform-wallet, wallet-storage, rust-dapi, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#7921 feat(platform-wallet)!: record transfers to the wallets' identities from the stream](https://github.com/dashpay/platform/pull/7921) — 2 unresolved (1 CodeRabbit, 1 bot) · 5 days stale · ⚠ merge conflict · 🐢 targets feat/identity-incoming-credits-machine · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`47a99242\`; see the replies below." — 5 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7942 feat(platform-wallet-ffi): persist incoming credits and switch their recording](https://github.com/dashpay/platform/pull/7942) — 📝 draft · 🐢 targets feat/identity-incoming-credits-watch · areas: rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7943 feat(swift-sdk)!: store incoming credits and read the transfers received](https://github.com/dashpay/platform/pull/7943) — 📝 draft · 🐢 targets feat/identity-incoming-credits-ffi · areas: rs-platform-wallet, swift-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#7920 feat(platform-wallet)!: state machine recording transfers to the wallets' identities](https://github.com/dashpay/platform/pull/7920) — 3 unresolved (2 CodeRabbit, 1 bot) · 4 days stale · ⚠ merge conflict · areas: rs-platform-wallet, wallet-storage, rust-dapi, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="romchornyi-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#7920 feat(platform-wallet)!: state machine recording transfers to the wallets' identities](https://github.com/dashpay/platform/pull/7920) — 3 unresolved (2 CodeRabbit, 1 bot) · 4 days stale · ⚠ merge conflict · areas: rs-platform-wallet, wallet-storage, rust-dapi, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="romchornyi-draft"></a>
#### Draft (1)
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-stale"></a>
#### Stale (3)
- [dashpay/platform#7921 feat(platform-wallet)!: record transfers to the wallets' identities from the stream](https://github.com/dashpay/platform/pull/7921) — 2 unresolved (1 CodeRabbit, 1 bot) · 5 days stale · ⚠ merge conflict · 🐢 targets feat/identity-incoming-credits-machine · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`47a99242\`; see the replies below." — 5 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#7942 feat(platform-wallet-ffi): persist incoming credits and switch their recording](https://github.com/dashpay/platform/pull/7942) — 📝 draft · 🐢 targets feat/identity-incoming-credits-watch · areas: rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7943 feat(swift-sdk)!: store incoming credits and read the transfers received](https://github.com/dashpay/platform/pull/7943) — 📝 draft · 🐢 targets feat/identity-incoming-credits-ffi · areas: rs-platform-wallet, swift-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-ready-for-review"></a>
#### Ready for Review (11)
- [dashpay/platform#8350 feat(kotlin-example-app): add screens for wallet masternodes, masternode votes and Core signing](https://github.com/dashpay/platform/pull/8350) — by @QuantumExplorer · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3abfc3061774ac924b4b240a371fd8a07976e6e4
- [dashpay/platform#8354 feat(swift-example-app): show contact payment fees and private key exchanges](https://github.com/dashpay/platform/pull/8354) — by @QuantumExplorer · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0db45365510937a5b079ec69085cab9cb4c25792
- [dashpay/platform#8362 refactor(platform-wallet): order unconfirmed sends for the replay in one place](https://github.com/dashpay/platform/pull/8362) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#8365 feat(sdk): list and acknowledge unfinished asset locks in Kotlin and React Native](https://github.com/dashpay/platform/pull/8365) — by @QuantumExplorer · areas: kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 065f394ea6fa0c345bc58839bd1a39d348e67a67
- [dashpay/platform#8367 fix(swift-sdk): let Rust decide which unconfirmed sends are replayed at start](https://github.com/dashpay/platform/pull/8367) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8368 fix(platform-wallet)!: count the user fee increase in the wallet's fee reserves](https://github.com/dashpay/platform/pull/8368) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5652a3e7dd1c67027beb0be0ea6e9c0431087ef6
- [dashpay/platform#8378 feat(sdk)!: let the C layer and the Swift SDK agree to a document action fee](https://github.com/dashpay/platform/pull/8378) — by @QuantumExplorer · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f69ab5c6d7a8667f347a56f0acbe2e9b5ad1d816
- [dashpay/platform#8382 feat(platform-wallet): store a Core payment before sending it](https://github.com/dashpay/platform/pull/8382) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8384 refactor(platform-wallet): share how the attempts of a lock-paid operation are sent and judged](https://github.com/dashpay/platform/pull/8384) — by @llbartekll · areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8386 fix(platform-wallet-storage): replay unconfirmed sends at start from the SQLite store](https://github.com/dashpay/platform/pull/8386) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8390 feat(platform-wallet): keep a shield from an asset lock as a pending operation](https://github.com/dashpay/platform/pull/8390) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="llbartekll"></a>
### @llbartekll
<a id="llbartekll-open"></a>
#### Open (9)
- [dashpay/rust-dashcore#1749 feat(dash-spv)!: end a broadcast that lost an input](https://github.com/dashpay/rust-dashcore/pull/1749) — 1 unresolved (1 CodeRabbit) · 3 days stale · ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#8362 refactor(platform-wallet): order unconfirmed sends for the replay in one place](https://github.com/dashpay/platform/pull/8362) — areas: rs-platform-wallet, rs-platform-wallet-ffi, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#8367 fix(swift-sdk): let Rust decide which unconfirmed sends are replayed at start](https://github.com/dashpay/platform/pull/8367) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8382 feat(platform-wallet): store a Core payment before sending it](https://github.com/dashpay/platform/pull/8382) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8384 refactor(platform-wallet): share how the attempts of a lock-paid operation are sent and judged](https://github.com/dashpay/platform/pull/8384) — areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8386 fix(platform-wallet-storage): replay unconfirmed sends at start from the SQLite store](https://github.com/dashpay/platform/pull/8386) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8390 feat(platform-wallet): keep a shield from an asset lock as a pending operation](https://github.com/dashpay/platform/pull/8390) — areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1748 fix(key-wallet)!: refuse a spend a locked transaction beat](https://github.com/dashpay/rust-dashcore/pull/1748) — 🔴 CI failing · areas: key-wallet, key-wallet-manager · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1756 fix(key-wallet): sweep descendants in every account](https://github.com/dashpay/rust-dashcore/pull/1756) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-needs-action"></a>
#### Needs action (1)
- [dashpay/rust-dashcore#1749 feat(dash-spv)!: end a broadcast that lost an input](https://github.com/dashpay/rust-dashcore/pull/1749) — 1 unresolved (1 CodeRabbit) · 3 days stale · ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="llbartekll-ready-for-human"></a>
#### Ready for human (2)
- [dashpay/platform#8362 refactor(platform-wallet): order unconfirmed sends for the replay in one place](https://github.com/dashpay/platform/pull/8362) — areas: rs-platform-wallet, rs-platform-wallet-ffi, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/rust-dashcore#1756 fix(key-wallet): sweep descendants in every account](https://github.com/dashpay/rust-dashcore/pull/1756) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/rust-dashcore#1749 feat(dash-spv)!: end a broadcast that lost an input](https://github.com/dashpay/rust-dashcore/pull/1749) — 1 unresolved (1 CodeRabbit) · 3 days stale · ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="llbartekll-ci-failing"></a>
#### CI Failing (1)
- [dashpay/rust-dashcore#1748 fix(key-wallet)!: refuse a spend a locked transaction beat](https://github.com/dashpay/rust-dashcore/pull/1748) — 🔴 CI failing · areas: key-wallet, key-wallet-manager · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="llbartekll-clean"></a>
#### Clean (7)
- [dashpay/platform#8362 refactor(platform-wallet): order unconfirmed sends for the replay in one place](https://github.com/dashpay/platform/pull/8362) — areas: rs-platform-wallet, rs-platform-wallet-ffi, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#8367 fix(swift-sdk): let Rust decide which unconfirmed sends are replayed at start](https://github.com/dashpay/platform/pull/8367) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8382 feat(platform-wallet): store a Core payment before sending it](https://github.com/dashpay/platform/pull/8382) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8384 refactor(platform-wallet): share how the attempts of a lock-paid operation are sent and judged](https://github.com/dashpay/platform/pull/8384) — areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8386 fix(platform-wallet-storage): replay unconfirmed sends at start from the SQLite store](https://github.com/dashpay/platform/pull/8386) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8390 feat(platform-wallet): keep a shield from an asset lock as a pending operation](https://github.com/dashpay/platform/pull/8390) — areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1756 fix(key-wallet): sweep descendants in every account](https://github.com/dashpay/rust-dashcore/pull/1756) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-ready-for-review"></a>
#### Ready for Review (5)
- [dashpay/platform#8350 feat(kotlin-example-app): add screens for wallet masternodes, masternode votes and Core signing](https://github.com/dashpay/platform/pull/8350) — by @QuantumExplorer · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3abfc3061774ac924b4b240a371fd8a07976e6e4
- [dashpay/platform#8354 feat(swift-example-app): show contact payment fees and private key exchanges](https://github.com/dashpay/platform/pull/8354) — by @QuantumExplorer · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0db45365510937a5b079ec69085cab9cb4c25792
- [dashpay/platform#8365 feat(sdk): list and acknowledge unfinished asset locks in Kotlin and React Native](https://github.com/dashpay/platform/pull/8365) — by @QuantumExplorer · areas: kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 065f394ea6fa0c345bc58839bd1a39d348e67a67
- [dashpay/platform#8368 fix(platform-wallet)!: count the user fee increase in the wallet's fee reserves](https://github.com/dashpay/platform/pull/8368) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5652a3e7dd1c67027beb0be0ea6e9c0431087ef6
- [dashpay/platform#8378 feat(sdk)!: let the C layer and the Swift SDK agree to a document action fee](https://github.com/dashpay/platform/pull/8378) — by @QuantumExplorer · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f69ab5c6d7a8667f347a56f0acbe2e9b5ad1d816

<a id="zocolini"></a>
### @ZocoLini
<a id="zocolini-open"></a>
#### Open (7)
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — areas: key-wallet · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1702 fix(key-wallet): refuse an account another account already watches](https://github.com/dashpay/rust-dashcore/pull/1702) — ⚠ merge conflict · 📝 draft · areas: key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1706 fix(dash-spv): expire block announcements during initial sync](https://github.com/dashpay/rust-dashcore/pull/1706) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="zocolini-needs-action"></a>
#### Needs action (4)
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/rust-dashcore#1706 fix(dash-spv): expire block announcements during initial sync](https://github.com/dashpay/rust-dashcore/pull/1706) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="zocolini-changes-requested"></a>
#### Changes Requested (4)
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/rust-dashcore#1706 fix(dash-spv): expire block announcements during initial sync](https://github.com/dashpay/rust-dashcore/pull/1706) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="zocolini-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1702 fix(key-wallet): refuse an account another account already watches](https://github.com/dashpay/rust-dashcore/pull/1702) — ⚠ merge conflict · 📝 draft · areas: key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="zocolini-clean"></a>
#### Clean (2)
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — areas: key-wallet · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="zocolini-ready-for-review"></a>
#### Ready for Review (11)
- [dashpay/platform#8362 refactor(platform-wallet): order unconfirmed sends for the replay in one place](https://github.com/dashpay/platform/pull/8362) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#8367 fix(swift-sdk): let Rust decide which unconfirmed sends are replayed at start](https://github.com/dashpay/platform/pull/8367) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8368 fix(platform-wallet)!: count the user fee increase in the wallet's fee reserves](https://github.com/dashpay/platform/pull/8368) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5652a3e7dd1c67027beb0be0ea6e9c0431087ef6
- [dashpay/platform#8378 feat(sdk)!: let the C layer and the Swift SDK agree to a document action fee](https://github.com/dashpay/platform/pull/8378) — by @QuantumExplorer · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f69ab5c6d7a8667f347a56f0acbe2e9b5ad1d816
- [dashpay/platform#8382 feat(platform-wallet): store a Core payment before sending it](https://github.com/dashpay/platform/pull/8382) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8384 refactor(platform-wallet): share how the attempts of a lock-paid operation are sent and judged](https://github.com/dashpay/platform/pull/8384) — by @llbartekll · areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8386 fix(platform-wallet-storage): replay unconfirmed sends at start from the SQLite store](https://github.com/dashpay/platform/pull/8386) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8390 feat(platform-wallet): keep a shield from an asset lock as a pending operation](https://github.com/dashpay/platform/pull/8390) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1756 fix(key-wallet): sweep descendants in every account](https://github.com/dashpay/rust-dashcore/pull/1756) — by @llbartekll · areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1769 feat(key-wallet)!: give wallet backups a version](https://github.com/dashpay/rust-dashcore/pull/1769) — by @PastaPastaPasta · areas: key-wallet, key-wallet-manager, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1774 fix(key-wallet): limit the search of \`OptimalConsolidation\`](https://github.com/dashpay/rust-dashcore/pull/1774) — by @PastaPastaPasta · areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="xdustinface"></a>
### @xdustinface
<a id="xdustinface-open"></a>
#### Open (13)
- [dashpay/rust-dashcore#1375 fix(dash-spv): rank a stalled peer last when routing](https://github.com/dashpay/rust-dashcore/pull/1375) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1586 fix(dash-spv): keep parked InstantSend locks on disconnect](https://github.com/dashpay/rust-dashcore/pull/1586) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1588 fix(dash-spv)!: stop header segments at their target](https://github.com/dashpay/rust-dashcore/pull/1588) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1594 fix(dash-spv)!: request InstantSend locks through the broker](https://github.com/dashpay/rust-dashcore/pull/1594) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1600 fix(key-wallet)!: refuse caller outputs on an asset lock](https://github.com/dashpay/rust-dashcore/pull/1600) — ⚠ merge conflict · 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1602 fix(dash-spv)!: match new scripts against recent committed filters](https://github.com/dashpay/rust-dashcore/pull/1602) — 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet, key-wallet-manager
- [dashpay/rust-dashcore#1643 fix(rpc-json)!: read the masternode address Core 24 hides](https://github.com/dashpay/rust-dashcore/pull/1643) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1644 test: run the dashd tests on Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1644) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — ✋ changes requested · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 83788142b2b8012ac6ee82b049b22e8ff935f9e9
- [dashpay/rust-dashcore#1765 fix(dash-spv): keep the storage after a failed header read](https://github.com/dashpay/rust-dashcore/pull/1765) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1776 fix(dash-spv): keep an announced block until it is requested](https://github.com/dashpay/rust-dashcore/pull/1776) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="xdustinface-needs-action"></a>
#### Needs action (2)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — ✋ changes requested · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 83788142b2b8012ac6ee82b049b22e8ff935f9e9

<a id="xdustinface-changes-requested"></a>
#### Changes Requested (2)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — ✋ changes requested · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 83788142b2b8012ac6ee82b049b22e8ff935f9e9

<a id="xdustinface-draft"></a>
#### Draft (10)
- [dashpay/rust-dashcore#1375 fix(dash-spv): rank a stalled peer last when routing](https://github.com/dashpay/rust-dashcore/pull/1375) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1586 fix(dash-spv): keep parked InstantSend locks on disconnect](https://github.com/dashpay/rust-dashcore/pull/1586) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1588 fix(dash-spv)!: stop header segments at their target](https://github.com/dashpay/rust-dashcore/pull/1588) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1594 fix(dash-spv)!: request InstantSend locks through the broker](https://github.com/dashpay/rust-dashcore/pull/1594) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1600 fix(key-wallet)!: refuse caller outputs on an asset lock](https://github.com/dashpay/rust-dashcore/pull/1600) — ⚠ merge conflict · 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1602 fix(dash-spv)!: match new scripts against recent committed filters](https://github.com/dashpay/rust-dashcore/pull/1602) — 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1643 fix(rpc-json)!: read the masternode address Core 24 hides](https://github.com/dashpay/rust-dashcore/pull/1643) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1644 test: run the dashd tests on Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1644) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1765 fix(dash-spv): keep the storage after a failed header read](https://github.com/dashpay/rust-dashcore/pull/1765) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1776 fix(dash-spv): keep an announced block until it is requested](https://github.com/dashpay/rust-dashcore/pull/1776) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="xdustinface-stale"></a>
#### Stale (1)
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet, key-wallet-manager

<a id="xdustinface-ready-for-review"></a>
#### Ready for Review (5)
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — by @ZocoLini · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — by @ZocoLini · areas: key-wallet · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1756 fix(key-wallet): sweep descendants in every account](https://github.com/dashpay/rust-dashcore/pull/1756) — by @llbartekll · areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1769 feat(key-wallet)!: give wallet backups a version](https://github.com/dashpay/rust-dashcore/pull/1769) — by @PastaPastaPasta · areas: key-wallet, key-wallet-manager, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1774 fix(key-wallet): limit the search of \`OptimalConsolidation\`](https://github.com/dashpay/rust-dashcore/pull/1774) — by @PastaPastaPasta · areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="kwvg"></a>
### @kwvg
<a id="kwvg-open"></a>
#### Open (2)
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: split \`platform\` crypto, del. Core PQ types](https://github.com/dashpay/rust-dashcore/pull/1681) — ⚠ merge conflict · ✋ changes requested · areas: key-wallet, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/tenderdash#1754 build(deps)!: replace BLS12-381 implementation from \`dashpay/bls-signatures\` with \`dash-pkc\` from \`dashpay/base-sdk\`](https://github.com/dashpay/tenderdash/pull/1754) — ⏸ deferred · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed da9442e63680a3ac01fc20f42f3624b45697a321

<a id="kwvg-needs-action"></a>
#### Needs action (1)
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: split \`platform\` crypto, del. Core PQ types](https://github.com/dashpay/rust-dashcore/pull/1681) — ⚠ merge conflict · ✋ changes requested · areas: key-wallet, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`

<a id="kwvg-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: split \`platform\` crypto, del. Core PQ types](https://github.com/dashpay/rust-dashcore/pull/1681) — ⚠ merge conflict · ✋ changes requested · areas: key-wallet, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`

<a id="kwvg-deferred"></a>
#### Deferred (1)
- [dashpay/tenderdash#1754 build(deps)!: replace BLS12-381 implementation from \`dashpay/bls-signatures\` with \`dash-pkc\` from \`dashpay/base-sdk\`](https://github.com/dashpay/tenderdash/pull/1754) — ⏸ deferred · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed da9442e63680a3ac01fc20f42f3624b45697a321

<a id="hashengineering"></a>
### @HashEngineering
<a id="hashengineering-open"></a>
#### Open (1)
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: kotlin-sdk

<a id="hashengineering-stale"></a>
#### Stale (1)
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: kotlin-sdk

<a id="hashengineering-ready-for-review"></a>
#### Ready for Review (12)
- [dashpay/platform#8350 feat(kotlin-example-app): add screens for wallet masternodes, masternode votes and Core signing](https://github.com/dashpay/platform/pull/8350) — by @QuantumExplorer · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3abfc3061774ac924b4b240a371fd8a07976e6e4
- [dashpay/platform#8354 feat(swift-example-app): show contact payment fees and private key exchanges](https://github.com/dashpay/platform/pull/8354) — by @QuantumExplorer · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0db45365510937a5b079ec69085cab9cb4c25792
- [dashpay/platform#8357 fix(kotlin-sdk): return a completed payment's result to a cancelled caller](https://github.com/dashpay/platform/pull/8357) — by @QuantumExplorer · areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 2e4040c56c7b4ea5a0208a0d4ad028453a57e80b
- [dashpay/platform#8362 refactor(platform-wallet): order unconfirmed sends for the replay in one place](https://github.com/dashpay/platform/pull/8362) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#8365 feat(sdk): list and acknowledge unfinished asset locks in Kotlin and React Native](https://github.com/dashpay/platform/pull/8365) — by @QuantumExplorer · areas: kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 065f394ea6fa0c345bc58839bd1a39d348e67a67
- [dashpay/platform#8367 fix(swift-sdk): let Rust decide which unconfirmed sends are replayed at start](https://github.com/dashpay/platform/pull/8367) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8368 fix(platform-wallet)!: count the user fee increase in the wallet's fee reserves](https://github.com/dashpay/platform/pull/8368) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5652a3e7dd1c67027beb0be0ea6e9c0431087ef6
- [dashpay/platform#8378 feat(sdk)!: let the C layer and the Swift SDK agree to a document action fee](https://github.com/dashpay/platform/pull/8378) — by @QuantumExplorer · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f69ab5c6d7a8667f347a56f0acbe2e9b5ad1d816
- [dashpay/platform#8382 feat(platform-wallet): store a Core payment before sending it](https://github.com/dashpay/platform/pull/8382) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8384 refactor(platform-wallet): share how the attempts of a lock-paid operation are sent and judged](https://github.com/dashpay/platform/pull/8384) — by @llbartekll · areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8386 fix(platform-wallet-storage): replay unconfirmed sends at start from the SQLite store](https://github.com/dashpay/platform/pull/8386) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8390 feat(platform-wallet): keep a shield from an asset lock as a pending operation](https://github.com/dashpay/platform/pull/8390) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="shumkov"></a>
### @shumkov
<a id="shumkov-open"></a>
#### Open (8)
- [dashpay/dash-evo-tool#1361 refactor: spawn backend requests as Send futures](https://github.com/dashpay/dash-evo-tool/pull/1361) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — ✋ changes requested · 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#8096 fix(platform-version)!: keep PV16 multi-item batches disabled at cap 1](https://github.com/dashpay/platform/pull/8096) — ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1735 fix(dash-spv)!: replay short rotation quarters](https://github.com/dashpay/rust-dashcore/pull/1735) — 📝 draft · areas: dash-spv, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-draft"></a>
#### Draft (5)
- [dashpay/dash-evo-tool#1361 refactor: spawn backend requests as Send futures](https://github.com/dashpay/dash-evo-tool/pull/1361) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#8096 fix(platform-version)!: keep PV16 multi-item batches disabled at cap 1](https://github.com/dashpay/platform/pull/8096) — ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1735 fix(dash-spv)!: replay short rotation quarters](https://github.com/dashpay/rust-dashcore/pull/1735) — 📝 draft · areas: dash-spv, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-stale"></a>
#### Stale (3)
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — ✋ changes requested · 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback

<a id="shumkov-ready-for-review"></a>
#### Ready for Review (12)
- [dashpay/platform#8350 feat(kotlin-example-app): add screens for wallet masternodes, masternode votes and Core signing](https://github.com/dashpay/platform/pull/8350) — by @QuantumExplorer · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3abfc3061774ac924b4b240a371fd8a07976e6e4
- [dashpay/platform#8354 feat(swift-example-app): show contact payment fees and private key exchanges](https://github.com/dashpay/platform/pull/8354) — by @QuantumExplorer · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0db45365510937a5b079ec69085cab9cb4c25792
- [dashpay/platform#8360 fix(dashmate): let a node check a refused transaction again when it is resent](https://github.com/dashpay/platform/pull/8360) — by @QuantumExplorer · areas: rust-sdk, dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed d86a647ab0c886c532c7ae35c2ff7461ef195013
- [dashpay/platform#8362 refactor(platform-wallet): order unconfirmed sends for the replay in one place](https://github.com/dashpay/platform/pull/8362) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#8365 feat(sdk): list and acknowledge unfinished asset locks in Kotlin and React Native](https://github.com/dashpay/platform/pull/8365) — by @QuantumExplorer · areas: kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 065f394ea6fa0c345bc58839bd1a39d348e67a67
- [dashpay/platform#8367 fix(swift-sdk): let Rust decide which unconfirmed sends are replayed at start](https://github.com/dashpay/platform/pull/8367) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8368 fix(platform-wallet)!: count the user fee increase in the wallet's fee reserves](https://github.com/dashpay/platform/pull/8368) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5652a3e7dd1c67027beb0be0ea6e9c0431087ef6
- [dashpay/platform#8377 fix(wasm-sdk)!: answer undefined for every lookup that finds nothing](https://github.com/dashpay/platform/pull/8377) — by @QuantumExplorer · areas: js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a79edab6d50e8d0cd74a40dee337d0a13a4f565f
- [dashpay/platform#8378 feat(sdk)!: let the C layer and the Swift SDK agree to a document action fee](https://github.com/dashpay/platform/pull/8378) — by @QuantumExplorer · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f69ab5c6d7a8667f347a56f0acbe2e9b5ad1d816
- [dashpay/platform#8382 feat(platform-wallet): store a Core payment before sending it](https://github.com/dashpay/platform/pull/8382) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#8386 fix(platform-wallet-storage): replay unconfirmed sends at start from the SQLite store](https://github.com/dashpay/platform/pull/8386) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="ktechmidas"></a>
### @ktechmidas
<a id="ktechmidas-ready-for-review"></a>
#### Ready for Review (2)
- [dashpay/platform#8360 fix(dashmate): let a node check a refused transaction again when it is resent](https://github.com/dashpay/platform/pull/8360) — by @QuantumExplorer · areas: rust-sdk, dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed d86a647ab0c886c532c7ae35c2ff7461ef195013
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="bfoss765"></a>
### @bfoss765
<a id="bfoss765-open"></a>
#### Open (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 123 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 123 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 123 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 123 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="bfoss765-draft"></a>
#### Draft (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 123 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 123 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 123 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 123 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="dcg-claude"></a>
### @DCG-Claude
<a id="dcg-claude-open"></a>
#### Open (1)
- [dashpay/platform#4938 docs(platform): distinguish current-state proofs, stored receipts and execution result text](https://github.com/dashpay/platform/pull/4938) — 📝 draft · 🐢 targets v6.0-dev · areas: dpp, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="dcg-claude-stale"></a>
#### Stale (1)
- [dashpay/platform#4938 docs(platform): distinguish current-state proofs, stored receipts and execution result text](https://github.com/dashpay/platform/pull/4938) — 📝 draft · 🐢 targets v6.0-dev · areas: dpp, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

## Methodology
Generated nightly by [pr-hygiene](https://github.com/dashpay/stale_prs_are_bad). A thread counts as "unresolved" when it is open, not outdated, has a comment from someone other than the PR author, and the most recent comment is from a reviewer. **Dirty** = at least one such thread. **Unresolved Comments** = at least one such thread. **Changes Requested** = no unresolved threads but a reviewer's most recent review is CHANGES_REQUESTED (still blocking until someone re-approves or dismisses). **Deferred** = carries a configured deferred label (e.g. `postponed`) — visible but not counted toward unresolved-comment counts. **Stale** = targets a non-default branch OR hasn't been touched in the configured threshold (default 120 days, but clean PRs are never reclassified as stale). **Draft** = the PR is still marked draft on GitHub. **CI failing** = no unresolved comments, no changes-requested, but the latest commit's status check is failing. **Clean** = open, not draft, not deferred, not stale, no unresolved comments, no changes-requested, CI green. **Needs action** further requires changes-requested, merge conflict, or that the reviewer commented more recently than the author last pushed. **Ready for human** counts a person's own PRs that the shared review engine marks `ready-for-human` or `ready-to-merge`; each PR bullet shows the engine's state as `Policy:` with its blockers. **Ready for Review** counts clean PRs (authored by someone else) where this person owes a review: the union of the shared policy's routing (owners and reviewers of every area the changed files fall into, or the repository fallback for files no area claims) and GitHub's explicit review requests. The author is never routed to their own PR, and anyone who has already submitted any review is excluded — their job is done. `⚠ ownership unresolved` marks areas whose roster the policy still lists as open. Configurable via [`https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml`](https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml)—edit defaults there; ownership lives in `policies/`.
