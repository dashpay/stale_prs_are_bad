---
---
# PR Hygiene Report
*Last updated: 2026-12-29 14:02 UTC · commit 4ee32fd*

## Summary
- Open PRs: **157** (26 clean · 13 CI failing · 6 changes requested · 24 unresolved comments · 5 deferred · 33 draft · 50 stale)
- PRs needing author action: **33**
- Total unresolved comments: **161**
- dashpay/platform: **66** open (14 clean · 4 CI failing · 3 changes requested · 4 unresolved comments · 3 deferred · 7 draft · 31 stale) · engine: 15 draft · 5 ready-for-human · 1 ready-to-merge · 10 waiting-author · 1 waiting-bots · 2 waiting-build · 14 waiting-self-review · 18 no verdict
- dashpay/rust-dashcore: **40** open (3 clean · 9 CI failing · 3 changes requested · 6 unresolved comments · 0 deferred · 16 draft · 3 stale) · engine: 16 draft · 1 ready-for-human · 16 waiting-author · 3 waiting-bots · 1 waiting-self-review · 3 no verdict
- dashpay/tenderdash: **14** open (2 clean · 0 CI failing · 0 changes requested · 4 unresolved comments · 1 deferred · 4 draft · 3 stale) · engine: 6 draft · 1 ready-for-human · 1 ready-to-merge · 3 waiting-author · 2 waiting-self-review · 1 no verdict
- dashpay/grovedb: **16** open (6 clean · 0 CI failing · 0 changes requested · 1 unresolved comments · 0 deferred · 2 draft · 7 stale) · engine: 1 draft · 5 ready-for-human · 1 too-many-open-prs · 1 waiting-self-review · 8 no verdict
- dashpay/dash-evo-tool: **21** open (1 clean · 0 CI failing · 0 changes requested · 9 unresolved comments · 1 deferred · 4 draft · 6 stale) · engine: 4 draft · 9 waiting-author · 2 waiting-self-review · 6 no verdict

## Scoreboard
_Sort: unresolved-comments desc → needs-action desc → ready-for-review desc. Click any number to jump to the specific PRs it covers._

| Author | Open | Clean | CI failing | Unresolved Comments | Changes Requested | Deferred | Draft | Stale | Needs action | Ready for human | Total Unresolved Comments | Ready for Review | Δ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [@Claudius-Maginificent](#claudius-maginificent) | [26](#claudius-maginificent-open) | [1](#claudius-maginificent-clean) | — | [10](#claudius-maginificent-unresolved-comments) | — | [1](#claudius-maginificent-deferred) | [7](#claudius-maginificent-draft) | [7](#claudius-maginificent-stale) | [10](#claudius-maginificent-needs-action) | [1](#claudius-maginificent-ready-for-human) | [49](#claudius-maginificent-unresolved-comments) | — | ↓ 8 |
| [@QuantumExplorer](#quantumexplorer) | [28](#quantumexplorer-open) | [5](#quantumexplorer-clean) | [2](#quantumexplorer-ci-failing) | [3](#quantumexplorer-unresolved-comments) | — | — | [1](#quantumexplorer-draft) | [17](#quantumexplorer-stale) | [4](#quantumexplorer-needs-action) | — | [72](#quantumexplorer-unresolved-comments) | [12](#quantumexplorer-ready-for-review) | ↑ 2 |
| [@PastaPastaPasta](#pastapastapasta) | [34](#pastapastapasta-open) | [11](#pastapastapasta-clean) | [1](#pastapastapasta-ci-failing) | [3](#pastapastapasta-unresolved-comments) | [1](#pastapastapasta-changes-requested) | — | [6](#pastapastapasta-draft) | [12](#pastapastapasta-stale) | [4](#pastapastapasta-needs-action) | [11](#pastapastapasta-ready-for-human) | [13](#pastapastapasta-unresolved-comments) | — | ↑ 1 |
| [@lklimek](#lklimek) | [11](#lklimek-open) | — | [1](#lklimek-ci-failing) | [2](#lklimek-unresolved-comments) | [1](#lklimek-changes-requested) | [3](#lklimek-deferred) | [2](#lklimek-draft) | [2](#lklimek-stale) | [4](#lklimek-needs-action) | — | [5](#lklimek-unresolved-comments) | [6](#lklimek-ready-for-review) | ↓ 1 |
| [@llbartekll](#llbartekll) | [7](#llbartekll-open) | [5](#llbartekll-clean) | — | [2](#llbartekll-unresolved-comments) | — | — | — | — | [3](#llbartekll-needs-action) | [1](#llbartekll-ready-for-human) | [6](#llbartekll-unresolved-comments) | [3](#llbartekll-ready-for-review) | — |
| [@ZocoLini](#zocolini) | [11](#zocolini-open) | [1](#zocolini-clean) | [7](#zocolini-ci-failing) | [2](#zocolini-unresolved-comments) | — | — | [1](#zocolini-draft) | — | [2](#zocolini-needs-action) | — | [3](#zocolini-unresolved-comments) | [10](#zocolini-ready-for-review) | ↓ 4 |
| [@romchornyi](#romchornyi) | [5](#romchornyi-open) | — | — | [1](#romchornyi-unresolved-comments) | — | — | [1](#romchornyi-draft) | [3](#romchornyi-stale) | [1](#romchornyi-needs-action) | — | [4](#romchornyi-unresolved-comments) | [8](#romchornyi-ready-for-review) | ↓ 5 |
| [@shumkov](#shumkov) | [14](#shumkov-open) | [3](#shumkov-clean) | [1](#shumkov-ci-failing) | [1](#shumkov-unresolved-comments) | — | — | [4](#shumkov-draft) | [5](#shumkov-stale) | [1](#shumkov-needs-action) | [1](#shumkov-ready-for-human) | [2](#shumkov-unresolved-comments) | [7](#shumkov-ready-for-review) | ↑ 1 |
| [@xdustinface](#xdustinface) | [12](#xdustinface-open) | — | — | — | [2](#xdustinface-changes-requested) | — | [9](#xdustinface-draft) | [1](#xdustinface-stale) | [2](#xdustinface-needs-action) | — | — | [3](#xdustinface-ready-for-review) | ↑ 1 |
| [@ktechmidas](#ktechmidas) | [1](#ktechmidas-open) | — | — | — | [1](#ktechmidas-changes-requested) | — | — | — | [1](#ktechmidas-needs-action) | — | — | [2](#ktechmidas-ready-for-review) | — |
| [@DCG-Claude](#dcg-claude) | [3](#dcg-claude-open) | — | — | — | [1](#dcg-claude-changes-requested) | — | — | [2](#dcg-claude-stale) | [1](#dcg-claude-needs-action) | — | — | — | — |
| [@HashEngineering](#hashengineering) | [1](#hashengineering-open) | — | — | — | — | — | — | [1](#hashengineering-stale) | — | — | — | [9](#hashengineering-ready-for-review) | ↓ 1 |
| [@bfoss765](#bfoss765) | [2](#bfoss765-open) | — | — | — | — | — | [2](#bfoss765-draft) | — | — | — | [7](#bfoss765-unresolved-comments) | — | — |
| [@kwvg](#kwvg) | [2](#kwvg-open) | — | [1](#kwvg-ci-failing) | — | — | [1](#kwvg-deferred) | — | — | — | — | — | — | — |

## Per-author detail

<a id="claudius-maginificent"></a>
### @Claudius-Maginificent
<a id="claudius-maginificent-open"></a>
#### Open (26)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 39 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 39 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 19 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 19 days old
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 6 unresolved (6 bot) · 8 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
  - Top thread: "🟡 Suggestion: The two-wallet regression test passes if the managing wallet is prompted twice and the older wallet is ski…" — 8 days old
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 41 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 41 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 8 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 8 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 4 unresolved (3 CodeRabbit, 1 bot) · 7 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 18 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 18 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 11 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 41 days stale · ✋ changes requested · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 41 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 21 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 21 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 17 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 17 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 8 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 8 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1353 fix(wallet): spend only final coins and top up other wallets' identities](https://github.com/dashpay/dash-evo-tool/pull/1353) — 1 unresolved (1 bot) · 8 days stale · 🐢 targets chore/bump-platform-e6456e49 · areas: fallback
  - Top thread: "🟡 Suggestion: A rejected broadcast can be treated as saved funding when the lock list is unreadable**" — 8 days old
- [dashpay/dash-evo-tool#1359 ci(release): add swap and a memory report to the arm64 release build](https://github.com/dashpay/dash-evo-tool/pull/1359) — 1 unresolved (1 CodeRabbit) · 7 days stale · areas: github · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1673 docs(spec): draft prunable signatures for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 1 unresolved (1 bot) · 7 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The draft status still presents the merged trust anchor as unimplemented**" — 7 days old
  - Blocker: Author response is required after the latest human objection
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/dash-evo-tool#1360 chore!: remove Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1360) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5384 fix(platform-wallet)!: persist chain truncations so a stored wallet follows a reorg](https://github.com/dashpay/platform/pull/5384) — ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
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
#### Needs action (10)
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 41 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 41 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 8 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 8 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 4 unresolved (3 CodeRabbit, 1 bot) · 7 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 18 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 18 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 11 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 21 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 21 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 17 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 17 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 8 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 8 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1359 ci(release): add swap and a memory report to the arm64 release build](https://github.com/dashpay/dash-evo-tool/pull/1359) — 1 unresolved (1 CodeRabbit) · 7 days stale · areas: github · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1673 docs(spec): draft prunable signatures for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 1 unresolved (1 bot) · 7 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The draft status still presents the merged trust anchor as unimplemented**" — 7 days old
  - Blocker: Author response is required after the latest human objection

<a id="claudius-maginificent-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-unresolved-comments"></a>
#### Unresolved Comments (10)
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 41 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 41 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 8 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 8 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 4 unresolved (3 CodeRabbit, 1 bot) · 7 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 18 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 18 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 11 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 21 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 21 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 17 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 17 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 8 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 8 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1359 ci(release): add swap and a memory report to the arm64 release build](https://github.com/dashpay/dash-evo-tool/pull/1359) — 1 unresolved (1 CodeRabbit) · 7 days stale · areas: github · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1673 docs(spec): draft prunable signatures for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 1 unresolved (1 bot) · 7 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The draft status still presents the merged trust anchor as unimplemented**" — 7 days old
  - Blocker: Author response is required after the latest human objection

<a id="claudius-maginificent-deferred"></a>
#### Deferred (1)
- [dashpay/platform#5384 fix(platform-wallet)!: persist chain truncations so a stored wallet follows a reorg](https://github.com/dashpay/platform/pull/5384) — ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="claudius-maginificent-draft"></a>
#### Draft (7)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 39 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 39 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 41 days stale · ✋ changes requested · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 41 days old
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
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 19 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 19 days old
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 6 unresolved (6 bot) · 8 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
  - Top thread: "🟡 Suggestion: The two-wallet regression test passes if the managing wallet is prompted twice and the older wallet is ski…" — 8 days old
- [dashpay/dash-evo-tool#1353 fix(wallet): spend only final coins and top up other wallets' identities](https://github.com/dashpay/dash-evo-tool/pull/1353) — 1 unresolved (1 bot) · 8 days stale · 🐢 targets chore/bump-platform-e6456e49 · areas: fallback
  - Top thread: "🟡 Suggestion: A rejected broadcast can be treated as saved funding when the lock list is unreadable**" — 8 days old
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
#### Open (28)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 27 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 27 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 56 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 56 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 56 days stale · ⚠ merge conflict · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 56 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 55 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 55 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 24 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 24 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/platform#8072 fix(swift-sdk): keep the stored wallet in step with a chain fork](https://github.com/dashpay/platform/pull/8072) — 8 unresolved (8 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet-ffi, swift-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Concurrent removed-transaction reports can race on Rust-owned callback state**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 31 days stale · ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 31 days old
- [dashpay/platform#8070 feat(drive-abci): pay fee share holders from the owner pot, behind the inactive selector](https://github.com/dashpay/platform/pull/8070) — 6 unresolved (6 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets feat/fee-shares-holdings · areas: rs-drive, rs-drive-abci, dpp, rust-sdk, fallback
  - Top thread: "🟡 Suggestion: An ordinary claim and a removed holding are distinguished by two different layers of None**" — 0 days old
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 53 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 53 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 23 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 23 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 23 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 23 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 23 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 23 days old
- [dashpay/grovedb#1137 docs(book): bind the note detection tag to the note's rho](https://github.com/dashpay/grovedb/pull/1137) — 1 unresolved (1 bot) · 1 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The copied-tag rule incorrectly implies that only address holders can create matching tags**" — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 40d2c56fdca1ba727aad22773d6e0b4870ee1e70
- [dashpay/platform#8073 feat(sdk): query the holders of a contract's fee shares, with proofs](https://github.com/dashpay/platform/pull/8073) — 1 unresolved (1 bot) · 0 days stale · 🐢 targets feat/fee-shares-claim · areas: rs-drive, rs-drive-abci, rust-sdk, js-wasm-sdk, rust-dapi, fallback
  - Top thread: "🟡 Suggestion: \`owed\` prices a holding with no \`paid_out\` instead of rejecting the invalid state**" — 0 days old
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#7884 feat(swift-example-app): pay a contact at the private address its request carries](https://github.com/dashpay/platform/pull/7884) — 🔴 CI failing · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c18581f0903f008f0f5b24a4370324321c944232
- [dashpay/platform#7994 feat(react-native-sdk): list and use the private payments an identity received](https://github.com/dashpay/platform/pull/7994) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c4be1d5c8b22889fa4197af06eb659d1f4e3bbfc
- [dashpay/platform#7999 feat(swift-example-app): show and use what an identity was paid privately](https://github.com/dashpay/platform/pull/7999) — 🐢 targets feat/swift-pay-contact-private-address · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 6fa2fd867b7129cbed3daa0a7724b3c8adfa5213
- [dashpay/platform#8057 feat(dpp): declare fee shares in the contract config behind an inactive selector](https://github.com/dashpay/platform/pull/8057) — 🔴 CI failing · areas: dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f173f593f3a76f8d6cdf6b48fea5b8155e7deff5
- [dashpay/platform#8065 feat(drive): store fee share holdings when a contract declares them, behind the inactive selector](https://github.com/dashpay/platform/pull/8065) — 🔴 CI failing · 🐢 targets feat/fee-shares-declaration · areas: rs-drive, rs-drive-abci, dpp, fallback
- [dashpay/platform#8069 feat(platform)!: return the state around the block of a paid refusal](https://github.com/dashpay/platform/pull/8069) — areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 90730b53388ebf786fd169ac98981c7354fa888d
- [dashpay/platform#8071 fix(kotlin-example-app): claim no more about private payments than one read of the wallet says](https://github.com/dashpay/platform/pull/8071) — areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b3e9acf792a08d48fd6610e90a398088c26bb12f
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-needs-action"></a>
#### Needs action (4)
- [dashpay/platform#8072 fix(swift-sdk): keep the stored wallet in step with a chain fork](https://github.com/dashpay/platform/pull/8072) — 8 unresolved (8 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet-ffi, swift-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Concurrent removed-transaction reports can race on Rust-owned callback state**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 53 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 53 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/grovedb#1137 docs(book): bind the note detection tag to the note's rho](https://github.com/dashpay/grovedb/pull/1137) — 1 unresolved (1 bot) · 1 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The copied-tag rule incorrectly implies that only address holders can create matching tags**" — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 40d2c56fdca1ba727aad22773d6e0b4870ee1e70
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-unresolved-comments"></a>
#### Unresolved Comments (3)
- [dashpay/platform#8072 fix(swift-sdk): keep the stored wallet in step with a chain fork](https://github.com/dashpay/platform/pull/8072) — 8 unresolved (8 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet-ffi, swift-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Concurrent removed-transaction reports can race on Rust-owned callback state**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 53 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 53 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/grovedb#1137 docs(book): bind the note detection tag to the note's rho](https://github.com/dashpay/grovedb/pull/1137) — 1 unresolved (1 bot) · 1 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The copied-tag rule incorrectly implies that only address holders can create matching tags**" — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 40d2c56fdca1ba727aad22773d6e0b4870ee1e70

<a id="quantumexplorer-ci-failing"></a>
#### CI Failing (2)
- [dashpay/platform#7884 feat(swift-example-app): pay a contact at the private address its request carries](https://github.com/dashpay/platform/pull/7884) — 🔴 CI failing · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c18581f0903f008f0f5b24a4370324321c944232
- [dashpay/platform#8057 feat(dpp): declare fee shares in the contract config behind an inactive selector](https://github.com/dashpay/platform/pull/8057) — 🔴 CI failing · areas: dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f173f593f3a76f8d6cdf6b48fea5b8155e7deff5

<a id="quantumexplorer-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="quantumexplorer-stale"></a>
#### Stale (17)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 27 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 27 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 56 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 56 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 56 days stale · ⚠ merge conflict · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 56 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 55 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 55 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 24 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 24 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 31 days stale · ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 31 days old
- [dashpay/platform#8070 feat(drive-abci): pay fee share holders from the owner pot, behind the inactive selector](https://github.com/dashpay/platform/pull/8070) — 6 unresolved (6 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets feat/fee-shares-holdings · areas: rs-drive, rs-drive-abci, dpp, rust-sdk, fallback
  - Top thread: "🟡 Suggestion: An ordinary claim and a removed holding are distinguished by two different layers of None**" — 0 days old
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 23 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 23 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 23 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 23 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 23 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 23 days old
- [dashpay/platform#8073 feat(sdk): query the holders of a contract's fee shares, with proofs](https://github.com/dashpay/platform/pull/8073) — 1 unresolved (1 bot) · 0 days stale · 🐢 targets feat/fee-shares-claim · areas: rs-drive, rs-drive-abci, rust-sdk, js-wasm-sdk, rust-dapi, fallback
  - Top thread: "🟡 Suggestion: \`owed\` prices a holding with no \`paid_out\` instead of rejecting the invalid state**" — 0 days old
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#7999 feat(swift-example-app): show and use what an identity was paid privately](https://github.com/dashpay/platform/pull/7999) — 🐢 targets feat/swift-pay-contact-private-address · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 6fa2fd867b7129cbed3daa0a7724b3c8adfa5213
- [dashpay/platform#8065 feat(drive): store fee share holdings when a contract declares them, behind the inactive selector](https://github.com/dashpay/platform/pull/8065) — 🔴 CI failing · 🐢 targets feat/fee-shares-declaration · areas: rs-drive, rs-drive-abci, dpp, fallback

<a id="quantumexplorer-clean"></a>
#### Clean (5)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#7994 feat(react-native-sdk): list and use the private payments an identity received](https://github.com/dashpay/platform/pull/7994) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c4be1d5c8b22889fa4197af06eb659d1f4e3bbfc
- [dashpay/platform#8069 feat(platform)!: return the state around the block of a paid refusal](https://github.com/dashpay/platform/pull/8069) — areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 90730b53388ebf786fd169ac98981c7354fa888d
- [dashpay/platform#8071 fix(kotlin-example-app): claim no more about private payments than one read of the wallet says](https://github.com/dashpay/platform/pull/8071) — areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b3e9acf792a08d48fd6610e90a398088c26bb12f
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-ready-for-review"></a>
#### Ready for Review (12)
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
- [dashpay/platform#7977 fix(platform-wallet)!: report masternode locator freshness errors](https://github.com/dashpay/platform/pull/7977) — by @shumkov · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/platform#7978 fix: read SPV readiness and the quorum key from one client](https://github.com/dashpay/platform/pull/7978) — by @shumkov · areas: rs-platform-wallet, rust-sdk, fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#8007 fix(sdk): return a failed CheckTx at once instead of waiting for a result](https://github.com/dashpay/platform/pull/8007) — by @shumkov · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 42fc4558b75e576758e42fde2fc811ae13d43568
- [dashpay/platform#8032 feat(platform-wallet)!: keep a credit transfer between identities as a pending operation](https://github.com/dashpay/platform/pull/8032) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#8045 fix(sdk): pay 100 duffs/byte on legacy JS SDK Core transactions](https://github.com/dashpay/platform/pull/8045) — by @PastaPastaPasta · areas: js-wasm-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8052 fix(drive)!: let replaces succeed when indexes share expiring windows](https://github.com/dashpay/platform/pull/8052) — by @PastaPastaPasta · areas: rs-drive, rs-drive-abci, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta"></a>
### @PastaPastaPasta
<a id="pastapastapasta-open"></a>
#### Open (34)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state](https://github.com/dashpay/platform/pull/4648) — 4 unresolved (4 bot) · 85 days stale · ✋ changes requested · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 85 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 6 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 6 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1779 ci: run only the bottom and the top of a stack](https://github.com/dashpay/tenderdash/pull/1779) — 2 unresolved (2 bot) · 5 days stale · 🐢 targets ci/tiered-checks · areas: github, fallback
  - Top thread: "✅ **Resolved** at \`12a40ce3\`; see the replies below." — 5 days old
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 31 days stale · 📝 draft · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 31 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 30 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 30 days old
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — 1 unresolved (1 CodeRabbit) · 5 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 5 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1750 fix(dash-spv): leave no gap when headers are stored below the lowest](https://github.com/dashpay/rust-dashcore/pull/1750) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: dash-spv · Policy: waiting-bots
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: manki-review has not reported for the current head; post \`/manki review\` to start it
  - Blocker: coderabbitai left review threads unresolved; resolve them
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
- [dashpay/platform#4965 test(sdk): fuzz FromProof with well-formed forged proofs](https://github.com/dashpay/platform/pull/4965) — areas: rs-drive, rs-drive-abci, github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 941571d3cee0617ab9e8ee284e1831b3463f6428
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7349 feat(platform): explore a Rust consensus engine that matches Tenderdash](https://github.com/dashpay/platform/pull/7349) — ✋ changes requested · 📝 draft · areas: rs-drive-abci, dashmate, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7422 feat(platform)!: run smart contracts on Dash Platform (DashVM)](https://github.com/dashpay/platform/pull/7422) — ✋ changes requested · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7811 feat(platform)!: let contracts publish messages and check BLS12-381 signatures](https://github.com/dashpay/platform/pull/7811) — ⚠ merge conflict · 🐢 targets feat/dashvm · areas: rs-drive-abci, dpp, swift-sdk, kotlin-sdk, fallback
- [dashpay/platform#8045 fix(sdk): pay 100 duffs/byte on legacy JS SDK Core transactions](https://github.com/dashpay/platform/pull/8045) — areas: js-wasm-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8046 fix(sdk): pay 100 duffs/byte on legacy JS SDK Core transactions (backport #8045)](https://github.com/dashpay/platform/pull/8046) — 🐢 targets v5.1-dev · areas: js-wasm-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8047 fix(platform-wallet): pay 100 duffs/byte on every Core transaction (backport #6499)](https://github.com/dashpay/platform/pull/8047) — 🔴 CI failing · 🐢 targets v5.1-dev · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-build
  - Blocker: The build must pass before a human is asked
- [dashpay/platform#8052 fix(drive)!: let replaces succeed when indexes share expiring windows](https://github.com/dashpay/platform/pull/8052) — areas: rs-drive, rs-drive-abci, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1724 ci: run Linux jobs on self-hosted runners](https://github.com/dashpay/rust-dashcore/pull/1724) — 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1744 fix(dash-spv): read stored headers even if a save fails](https://github.com/dashpay/rust-dashcore/pull/1744) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/tenderdash#1780 feat(consensus)!: block seeds, a random value released once a block is final](https://github.com/dashpay/tenderdash/pull/1780) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-needs-action"></a>
#### Needs action (4)
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 6 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 6 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — 1 unresolved (1 CodeRabbit) · 5 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 5 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1750 fix(dash-spv): leave no gap when headers are stored below the lowest](https://github.com/dashpay/rust-dashcore/pull/1750) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: dash-spv · Policy: waiting-bots
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: manki-review has not reported for the current head; post \`/manki review\` to start it
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1744 fix(dash-spv): read stored headers even if a save fails](https://github.com/dashpay/rust-dashcore/pull/1744) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="pastapastapasta-ready-for-human"></a>
#### Ready for human (11)
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 6 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 6 days old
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
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8045 fix(sdk): pay 100 duffs/byte on legacy JS SDK Core transactions](https://github.com/dashpay/platform/pull/8045) — areas: js-wasm-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8046 fix(sdk): pay 100 duffs/byte on legacy JS SDK Core transactions (backport #8045)](https://github.com/dashpay/platform/pull/8046) — 🐢 targets v5.1-dev · areas: js-wasm-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8052 fix(drive)!: let replaces succeed when indexes share expiring windows](https://github.com/dashpay/platform/pull/8052) — areas: rs-drive, rs-drive-abci, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta-unresolved-comments"></a>
#### Unresolved Comments (3)
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 6 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 6 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — 1 unresolved (1 CodeRabbit) · 5 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 5 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1750 fix(dash-spv): leave no gap when headers are stored below the lowest](https://github.com/dashpay/rust-dashcore/pull/1750) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: dash-spv · Policy: waiting-bots
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: manki-review has not reported for the current head; post \`/manki review\` to start it
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="pastapastapasta-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/rust-dashcore#1744 fix(dash-spv): read stored headers even if a save fails](https://github.com/dashpay/rust-dashcore/pull/1744) — ✋ changes requested · areas: dash-spv · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="pastapastapasta-ci-failing"></a>
#### CI Failing (1)
- [dashpay/rust-dashcore#1724 ci: run Linux jobs on self-hosted runners](https://github.com/dashpay/rust-dashcore/pull/1724) — 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="pastapastapasta-draft"></a>
#### Draft (6)
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 🔴 CI failing · 📝 draft · areas: github, fallback
- [dashpay/platform#7349 feat(platform): explore a Rust consensus engine that matches Tenderdash](https://github.com/dashpay/platform/pull/7349) — ✋ changes requested · 📝 draft · areas: rs-drive-abci, dashmate, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7422 feat(platform)!: run smart contracts on Dash Platform (DashVM)](https://github.com/dashpay/platform/pull/7422) — ✋ changes requested · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1780 feat(consensus)!: block seeds, a random value released once a block is final](https://github.com/dashpay/tenderdash/pull/1780) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-stale"></a>
#### Stale (12)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state](https://github.com/dashpay/platform/pull/4648) — 4 unresolved (4 bot) · 85 days stale · ✋ changes requested · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 85 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1779 ci: run only the bottom and the top of a stack](https://github.com/dashpay/tenderdash/pull/1779) — 2 unresolved (2 bot) · 5 days stale · 🐢 targets ci/tiered-checks · areas: github, fallback
  - Top thread: "✅ **Resolved** at \`12a40ce3\`; see the replies below." — 5 days old
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 31 days stale · 📝 draft · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 31 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 30 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 30 days old
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/grovedb#1109 perf(storage): write a batch straight into its transaction](https://github.com/dashpay/grovedb/pull/1109) — 🐢 targets perf/tx-pending-point-reads · areas: fallback
- [dashpay/grovedb#1110 perf(storage): move keys and values through a storage batch](https://github.com/dashpay/grovedb/pull/1110) — 🐢 targets perf/apply-batch-into-transaction · areas: fallback
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7811 feat(platform)!: let contracts publish messages and check BLS12-381 signatures](https://github.com/dashpay/platform/pull/7811) — ⚠ merge conflict · 🐢 targets feat/dashvm · areas: rs-drive-abci, dpp, swift-sdk, kotlin-sdk, fallback
- [dashpay/platform#8046 fix(sdk): pay 100 duffs/byte on legacy JS SDK Core transactions (backport #8045)](https://github.com/dashpay/platform/pull/8046) — 🐢 targets v5.1-dev · areas: js-wasm-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8047 fix(platform-wallet): pay 100 duffs/byte on every Core transaction (backport #6499)](https://github.com/dashpay/platform/pull/8047) — 🔴 CI failing · 🐢 targets v5.1-dev · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-build
  - Blocker: The build must pass before a human is asked

<a id="pastapastapasta-clean"></a>
#### Clean (11)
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
- [dashpay/platform#4965 test(sdk): fuzz FromProof with well-formed forged proofs](https://github.com/dashpay/platform/pull/4965) — areas: rs-drive, rs-drive-abci, github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 941571d3cee0617ab9e8ee284e1831b3463f6428
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8045 fix(sdk): pay 100 duffs/byte on legacy JS SDK Core transactions](https://github.com/dashpay/platform/pull/8045) — areas: js-wasm-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8052 fix(drive)!: let replaces succeed when indexes share expiring windows](https://github.com/dashpay/platform/pull/8052) — areas: rs-drive, rs-drive-abci, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="lklimek"></a>
### @lklimek
<a id="lklimek-open"></a>
#### Open (11)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 26 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 26 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 2 unresolved (2 bot) · 7 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Version-3 genesis and activation can still be documented with witness limits that the implementation rejec…" — 7 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6469 fix(platform-wallet)!: count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 1 unresolved (1 bot) · 7 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The rewritten shutdown test no longer covers cancellation while a snapshot read is running**" — 7 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 95696082f0aa604655ed9be58e661d9177282f14
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — ⏸ deferred · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 4c21c169291a0c4ac92a0d4d2e413ecb43b4597b
- [dashpay/platform#5220 fix(platform-wallet)!: replay recorded transaction history on load for every persister](https://github.com/dashpay/platform/pull/5220) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity, fallback
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — ⚠ merge conflict · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b0dee73b2d91a3761019bba4f6a0f81edfd07e00
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · areas: dpp, rs-platform-wallet, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6676 ci: scan the commits a pull request adds for secrets with gitleaks](https://github.com/dashpay/platform/pull/6676) — 📝 draft · ⏸ deferred · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-needs-action"></a>
#### Needs action (4)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 26 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 26 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 2 unresolved (2 bot) · 7 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Version-3 genesis and activation can still be documented with witness limits that the implementation rejec…" — 7 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — ⚠ merge conflict · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b0dee73b2d91a3761019bba4f6a0f81edfd07e00

<a id="lklimek-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 26 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 26 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 2 unresolved (2 bot) · 7 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Version-3 genesis and activation can still be documented with witness limits that the implementation rejec…" — 7 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="lklimek-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="lklimek-ci-failing"></a>
#### CI Failing (1)
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — ⚠ merge conflict · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b0dee73b2d91a3761019bba4f6a0f81edfd07e00

<a id="lklimek-deferred"></a>
#### Deferred (3)
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — ⏸ deferred · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 4c21c169291a0c4ac92a0d4d2e413ecb43b4597b
- [dashpay/platform#5220 fix(platform-wallet)!: replay recorded transaction history on load for every persister](https://github.com/dashpay/platform/pull/5220) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity, fallback
- [dashpay/platform#6676 ci: scan the commits a pull request adds for secrets with gitleaks](https://github.com/dashpay/platform/pull/6676) — 📝 draft · ⏸ deferred · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-draft"></a>
#### Draft (2)
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · areas: dpp, rs-platform-wallet, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-stale"></a>
#### Stale (2)
- [dashpay/platform#6469 fix(platform-wallet)!: count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 1 unresolved (1 bot) · 7 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The rewritten shutdown test no longer covers cancellation while a snapshot read is running**" — 7 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 95696082f0aa604655ed9be58e661d9177282f14
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback

<a id="lklimek-ready-for-review"></a>
#### Ready for Review (6)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#7978 fix: read SPV readiness and the quorum key from one client](https://github.com/dashpay/platform/pull/7978) — by @shumkov · areas: rs-platform-wallet, rust-sdk, fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#7986 fix(platform-wallet): keep an unfinished asset lock's inputs spent after a restart](https://github.com/dashpay/platform/pull/7986) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8007 fix(sdk): return a failed CheckTx at once instead of waiting for a result](https://github.com/dashpay/platform/pull/8007) — by @shumkov · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 42fc4558b75e576758e42fde2fc811ae13d43568
- [dashpay/platform#8069 feat(platform)!: return the state around the block of a paid refusal](https://github.com/dashpay/platform/pull/8069) — by @QuantumExplorer · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 90730b53388ebf786fd169ac98981c7354fa888d
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll"></a>
### @llbartekll
<a id="llbartekll-open"></a>
#### Open (7)
- [dashpay/platform#8053 fix(platform-wallet): replay a send no block holds yet after a restart on Android](https://github.com/dashpay/platform/pull/8053) — 5 unresolved (5 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`16954d07\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1749 feat(dash-spv)!: end a broadcast the wallet swept](https://github.com/dashpay/rust-dashcore/pull/1749) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: dash-spv, key-wallet-manager · Policy: waiting-bots
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: manki-review has not reported for the current head; post \`/manki review\` to start it
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#7986 fix(platform-wallet): keep an unfinished asset lock's inputs spent after a restart](https://github.com/dashpay/platform/pull/7986) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8029 feat(platform-wallet)!: finish interrupted asset locks after a load without the host](https://github.com/dashpay/platform/pull/8029) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 4b2e50627e7020ec09087af6c8fb7bc57a202fa5
- [dashpay/platform#8032 feat(platform-wallet)!: keep a credit transfer between identities as a pending operation](https://github.com/dashpay/platform/pull/8032) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#8075 fix(platform-wallet): close a registration whose paid failure the asset lock proves](https://github.com/dashpay/platform/pull/8075) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1748 fix(key-wallet)!: refuse a spend a locked transaction beat](https://github.com/dashpay/rust-dashcore/pull/1748) — areas: key-wallet, key-wallet-manager · Policy: waiting-bots
  - Blocker: manki-review has not reported for the current head; post \`/manki review\` to start it

<a id="llbartekll-needs-action"></a>
#### Needs action (3)
- [dashpay/platform#8053 fix(platform-wallet): replay a send no block holds yet after a restart on Android](https://github.com/dashpay/platform/pull/8053) — 5 unresolved (5 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`16954d07\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1749 feat(dash-spv)!: end a broadcast the wallet swept](https://github.com/dashpay/rust-dashcore/pull/1749) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: dash-spv, key-wallet-manager · Policy: waiting-bots
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: manki-review has not reported for the current head; post \`/manki review\` to start it
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#8029 feat(platform-wallet)!: finish interrupted asset locks after a load without the host](https://github.com/dashpay/platform/pull/8029) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 4b2e50627e7020ec09087af6c8fb7bc57a202fa5

<a id="llbartekll-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/platform#7986 fix(platform-wallet): keep an unfinished asset lock's inputs spent after a restart](https://github.com/dashpay/platform/pull/7986) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/platform#8053 fix(platform-wallet): replay a send no block holds yet after a restart on Android](https://github.com/dashpay/platform/pull/8053) — 5 unresolved (5 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`16954d07\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1749 feat(dash-spv)!: end a broadcast the wallet swept](https://github.com/dashpay/rust-dashcore/pull/1749) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: dash-spv, key-wallet-manager · Policy: waiting-bots
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: manki-review has not reported for the current head; post \`/manki review\` to start it
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="llbartekll-clean"></a>
#### Clean (5)
- [dashpay/platform#7986 fix(platform-wallet): keep an unfinished asset lock's inputs spent after a restart](https://github.com/dashpay/platform/pull/7986) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8029 feat(platform-wallet)!: finish interrupted asset locks after a load without the host](https://github.com/dashpay/platform/pull/8029) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 4b2e50627e7020ec09087af6c8fb7bc57a202fa5
- [dashpay/platform#8032 feat(platform-wallet)!: keep a credit transfer between identities as a pending operation](https://github.com/dashpay/platform/pull/8032) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#8075 fix(platform-wallet): close a registration whose paid failure the asset lock proves](https://github.com/dashpay/platform/pull/8075) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1748 fix(key-wallet)!: refuse a spend a locked transaction beat](https://github.com/dashpay/rust-dashcore/pull/1748) — areas: key-wallet, key-wallet-manager · Policy: waiting-bots
  - Blocker: manki-review has not reported for the current head; post \`/manki review\` to start it

<a id="llbartekll-ready-for-review"></a>
#### Ready for Review (3)
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8007 fix(sdk): return a failed CheckTx at once instead of waiting for a result](https://github.com/dashpay/platform/pull/8007) — by @shumkov · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 42fc4558b75e576758e42fde2fc811ae13d43568
- [dashpay/platform#8069 feat(platform)!: return the state around the block of a paid refusal](https://github.com/dashpay/platform/pull/8069) — by @QuantumExplorer · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 90730b53388ebf786fd169ac98981c7354fa888d

<a id="zocolini"></a>
### @ZocoLini
<a id="zocolini-open"></a>
#### Open (11)
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — 2 unresolved (2 CodeRabbit) · 1 days stale · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 1 unresolved (1 CodeRabbit) · 1 days stale · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 🔴 CI failing · areas: key-wallet, github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1702 fix(key-wallet): refuse an account another account already watches](https://github.com/dashpay/rust-dashcore/pull/1702) — 📝 draft · areas: key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1706 fix(dash-spv): expire block announcements during initial sync](https://github.com/dashpay/rust-dashcore/pull/1706) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-needs-action"></a>
#### Needs action (2)
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — 2 unresolved (2 CodeRabbit) · 1 days stale · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 1 unresolved (1 CodeRabbit) · 1 days stale · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — 2 unresolved (2 CodeRabbit) · 1 days stale · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 1 unresolved (1 CodeRabbit) · 1 days stale · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-ci-failing"></a>
#### CI Failing (7)
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 🔴 CI failing · areas: key-wallet, github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1706 fix(dash-spv): expire block announcements during initial sync](https://github.com/dashpay/rust-dashcore/pull/1706) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1702 fix(key-wallet): refuse an account another account already watches](https://github.com/dashpay/rust-dashcore/pull/1702) — 📝 draft · areas: key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="zocolini-clean"></a>
#### Clean (1)
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`

<a id="zocolini-ready-for-review"></a>
#### Ready for Review (10)
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7977 fix(platform-wallet)!: report masternode locator freshness errors](https://github.com/dashpay/platform/pull/7977) — by @shumkov · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/platform#7978 fix: read SPV readiness and the quorum key from one client](https://github.com/dashpay/platform/pull/7978) — by @shumkov · areas: rs-platform-wallet, rust-sdk, fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#7986 fix(platform-wallet): keep an unfinished asset lock's inputs spent after a restart](https://github.com/dashpay/platform/pull/7986) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8007 fix(sdk): return a failed CheckTx at once instead of waiting for a result](https://github.com/dashpay/platform/pull/8007) — by @shumkov · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 42fc4558b75e576758e42fde2fc811ae13d43568
- [dashpay/platform#8032 feat(platform-wallet)!: keep a credit transfer between identities as a pending operation](https://github.com/dashpay/platform/pull/8032) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#8069 feat(platform)!: return the state around the block of a paid refusal](https://github.com/dashpay/platform/pull/8069) — by @QuantumExplorer · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 90730b53388ebf786fd169ac98981c7354fa888d
- [dashpay/platform#8075 fix(platform-wallet): close a registration whose paid failure the asset lock proves](https://github.com/dashpay/platform/pull/8075) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — by @PastaPastaPasta · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1748 fix(key-wallet)!: refuse a spend a locked transaction beat](https://github.com/dashpay/rust-dashcore/pull/1748) — by @llbartekll · areas: key-wallet, key-wallet-manager · Policy: waiting-bots
  - Blocker: manki-review has not reported for the current head; post \`/manki review\` to start it

<a id="romchornyi"></a>
### @romchornyi
<a id="romchornyi-open"></a>
#### Open (5)
- [dashpay/platform#7920 feat(platform-wallet)!: state machine recording transfers to the wallets' identities](https://github.com/dashpay/platform/pull/7920) — 3 unresolved (2 CodeRabbit, 1 bot) · 1 days stale · areas: rs-platform-wallet, wallet-storage, rust-dapi, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#7921 feat(platform-wallet)!: record transfers to the wallets' identities from the stream](https://github.com/dashpay/platform/pull/7921) — 1 unresolved (1 bot) · 2 days stale · 🐢 targets feat/identity-incoming-credits-machine · areas: rs-platform-wallet
  - Top thread: "✅ **Resolved** at \`47a99242\`; see the replies below." — 2 days old
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7942 feat(platform-wallet-ffi): persist incoming credits and switch their recording](https://github.com/dashpay/platform/pull/7942) — 📝 draft · 🐢 targets feat/identity-incoming-credits-watch · areas: rs-platform-wallet-ffi
- [dashpay/platform#7943 feat(swift-sdk)!: store incoming credits and read the transfers received](https://github.com/dashpay/platform/pull/7943) — 📝 draft · 🐢 targets feat/identity-incoming-credits-ffi · areas: rs-platform-wallet, swift-sdk, sdk-parity

<a id="romchornyi-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#7920 feat(platform-wallet)!: state machine recording transfers to the wallets' identities](https://github.com/dashpay/platform/pull/7920) — 3 unresolved (2 CodeRabbit, 1 bot) · 1 days stale · areas: rs-platform-wallet, wallet-storage, rust-dapi, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="romchornyi-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#7920 feat(platform-wallet)!: state machine recording transfers to the wallets' identities](https://github.com/dashpay/platform/pull/7920) — 3 unresolved (2 CodeRabbit, 1 bot) · 1 days stale · areas: rs-platform-wallet, wallet-storage, rust-dapi, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="romchornyi-draft"></a>
#### Draft (1)
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-stale"></a>
#### Stale (3)
- [dashpay/platform#7921 feat(platform-wallet)!: record transfers to the wallets' identities from the stream](https://github.com/dashpay/platform/pull/7921) — 1 unresolved (1 bot) · 2 days stale · 🐢 targets feat/identity-incoming-credits-machine · areas: rs-platform-wallet
  - Top thread: "✅ **Resolved** at \`47a99242\`; see the replies below." — 2 days old
- [dashpay/platform#7942 feat(platform-wallet-ffi): persist incoming credits and switch their recording](https://github.com/dashpay/platform/pull/7942) — 📝 draft · 🐢 targets feat/identity-incoming-credits-watch · areas: rs-platform-wallet-ffi
- [dashpay/platform#7943 feat(swift-sdk)!: store incoming credits and read the transfers received](https://github.com/dashpay/platform/pull/7943) — 📝 draft · 🐢 targets feat/identity-incoming-credits-ffi · areas: rs-platform-wallet, swift-sdk, sdk-parity

<a id="romchornyi-ready-for-review"></a>
#### Ready for Review (8)
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7977 fix(platform-wallet)!: report masternode locator freshness errors](https://github.com/dashpay/platform/pull/7977) — by @shumkov · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/platform#7978 fix: read SPV readiness and the quorum key from one client](https://github.com/dashpay/platform/pull/7978) — by @shumkov · areas: rs-platform-wallet, rust-sdk, fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#7986 fix(platform-wallet): keep an unfinished asset lock's inputs spent after a restart](https://github.com/dashpay/platform/pull/7986) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8007 fix(sdk): return a failed CheckTx at once instead of waiting for a result](https://github.com/dashpay/platform/pull/8007) — by @shumkov · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 42fc4558b75e576758e42fde2fc811ae13d43568
- [dashpay/platform#8032 feat(platform-wallet)!: keep a credit transfer between identities as a pending operation](https://github.com/dashpay/platform/pull/8032) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#8069 feat(platform)!: return the state around the block of a paid refusal](https://github.com/dashpay/platform/pull/8069) — by @QuantumExplorer · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 90730b53388ebf786fd169ac98981c7354fa888d
- [dashpay/platform#8075 fix(platform-wallet): close a registration whose paid failure the asset lock proves](https://github.com/dashpay/platform/pull/8075) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="shumkov"></a>
### @shumkov
<a id="shumkov-open"></a>
#### Open (14)
- [dashpay/platform#8074 fix(platform-version)!: calibrate PV16 multi-item batch rewind limit and fee](https://github.com/dashpay/platform/pull/8074) — 2 unresolved (1 CodeRabbit, 1 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, rust-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1361 refactor: spawn backend requests as Send futures](https://github.com/dashpay/dash-evo-tool/pull/1361) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#7977 fix(platform-wallet)!: report masternode locator freshness errors](https://github.com/dashpay/platform/pull/7977) — areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/platform#7978 fix: read SPV readiness and the quorum key from one client](https://github.com/dashpay/platform/pull/7978) — areas: rs-platform-wallet, rust-sdk, fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#8007 fix(sdk): return a failed CheckTx at once instead of waiting for a result](https://github.com/dashpay/platform/pull/8007) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 42fc4558b75e576758e42fde2fc811ae13d43568
- [dashpay/platform#8064 fix(platform): preserve multi-item batch nonces and refusal details across clients](https://github.com/dashpay/platform/pull/8064) — 🔴 CI failing · areas: dpp, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 53ca67b07640ed35d20d65f01461e3b97d474556
- [dashpay/platform#8067 chore: forward-merge v5.2-dev into v5.3-dev](https://github.com/dashpay/platform/pull/8067) — 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a688c846bfb825bf8a5aa29154beb14ab88c528
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1735 fix(dash-spv)!: replay short rotation quarters](https://github.com/dashpay/rust-dashcore/pull/1735) — 📝 draft · areas: dash-spv, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1751 chore: release \`v0.47.0\`](https://github.com/dashpay/rust-dashcore/pull/1751) — 🔴 CI failing · 🐢 targets master · areas: dash-spv, key-wallet, key-wallet-manager, github, fallback

<a id="shumkov-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#8074 fix(platform-version)!: calibrate PV16 multi-item batch rewind limit and fee](https://github.com/dashpay/platform/pull/8074) — 2 unresolved (1 CodeRabbit, 1 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, rust-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="shumkov-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/platform#7978 fix: read SPV readiness and the quorum key from one client](https://github.com/dashpay/platform/pull/7978) — areas: rs-platform-wallet, rust-sdk, fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied

<a id="shumkov-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#8074 fix(platform-version)!: calibrate PV16 multi-item batch rewind limit and fee](https://github.com/dashpay/platform/pull/8074) — 2 unresolved (1 CodeRabbit, 1 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, rust-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="shumkov-ci-failing"></a>
#### CI Failing (1)
- [dashpay/platform#8064 fix(platform): preserve multi-item batch nonces and refusal details across clients](https://github.com/dashpay/platform/pull/8064) — 🔴 CI failing · areas: dpp, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 53ca67b07640ed35d20d65f01461e3b97d474556

<a id="shumkov-draft"></a>
#### Draft (4)
- [dashpay/dash-evo-tool#1361 refactor: spawn backend requests as Send futures](https://github.com/dashpay/dash-evo-tool/pull/1361) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1735 fix(dash-spv)!: replay short rotation quarters](https://github.com/dashpay/rust-dashcore/pull/1735) — 📝 draft · areas: dash-spv, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-stale"></a>
#### Stale (5)
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#8067 chore: forward-merge v5.2-dev into v5.3-dev](https://github.com/dashpay/platform/pull/8067) — 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a688c846bfb825bf8a5aa29154beb14ab88c528
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback
- [dashpay/rust-dashcore#1751 chore: release \`v0.47.0\`](https://github.com/dashpay/rust-dashcore/pull/1751) — 🔴 CI failing · 🐢 targets master · areas: dash-spv, key-wallet, key-wallet-manager, github, fallback

<a id="shumkov-clean"></a>
#### Clean (3)
- [dashpay/platform#7977 fix(platform-wallet)!: report masternode locator freshness errors](https://github.com/dashpay/platform/pull/7977) — areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/platform#7978 fix: read SPV readiness and the quorum key from one client](https://github.com/dashpay/platform/pull/7978) — areas: rs-platform-wallet, rust-sdk, fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#8007 fix(sdk): return a failed CheckTx at once instead of waiting for a result](https://github.com/dashpay/platform/pull/8007) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 42fc4558b75e576758e42fde2fc811ae13d43568

<a id="shumkov-ready-for-review"></a>
#### Ready for Review (7)
- [dashpay/platform#4965 test(sdk): fuzz FromProof with well-formed forged proofs](https://github.com/dashpay/platform/pull/4965) — by @PastaPastaPasta · areas: rs-drive, rs-drive-abci, github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 941571d3cee0617ab9e8ee284e1831b3463f6428
- [dashpay/platform#7994 feat(react-native-sdk): list and use the private payments an identity received](https://github.com/dashpay/platform/pull/7994) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c4be1d5c8b22889fa4197af06eb659d1f4e3bbfc
- [dashpay/platform#8032 feat(platform-wallet)!: keep a credit transfer between identities as a pending operation](https://github.com/dashpay/platform/pull/8032) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#8045 fix(sdk): pay 100 duffs/byte on legacy JS SDK Core transactions](https://github.com/dashpay/platform/pull/8045) — by @PastaPastaPasta · areas: js-wasm-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8052 fix(drive)!: let replaces succeed when indexes share expiring windows](https://github.com/dashpay/platform/pull/8052) — by @PastaPastaPasta · areas: rs-drive, rs-drive-abci, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8069 feat(platform)!: return the state around the block of a paid refusal](https://github.com/dashpay/platform/pull/8069) — by @QuantumExplorer · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 90730b53388ebf786fd169ac98981c7354fa888d
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="xdustinface"></a>
### @xdustinface
<a id="xdustinface-open"></a>
#### Open (12)
- [dashpay/rust-dashcore#1375 fix(dash-spv): rank a stalled peer last when routing](https://github.com/dashpay/rust-dashcore/pull/1375) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1586 fix(dash-spv): keep parked InstantSend locks on disconnect](https://github.com/dashpay/rust-dashcore/pull/1586) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1588 fix(dash-spv)!: stop header segments at their target](https://github.com/dashpay/rust-dashcore/pull/1588) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ⚠ merge conflict · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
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
- [dashpay/rust-dashcore#1726 fix(dash-spv): download unreadable stored blocks](https://github.com/dashpay/rust-dashcore/pull/1726) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="xdustinface-needs-action"></a>
#### Needs action (2)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ⚠ merge conflict · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — ✋ changes requested · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 83788142b2b8012ac6ee82b049b22e8ff935f9e9

<a id="xdustinface-changes-requested"></a>
#### Changes Requested (2)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ⚠ merge conflict · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — ✋ changes requested · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 83788142b2b8012ac6ee82b049b22e8ff935f9e9

<a id="xdustinface-draft"></a>
#### Draft (9)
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
- [dashpay/rust-dashcore#1726 fix(dash-spv): download unreadable stored blocks](https://github.com/dashpay/rust-dashcore/pull/1726) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="xdustinface-stale"></a>
#### Stale (1)
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet, key-wallet-manager

<a id="xdustinface-ready-for-review"></a>
#### Ready for Review (3)
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — by @ZocoLini · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — by @PastaPastaPasta · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1748 fix(key-wallet)!: refuse a spend a locked transaction beat](https://github.com/dashpay/rust-dashcore/pull/1748) — by @llbartekll · areas: key-wallet, key-wallet-manager · Policy: waiting-bots
  - Blocker: manki-review has not reported for the current head; post \`/manki review\` to start it

<a id="ktechmidas"></a>
### @ktechmidas
<a id="ktechmidas-open"></a>
#### Open (1)
- [dashpay/platform#5866 feat(dashmate): clean up historical Docker images after updates](https://github.com/dashpay/platform/pull/5866) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dashmate · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="ktechmidas-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#5866 feat(dashmate): clean up historical Docker images after updates](https://github.com/dashpay/platform/pull/5866) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dashmate · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="ktechmidas-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#5866 feat(dashmate): clean up historical Docker images after updates](https://github.com/dashpay/platform/pull/5866) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dashmate · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="ktechmidas-ready-for-review"></a>
#### Ready for Review (2)
- [dashpay/platform#4965 test(sdk): fuzz FromProof with well-formed forged proofs](https://github.com/dashpay/platform/pull/4965) — by @PastaPastaPasta · areas: rs-drive, rs-drive-abci, github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 941571d3cee0617ab9e8ee284e1831b3463f6428
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="dcg-claude"></a>
### @DCG-Claude
<a id="dcg-claude-open"></a>
#### Open (3)
- [dashpay/platform#4794 feat: pin contract configuration vectors and mirror them in wasm-dpp2 and the sdk ffi](https://github.com/dashpay/platform/pull/4794) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dpp, rust-sdk-ffi, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/platform#4934 docs: correct the smart-contract target, version counts, transition list and mobile sdk availability](https://github.com/dashpay/platform/pull/4934) — 📝 draft · 🐢 targets v6.0-dev · areas: swift-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4938 docs(platform): distinguish current-state proofs, stored receipts and execution result text](https://github.com/dashpay/platform/pull/4938) — 📝 draft · 🐢 targets v6.0-dev · areas: dpp, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="dcg-claude-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#4794 feat: pin contract configuration vectors and mirror them in wasm-dpp2 and the sdk ffi](https://github.com/dashpay/platform/pull/4794) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dpp, rust-sdk-ffi, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="dcg-claude-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#4794 feat: pin contract configuration vectors and mirror them in wasm-dpp2 and the sdk ffi](https://github.com/dashpay/platform/pull/4794) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dpp, rust-sdk-ffi, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="dcg-claude-stale"></a>
#### Stale (2)
- [dashpay/platform#4934 docs: correct the smart-contract target, version counts, transition list and mobile sdk availability](https://github.com/dashpay/platform/pull/4934) — 📝 draft · 🐢 targets v6.0-dev · areas: swift-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4938 docs(platform): distinguish current-state proofs, stored receipts and execution result text](https://github.com/dashpay/platform/pull/4938) — 📝 draft · 🐢 targets v6.0-dev · areas: dpp, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="hashengineering"></a>
### @HashEngineering
<a id="hashengineering-open"></a>
#### Open (1)
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: kotlin-sdk

<a id="hashengineering-stale"></a>
#### Stale (1)
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: kotlin-sdk

<a id="hashengineering-ready-for-review"></a>
#### Ready for Review (9)
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7977 fix(platform-wallet)!: report masternode locator freshness errors](https://github.com/dashpay/platform/pull/7977) — by @shumkov · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/platform#7978 fix: read SPV readiness and the quorum key from one client](https://github.com/dashpay/platform/pull/7978) — by @shumkov · areas: rs-platform-wallet, rust-sdk, fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#7986 fix(platform-wallet): keep an unfinished asset lock's inputs spent after a restart](https://github.com/dashpay/platform/pull/7986) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#8007 fix(sdk): return a failed CheckTx at once instead of waiting for a result](https://github.com/dashpay/platform/pull/8007) — by @shumkov · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 42fc4558b75e576758e42fde2fc811ae13d43568
- [dashpay/platform#8032 feat(platform-wallet)!: keep a credit transfer between identities as a pending operation](https://github.com/dashpay/platform/pull/8032) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#8069 feat(platform)!: return the state around the block of a paid refusal](https://github.com/dashpay/platform/pull/8069) — by @QuantumExplorer · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 90730b53388ebf786fd169ac98981c7354fa888d
- [dashpay/platform#8071 fix(kotlin-example-app): claim no more about private payments than one read of the wallet says](https://github.com/dashpay/platform/pull/8071) — by @QuantumExplorer · areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b3e9acf792a08d48fd6610e90a398088c26bb12f
- [dashpay/platform#8075 fix(platform-wallet): close a registration whose paid failure the asset lock proves](https://github.com/dashpay/platform/pull/8075) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="bfoss765"></a>
### @bfoss765
<a id="bfoss765-open"></a>
#### Open (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 120 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 120 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 120 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 120 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="bfoss765-draft"></a>
#### Draft (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 120 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 120 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 120 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 120 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="kwvg"></a>
### @kwvg
<a id="kwvg-open"></a>
#### Open (2)
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: split \`platform\` crypto, del. Core PQ types](https://github.com/dashpay/rust-dashcore/pull/1681) — 🔴 CI failing · areas: key-wallet, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review timed out); fix or answer its threads, or post \`/manki review\`
- [dashpay/tenderdash#1754 build(deps)!: replace BLS12-381 implementation from \`dashpay/bls-signatures\` with \`dash-pkc\` from \`dashpay/base-sdk\`](https://github.com/dashpay/tenderdash/pull/1754) — ⏸ deferred · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed da9442e63680a3ac01fc20f42f3624b45697a321

<a id="kwvg-ci-failing"></a>
#### CI Failing (1)
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: split \`platform\` crypto, del. Core PQ types](https://github.com/dashpay/rust-dashcore/pull/1681) — 🔴 CI failing · areas: key-wallet, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review timed out); fix or answer its threads, or post \`/manki review\`

<a id="kwvg-deferred"></a>
#### Deferred (1)
- [dashpay/tenderdash#1754 build(deps)!: replace BLS12-381 implementation from \`dashpay/bls-signatures\` with \`dash-pkc\` from \`dashpay/base-sdk\`](https://github.com/dashpay/tenderdash/pull/1754) — ⏸ deferred · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed da9442e63680a3ac01fc20f42f3624b45697a321

## Methodology
Generated nightly by [pr-hygiene](https://github.com/dashpay/stale_prs_are_bad). A thread counts as "unresolved" when it is open, not outdated, has a comment from someone other than the PR author, and the most recent comment is from a reviewer. **Dirty** = at least one such thread. **Unresolved Comments** = at least one such thread. **Changes Requested** = no unresolved threads but a reviewer's most recent review is CHANGES_REQUESTED (still blocking until someone re-approves or dismisses). **Deferred** = carries a configured deferred label (e.g. `postponed`) — visible but not counted toward unresolved-comment counts. **Stale** = targets a non-default branch OR hasn't been touched in the configured threshold (default 120 days, but clean PRs are never reclassified as stale). **Draft** = the PR is still marked draft on GitHub. **CI failing** = no unresolved comments, no changes-requested, but the latest commit's status check is failing. **Clean** = open, not draft, not deferred, not stale, no unresolved comments, no changes-requested, CI green. **Needs action** further requires changes-requested, merge conflict, or that the reviewer commented more recently than the author last pushed. **Ready for human** counts a person's own PRs that the shared review engine marks `ready-for-human` or `ready-to-merge`; each PR bullet shows the engine's state as `Policy:` with its blockers. **Ready for Review** counts clean PRs (authored by someone else) where this person owes a review: the union of the shared policy's routing (owners and reviewers of every area the changed files fall into, or the repository fallback for files no area claims) and GitHub's explicit review requests. The author is never routed to their own PR, and anyone who has already submitted any review is excluded — their job is done. `⚠ ownership unresolved` marks areas whose roster the policy still lists as open. Configurable via [`https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml`](https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml)—edit defaults there; ownership lives in `policies/`.
