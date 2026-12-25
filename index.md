---
---
# PR Hygiene Report
*Last updated: 2026-12-25 18:33 UTC · commit 4ee32fd*

## Summary
- Open PRs: **196** (19 clean · 23 CI failing · 6 changes requested · 33 unresolved comments · 8 deferred · 37 draft · 70 stale)
- PRs needing author action: **46**
- Total unresolved comments: **198**
- dashpay/platform: **114** open (8 clean · 18 CI failing · 3 changes requested · 13 unresolved comments · 6 deferred · 12 draft · 54 stale) · engine: 30 draft · 4 ready-for-human · 15 waiting-author · 5 waiting-bots · 45 waiting-self-review · 15 no verdict
- dashpay/rust-dashcore: **40** open (8 clean · 5 CI failing · 3 changes requested · 7 unresolved comments · 0 deferred · 15 draft · 2 stale) · engine: 15 draft · 2 ready-for-human · 19 waiting-author · 2 waiting-self-review · 2 no verdict
- dashpay/tenderdash: **14** open (2 clean · 0 CI failing · 0 changes requested · 4 unresolved comments · 1 deferred · 4 draft · 3 stale) · engine: 6 draft · 1 ready-for-human · 1 ready-to-merge · 3 waiting-author · 2 waiting-self-review · 1 no verdict
- dashpay/grovedb: **7** open (0 clean · 0 CI failing · 0 changes requested · 0 unresolved comments · 0 deferred · 2 draft · 5 stale) · engine: 2 draft · 5 no verdict
- dashpay/dash-evo-tool: **21** open (1 clean · 0 CI failing · 0 changes requested · 9 unresolved comments · 1 deferred · 4 draft · 6 stale) · engine: 4 draft · 9 waiting-author · 2 waiting-self-review · 6 no verdict

## Scoreboard
_Sort: unresolved-comments desc → needs-action desc → ready-for-review desc. Click any number to jump to the specific PRs it covers._

| Author | Open | Clean | CI failing | Unresolved Comments | Changes Requested | Deferred | Draft | Stale | Needs action | Ready for human | Total Unresolved Comments | Ready for Review | Δ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [@Claudius-Maginificent](#claudius-maginificent) | [47](#claudius-maginificent-open) | [4](#claudius-maginificent-clean) | — | [14](#claudius-maginificent-unresolved-comments) | — | [4](#claudius-maginificent-deferred) | [10](#claudius-maginificent-draft) | [15](#claudius-maginificent-stale) | [16](#claudius-maginificent-needs-action) | [4](#claudius-maginificent-ready-for-human) | [75](#claudius-maginificent-unresolved-comments) | — | — |
| [@ZocoLini](#zocolini) | [11](#zocolini-open) | [3](#zocolini-clean) | [1](#zocolini-ci-failing) | [4](#zocolini-unresolved-comments) | [2](#zocolini-changes-requested) | — | [1](#zocolini-draft) | — | [8](#zocolini-needs-action) | [1](#zocolini-ready-for-human) | [7](#zocolini-unresolved-comments) | [7](#zocolini-ready-for-review) | ↑ 6 |
| [@QuantumExplorer](#quantumexplorer) | [24](#quantumexplorer-open) | [3](#quantumexplorer-clean) | [2](#quantumexplorer-ci-failing) | [4](#quantumexplorer-unresolved-comments) | — | — | [1](#quantumexplorer-draft) | [14](#quantumexplorer-stale) | [5](#quantumexplorer-needs-action) | — | [65](#quantumexplorer-unresolved-comments) | [3](#quantumexplorer-ready-for-review) | ↑ 2 |
| [@lklimek](#lklimek) | [13](#lklimek-open) | [1](#lklimek-clean) | [1](#lklimek-ci-failing) | [3](#lklimek-unresolved-comments) | [1](#lklimek-changes-requested) | [3](#lklimek-deferred) | [1](#lklimek-draft) | [3](#lklimek-stale) | [6](#lklimek-needs-action) | — | [6](#lklimek-unresolved-comments) | [4](#lklimek-ready-for-review) | ↑ 2 |
| [@llbartekll](#llbartekll) | [8](#llbartekll-open) | — | [4](#llbartekll-ci-failing) | [3](#llbartekll-unresolved-comments) | — | — | [1](#llbartekll-draft) | — | [3](#llbartekll-needs-action) | [1](#llbartekll-ready-for-human) | [10](#llbartekll-unresolved-comments) | [2](#llbartekll-ready-for-review) | ↑ 3 |
| [@PastaPastaPasta](#pastapastapasta) | [31](#pastapastapasta-open) | [3](#pastapastapasta-clean) | [8](#pastapastapasta-ci-failing) | [3](#pastapastapasta-unresolved-comments) | — | — | [8](#pastapastapasta-draft) | [9](#pastapastapasta-stale) | [3](#pastapastapasta-needs-action) | [2](#pastapastapasta-ready-for-human) | [18](#pastapastapasta-unresolved-comments) | — | ↑ 1 |
| [@shumkov](#shumkov) | [38](#shumkov-open) | [2](#shumkov-clean) | [7](#shumkov-ci-failing) | [1](#shumkov-unresolved-comments) | — | — | [3](#shumkov-draft) | [25](#shumkov-stale) | [1](#shumkov-needs-action) | — | [2](#shumkov-unresolved-comments) | [5](#shumkov-ready-for-review) | ↓ 1 |
| [@HashEngineering](#hashengineering) | [2](#hashengineering-open) | — | — | [1](#hashengineering-unresolved-comments) | — | — | — | [1](#hashengineering-stale) | [1](#hashengineering-needs-action) | — | [8](#hashengineering-unresolved-comments) | [1](#hashengineering-ready-for-review) | — |
| [@xdustinface](#xdustinface) | [12](#xdustinface-open) | [1](#xdustinface-clean) | — | — | [1](#xdustinface-changes-requested) | — | [9](#xdustinface-draft) | [1](#xdustinface-stale) | [1](#xdustinface-needs-action) | — | — | [5](#xdustinface-ready-for-review) | — |
| [@ktechmidas](#ktechmidas) | [1](#ktechmidas-open) | — | — | — | [1](#ktechmidas-changes-requested) | — | — | — | [1](#ktechmidas-needs-action) | — | — | [2](#ktechmidas-ready-for-review) | — |
| [@DCG-Claude](#dcg-claude) | [3](#dcg-claude-open) | — | — | — | [1](#dcg-claude-changes-requested) | — | — | [2](#dcg-claude-stale) | [1](#dcg-claude-needs-action) | — | — | — | — |
| [@romchornyi](#romchornyi) | [1](#romchornyi-open) | — | — | — | — | — | [1](#romchornyi-draft) | — | — | — | — | [2](#romchornyi-ready-for-review) | ↓ 2 |
| [@bfoss765](#bfoss765) | [2](#bfoss765-open) | — | — | — | — | — | [2](#bfoss765-draft) | — | — | — | [7](#bfoss765-unresolved-comments) | — | — |
| [@kwvg](#kwvg) | [3](#kwvg-open) | [2](#kwvg-clean) | — | — | — | [1](#kwvg-deferred) | — | — | — | — | — | — | — |

## Per-author detail

<a id="claudius-maginificent"></a>
### @Claudius-Maginificent
<a id="claudius-maginificent-open"></a>
#### Open (47)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 35 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 35 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6797 fix(platform)!: check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 8 unresolved (8 bot) · 15 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: An old signed block can make an already-expired key pass the pre-funding margin**" — 15 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6346 fix(sdk)!: reject duplicate identity top-ups and retry chain-lock height lag](https://github.com/dashpay/platform/pull/6346) — 6 unresolved (6 bot) · 22 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A malformed consensus-error header disappears from the recorded response**" — 22 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 15 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 15 days old
- [dashpay/platform#6826 fix(platform-wallet)!: refuse to overwrite a contactInfo document the wallet cannot fully read](https://github.com/dashpay/platform/pull/6826) — 5 unresolved (5 bot) · 15 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-contact-info-keep-accepted-accounts · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Exhaustive wallet-error handlers can stop compiling on SDK upgrade**" — 15 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 37 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 37 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 6 unresolved (6 bot) · 4 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
  - Top thread: "🟡 Suggestion: The two-wallet regression test passes if the managing wallet is prompted twice and the older wallet is ski…" — 4 days old
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 4 unresolved (3 CodeRabbit, 1 bot) · 3 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 14 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 14 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 7 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A completed scan can report an inconsistent tree after a concurrent resync has replaced it**" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 37 days stale · ✋ changes requested · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 37 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat!: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 31 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 31 days old
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 17 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 17 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6682 fix(platform-wallet): pass over a key that cannot sign in a pool purchase](https://github.com/dashpay/platform/pull/6682) — 1 unresolved (1 bot) · 17 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🔴 Blocking: The shielded token-pool test file conflicts with current v5.2-dev**" — 17 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 16 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 16 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 13 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 13 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 1 unresolved (1 bot) · 4 days stale · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Apply the document-create verdict in DPP signing preflight**" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1353 fix(wallet): spend only final coins and top up other wallets' identities](https://github.com/dashpay/dash-evo-tool/pull/1353) — 1 unresolved (1 bot) · 4 days stale · 🐢 targets chore/bump-platform-e6456e49 · areas: fallback
  - Top thread: "🟡 Suggestion: A rejected broadcast can be treated as saved funding when the lock list is unreadable**" — 4 days old
- [dashpay/dash-evo-tool#1359 ci(release): add swap and a memory report to the arm64 release build](https://github.com/dashpay/dash-evo-tool/pull/1359) — 1 unresolved (1 CodeRabbit) · 3 days stale · areas: github · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1673 docs(spec): draft prunable signatures for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The draft status still presents the merged trust anchor as unimplemented**" — 3 days old
  - Blocker: Author response is required after the latest human objection
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/dash-evo-tool#1360 chore!: remove Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1360) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#3549 test(platform-wallet): e2e framework + full test suite — triage pins, Found-*/PA-* guards, fail-closed persist, Stage-2 merge](https://github.com/dashpay/platform/pull/3549) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5384 fix(platform-wallet)!: persist chain truncations so a stored wallet follows a reorg](https://github.com/dashpay/platform/pull/5384) — ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5546 fix(platform-wallet): pin HASH160 DashPay contact signing and report a missing profile or contactInfo key as not sent](https://github.com/dashpay/platform/pull/5546) — 📝 draft · 🐢 targets fix/platform-wallet-contract-key-limits · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5644 fix!: follow DIP-11 key rules when disabling keys and reading contact requests](https://github.com/dashpay/platform/pull/5644) — 📝 draft · ⏸ deferred · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5783 fix(wallet-storage): reconcile historical AssetUnlock identities](https://github.com/dashpay/platform/pull/5783) — ⚠ merge conflict · 📝 draft · 🐢 targets chore/storage-drop-unreachable-refill-guard · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5961 fix(platform-wallet): don't pick a limited key to sign a data contract create or update](https://github.com/dashpay/platform/pull/5961) — 📝 draft · 🐢 targets feat/platform-wallet-signing-requirement · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6027 feat(platform-wallet): return the proved block height with a withdrawal's remaining balance](https://github.com/dashpay/platform/pull/6027) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — ⚠ merge conflict · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6295 fix(platform-wallet)!: discover identities whose master key is ECDSA_HASH160](https://github.com/dashpay/platform/pull/6295) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6799 fix(platform-wallet): keep saving notes and spends when the shielded tree is inconsistent](https://github.com/dashpay/platform/pull/6799) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7306 feat(platform-wallet)!: refuse a chosen signing key of a type an emergency switch stops before signing](https://github.com/dashpay/platform/pull/7306) — 📝 draft · 🐢 targets fix/platform-wallet-contact-info-hash160 · areas: rs-platform-wallet, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7396 fix(sdk)!: check that a proof is signed by the network's Platform quorum type](https://github.com/dashpay/platform/pull/7396) — ⚠ merge conflict · 📝 draft · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, fallback · Policy: draft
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
#### Needs action (16)
- [dashpay/platform#6797 fix(platform)!: check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 8 unresolved (8 bot) · 15 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: An old signed block can make an already-expired key pass the pre-funding margin**" — 15 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 37 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 37 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 4 unresolved (3 CodeRabbit, 1 bot) · 3 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 14 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 14 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 7 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A completed scan can report an inconsistent tree after a concurrent resync has replaced it**" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 17 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 17 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 16 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 16 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 13 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 13 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 1 unresolved (1 bot) · 4 days stale · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Apply the document-create verdict in DPP signing preflight**" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1359 ci(release): add swap and a memory report to the arm64 release build](https://github.com/dashpay/dash-evo-tool/pull/1359) — 1 unresolved (1 CodeRabbit) · 3 days stale · areas: github · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1673 docs(spec): draft prunable signatures for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The draft status still presents the merged trust anchor as unimplemented**" — 3 days old
  - Blocker: Author response is required after the latest human objection
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — ⚠ merge conflict · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-ready-for-human"></a>
#### Ready for human (4)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — ⚠ merge conflict · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-unresolved-comments"></a>
#### Unresolved Comments (14)
- [dashpay/platform#6797 fix(platform)!: check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 8 unresolved (8 bot) · 15 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: An old signed block can make an already-expired key pass the pre-funding margin**" — 15 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 37 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 37 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 4 unresolved (3 CodeRabbit, 1 bot) · 3 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 14 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 14 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 7 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A completed scan can report an inconsistent tree after a concurrent resync has replaced it**" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 17 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 17 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 16 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 16 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 13 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 13 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 1 unresolved (1 bot) · 4 days stale · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Apply the document-create verdict in DPP signing preflight**" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1359 ci(release): add swap and a memory report to the arm64 release build](https://github.com/dashpay/dash-evo-tool/pull/1359) — 1 unresolved (1 CodeRabbit) · 3 days stale · areas: github · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1673 docs(spec): draft prunable signatures for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The draft status still presents the merged trust anchor as unimplemented**" — 3 days old
  - Blocker: Author response is required after the latest human objection

<a id="claudius-maginificent-deferred"></a>
#### Deferred (4)
- [dashpay/platform#3549 test(platform-wallet): e2e framework + full test suite — triage pins, Found-*/PA-* guards, fail-closed persist, Stage-2 merge](https://github.com/dashpay/platform/pull/3549) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5384 fix(platform-wallet)!: persist chain truncations so a stored wallet follows a reorg](https://github.com/dashpay/platform/pull/5384) — ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5644 fix!: follow DIP-11 key rules when disabling keys and reading contact requests](https://github.com/dashpay/platform/pull/5644) — 📝 draft · ⏸ deferred · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6295 fix(platform-wallet)!: discover identities whose master key is ECDSA_HASH160](https://github.com/dashpay/platform/pull/6295) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-draft"></a>
#### Draft (10)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 35 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 35 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6346 fix(sdk)!: reject duplicate identity top-ups and retry chain-lock height lag](https://github.com/dashpay/platform/pull/6346) — 6 unresolved (6 bot) · 22 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A malformed consensus-error header disappears from the recorded response**" — 22 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6682 fix(platform-wallet): pass over a key that cannot sign in a pool purchase](https://github.com/dashpay/platform/pull/6682) — 1 unresolved (1 bot) · 17 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🔴 Blocking: The shielded token-pool test file conflicts with current v5.2-dev**" — 17 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1360 chore!: remove Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1360) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6027 feat(platform-wallet): return the proved block height with a withdrawal's remaining balance](https://github.com/dashpay/platform/pull/6027) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7396 fix(sdk)!: check that a proof is signed by the network's Platform quorum type](https://github.com/dashpay/platform/pull/7396) — ⚠ merge conflict · 📝 draft · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1761 fix(consensus): prevote a late re-proposal that has a POL majority](https://github.com/dashpay/tenderdash/pull/1761) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1762 fix(p2p): account received messages at decoded size and share channel limits between peers](https://github.com/dashpay/tenderdash/pull/1762) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1769 fix(p2p): let the priority queue carry block responses over 20 MB](https://github.com/dashpay/tenderdash/pull/1769) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-stale"></a>
#### Stale (15)
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 15 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 15 days old
- [dashpay/platform#6826 fix(platform-wallet)!: refuse to overwrite a contactInfo document the wallet cannot fully read](https://github.com/dashpay/platform/pull/6826) — 5 unresolved (5 bot) · 15 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-contact-info-keep-accepted-accounts · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Exhaustive wallet-error handlers can stop compiling on SDK upgrade**" — 15 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 6 unresolved (6 bot) · 4 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
  - Top thread: "🟡 Suggestion: The two-wallet regression test passes if the managing wallet is prompted twice and the older wallet is ski…" — 4 days old
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 37 days stale · ✋ changes requested · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 37 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat!: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 31 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 31 days old
- [dashpay/dash-evo-tool#1353 fix(wallet): spend only final coins and top up other wallets' identities](https://github.com/dashpay/dash-evo-tool/pull/1353) — 1 unresolved (1 bot) · 4 days stale · 🐢 targets chore/bump-platform-e6456e49 · areas: fallback
  - Top thread: "🟡 Suggestion: A rejected broadcast can be treated as saved funding when the lock list is unreadable**" — 4 days old
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/platform#5546 fix(platform-wallet): pin HASH160 DashPay contact signing and report a missing profile or contactInfo key as not sent](https://github.com/dashpay/platform/pull/5546) — 📝 draft · 🐢 targets fix/platform-wallet-contract-key-limits · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5783 fix(wallet-storage): reconcile historical AssetUnlock identities](https://github.com/dashpay/platform/pull/5783) — ⚠ merge conflict · 📝 draft · 🐢 targets chore/storage-drop-unreachable-refill-guard · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5961 fix(platform-wallet): don't pick a limited key to sign a data contract create or update](https://github.com/dashpay/platform/pull/5961) — 📝 draft · 🐢 targets feat/platform-wallet-signing-requirement · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6799 fix(platform-wallet): keep saving notes and spends when the shielded tree is inconsistent](https://github.com/dashpay/platform/pull/6799) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#7306 feat(platform-wallet)!: refuse a chosen signing key of a type an emergency switch stops before signing](https://github.com/dashpay/platform/pull/7306) — 📝 draft · 🐢 targets fix/platform-wallet-contact-info-hash160 · areas: rs-platform-wallet, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1763 fix(consensus): propose the valid block again however late it was learned](https://github.com/dashpay/tenderdash/pull/1763) — 📝 draft · 🐢 targets fix/consensus-pol-reproposal-timeliness · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-clean"></a>
#### Clean (4)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — ⚠ merge conflict · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="zocolini"></a>
### @ZocoLini
<a id="zocolini-open"></a>
#### Open (11)
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 3 unresolved (3 CodeRabbit) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 2 days stale · ⚠ merge conflict · 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 4 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 1 unresolved (1 CodeRabbit) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ⚠ merge conflict · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — ⚠ merge conflict · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — ⚠ merge conflict · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1702 fix(key-wallet): refuse an account another account already watches](https://github.com/dashpay/rust-dashcore/pull/1702) — 📝 draft · areas: key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1706 fix(dash-spv): expire block announcements during initial sync](https://github.com/dashpay/rust-dashcore/pull/1706) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-needs-action"></a>
#### Needs action (8)
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 3 unresolved (3 CodeRabbit) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 2 days stale · ⚠ merge conflict · 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 4 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 1 unresolved (1 CodeRabbit) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ⚠ merge conflict · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — ⚠ merge conflict · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — ⚠ merge conflict · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — ⚠ merge conflict · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="zocolini-unresolved-comments"></a>
#### Unresolved Comments (4)
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 3 unresolved (3 CodeRabbit) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 2 days stale · ⚠ merge conflict · 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 4 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 1 unresolved (1 CodeRabbit) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-changes-requested"></a>
#### Changes Requested (2)
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ⚠ merge conflict · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-ci-failing"></a>
#### CI Failing (1)
- [dashpay/rust-dashcore#1706 fix(dash-spv): expire block announcements during initial sync](https://github.com/dashpay/rust-dashcore/pull/1706) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1702 fix(key-wallet): refuse an account another account already watches](https://github.com/dashpay/rust-dashcore/pull/1702) — 📝 draft · areas: key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="zocolini-clean"></a>
#### Clean (3)
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — ⚠ merge conflict · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — ⚠ merge conflict · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="zocolini-ready-for-review"></a>
#### Ready for Review (7)
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7769 fix(platform-wallet): let an identity be topped up more than five times](https://github.com/dashpay/platform/pull/7769) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — by @xdustinface · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 83788142b2b8012ac6ee82b049b22e8ff935f9e9
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: split \`platform\` crypto, del. Core PQ types](https://github.com/dashpay/rust-dashcore/pull/1681) — by @kwvg · areas: key-wallet, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — by @PastaPastaPasta · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1714 feat(dashcore-crypto)!: split \`bls\` mod per-&#123;curve,type&#125;, BLS24 support](https://github.com/dashpay/rust-dashcore/pull/1714) — by @kwvg · areas: fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1729 fix(dashcore)!: accept one signer for regtest quorums](https://github.com/dashpay/rust-dashcore/pull/1729) — by @shumkov · areas: dash-spv, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9e515601a7e9f3a29965f11ce0c8fe11c385340b

<a id="quantumexplorer"></a>
### @QuantumExplorer
<a id="quantumexplorer-open"></a>
#### Open (24)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 23 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 23 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 52 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 52 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 52 days stale · ⚠ merge conflict · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 52 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 51 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 51 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 20 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 20 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 27 days stale · ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 27 days old
- [dashpay/platform#7784 feat(react-native-sdk): track a masternode and withdraw its credits with a typed key](https://github.com/dashpay/platform/pull/7784) — 4 unresolved (4 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`4d39cae2\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7786 feat(react-native-sdk): read contact requests through a key exchange and add the keys they need](https://github.com/dashpay/platform/pull/7786) — 4 unresolved (4 bot) · 0 days stale · 🔴 CI failing · areas: sdk-parity, fallback · Policy: waiting-bots
  - Top thread: "🟡 Suggestion: The sync report documentation can claim completion while a locked exchange remains deferred**" — 0 days old
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 49 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 49 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 19 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 19 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 19 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 19 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 19 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 19 days old
- [dashpay/platform#7647 fix(swift-sdk)!: keep each wallet's address rows when a phrase is imported on a second test network](https://github.com/dashpay/platform/pull/7647) — 1 unresolved (1 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A same-network locked sibling can make an otherwise valid address signing request fail**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#7767 fix(platform-wallet): settle the asset locks a restore found with the state Platform proves](https://github.com/dashpay/platform/pull/7767) — 🔴 CI failing · 📝 draft · 🐢 targets claude/wallet-asset-lock-reconcile-proved-state-aec6e2 · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7769 fix(platform-wallet): let an identity be topped up more than five times](https://github.com/dashpay/platform/pull/7769) — areas: rs-platform-wallet, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7775 fix(platform-wallet): end the hold of a refused withdrawal with the identity's next transition](https://github.com/dashpay/platform/pull/7775) — 🔴 CI failing · areas: rs-platform-wallet, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7073f424dd48906ea3daf9bb74b6aeaa8c4f8cd0
- [dashpay/platform#7779 fix(kotlin-sdk): delete keys of an update that did not land with their identity](https://github.com/dashpay/platform/pull/7779) — 🔴 CI failing · areas: kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 222555da4294cf357d8924a448bae007f4a43cc3
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-needs-action"></a>
#### Needs action (5)
- [dashpay/platform#7784 feat(react-native-sdk): track a masternode and withdraw its credits with a typed key](https://github.com/dashpay/platform/pull/7784) — 4 unresolved (4 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`4d39cae2\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7786 feat(react-native-sdk): read contact requests through a key exchange and add the keys they need](https://github.com/dashpay/platform/pull/7786) — 4 unresolved (4 bot) · 0 days stale · 🔴 CI failing · areas: sdk-parity, fallback · Policy: waiting-bots
  - Top thread: "🟡 Suggestion: The sync report documentation can claim completion while a locked exchange remains deferred**" — 0 days old
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 49 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 49 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7647 fix(swift-sdk)!: keep each wallet's address rows when a phrase is imported on a second test network](https://github.com/dashpay/platform/pull/7647) — 1 unresolved (1 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A same-network locked sibling can make an otherwise valid address signing request fail**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-unresolved-comments"></a>
#### Unresolved Comments (4)
- [dashpay/platform#7784 feat(react-native-sdk): track a masternode and withdraw its credits with a typed key](https://github.com/dashpay/platform/pull/7784) — 4 unresolved (4 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`4d39cae2\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7786 feat(react-native-sdk): read contact requests through a key exchange and add the keys they need](https://github.com/dashpay/platform/pull/7786) — 4 unresolved (4 bot) · 0 days stale · 🔴 CI failing · areas: sdk-parity, fallback · Policy: waiting-bots
  - Top thread: "🟡 Suggestion: The sync report documentation can claim completion while a locked exchange remains deferred**" — 0 days old
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 49 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 49 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7647 fix(swift-sdk)!: keep each wallet's address rows when a phrase is imported on a second test network](https://github.com/dashpay/platform/pull/7647) — 1 unresolved (1 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A same-network locked sibling can make an otherwise valid address signing request fail**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="quantumexplorer-ci-failing"></a>
#### CI Failing (2)
- [dashpay/platform#7775 fix(platform-wallet): end the hold of a refused withdrawal with the identity's next transition](https://github.com/dashpay/platform/pull/7775) — 🔴 CI failing · areas: rs-platform-wallet, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7073f424dd48906ea3daf9bb74b6aeaa8c4f8cd0
- [dashpay/platform#7779 fix(kotlin-sdk): delete keys of an update that did not land with their identity](https://github.com/dashpay/platform/pull/7779) — 🔴 CI failing · areas: kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 222555da4294cf357d8924a448bae007f4a43cc3

<a id="quantumexplorer-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="quantumexplorer-stale"></a>
#### Stale (14)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 23 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 23 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 52 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 52 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 52 days stale · ⚠ merge conflict · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 52 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 51 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 51 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 20 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 20 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 27 days stale · ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 27 days old
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 19 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 19 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 19 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 19 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 19 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 19 days old
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#7767 fix(platform-wallet): settle the asset locks a restore found with the state Platform proves](https://github.com/dashpay/platform/pull/7767) — 🔴 CI failing · 📝 draft · 🐢 targets claude/wallet-asset-lock-reconcile-proved-state-aec6e2 · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="quantumexplorer-clean"></a>
#### Clean (3)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#7769 fix(platform-wallet): let an identity be topped up more than five times](https://github.com/dashpay/platform/pull/7769) — areas: rs-platform-wallet, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-ready-for-review"></a>
#### Ready for Review (3)
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — by @PastaPastaPasta · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 439f372dae02fec2b3dd697558c3b91f636c87ef
- [dashpay/platform#7654 docs: update the roadmap skill for Roadmap v2](https://github.com/dashpay/platform/pull/7654) — by @shumkov · areas: claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f7923f1d7565c94bd5ed36a233c76bd424fba98f
- [dashpay/rust-dashcore#1714 feat(dashcore-crypto)!: split \`bls\` mod per-&#123;curve,type&#125;, BLS24 support](https://github.com/dashpay/rust-dashcore/pull/1714) — by @kwvg · areas: fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="lklimek"></a>
### @lklimek
<a id="lklimek-open"></a>
#### Open (13)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 22 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 22 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 2 unresolved (2 bot) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Version-3 genesis and activation can still be documented with witness limits that the implementation rejec…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — 1 unresolved (1 bot) · 4 days stale · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Automatic credit selection ranks a non-wallet P-384 key ahead of the wallet's composite key**" — 4 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 73f278436d92d1a03c0680743960948ce1bd9c60
- [dashpay/platform#6469 fix(platform-wallet)!: count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 1 unresolved (1 bot) · 3 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The rewritten shutdown test no longer covers cancellation while a snapshot read is running**" — 3 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 95696082f0aa604655ed9be58e661d9177282f14
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — ⏸ deferred · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 4c21c169291a0c4ac92a0d4d2e413ecb43b4597b
- [dashpay/platform#5220 fix(platform-wallet)!: replay recorded transaction history on load for every persister](https://github.com/dashpay/platform/pull/5220) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity, fallback
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — ⚠ merge conflict · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b0dee73b2d91a3761019bba4f6a0f81edfd07e00
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — ⚠ merge conflict · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a3d4958cd178e0ed893bdafed8b874bc8213697
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · 🐢 targets refactor/dpp-security-level-strongest · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6676 ci: scan the commits a pull request adds for secrets with gitleaks](https://github.com/dashpay/platform/pull/6676) — 📝 draft · ⏸ deferred · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-needs-action"></a>
#### Needs action (6)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 22 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 22 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 2 unresolved (2 bot) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Version-3 genesis and activation can still be documented with witness limits that the implementation rejec…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — 1 unresolved (1 bot) · 4 days stale · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Automatic credit selection ranks a non-wallet P-384 key ahead of the wallet's composite key**" — 4 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 73f278436d92d1a03c0680743960948ce1bd9c60
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — ⚠ merge conflict · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b0dee73b2d91a3761019bba4f6a0f81edfd07e00
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — ⚠ merge conflict · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a3d4958cd178e0ed893bdafed8b874bc8213697

<a id="lklimek-unresolved-comments"></a>
#### Unresolved Comments (3)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 22 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 22 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 2 unresolved (2 bot) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Version-3 genesis and activation can still be documented with witness limits that the implementation rejec…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — 1 unresolved (1 bot) · 4 days stale · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Automatic credit selection ranks a non-wallet P-384 key ahead of the wallet's composite key**" — 4 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 73f278436d92d1a03c0680743960948ce1bd9c60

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
#### Draft (1)
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-stale"></a>
#### Stale (3)
- [dashpay/platform#6469 fix(platform-wallet)!: count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 1 unresolved (1 bot) · 3 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The rewritten shutdown test no longer covers cancellation while a snapshot read is running**" — 3 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 95696082f0aa604655ed9be58e661d9177282f14
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · 🐢 targets refactor/dpp-security-level-strongest · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-clean"></a>
#### Clean (1)
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — ⚠ merge conflict · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a3d4958cd178e0ed893bdafed8b874bc8213697

<a id="lklimek-ready-for-review"></a>
#### Ready for Review (4)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#7654 docs: update the roadmap skill for Roadmap v2](https://github.com/dashpay/platform/pull/7654) — by @shumkov · areas: claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f7923f1d7565c94bd5ed36a233c76bd424fba98f
- [dashpay/platform#7769 fix(platform-wallet): let an identity be topped up more than five times](https://github.com/dashpay/platform/pull/7769) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll"></a>
### @llbartekll
<a id="llbartekll-open"></a>
#### Open (8)
- [dashpay/platform#7730 feat(platform-wallet): keep an operation open while another attempt may still execute](https://github.com/dashpay/platform/pull/7730) — 7 unresolved (7 bot) · 0 days stale · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-self-review
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`48e2273c\`; see the replies below." — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 48e2273ca1751759cedcc947925dbcf03a1a0cbb
- [dashpay/platform#7371 feat(kotlin-sdk): list, type and give up on pending operations](https://github.com/dashpay/platform/pull/7371) — 2 unresolved (2 bot) · 1 days stale · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Top thread: "✅ **Withdrawn** at \`b555fdf7\`; see the replies below." — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 60f857fec30533603adb0b65ceb883b6afed99bf
- [dashpay/platform#7446 feat(sdk): prepare and send an invitation claim as separate steps](https://github.com/dashpay/platform/pull/7446) — 1 unresolved (1 bot) · 2 days stale · areas: rust-sdk · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`e08ff36f\`; see the replies below." — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7379 feat(kotlin-sdk): keep pending operations in Room](https://github.com/dashpay/platform/pull/7379) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7554 fix(platform-wallet): reconcile a resumed asset lock with the state Platform proves](https://github.com/dashpay/platform/pull/7554) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 34e58aceef95815197d553c01f730bc8733b266b
- [dashpay/platform#7727 docs(skills): rewrite simulator-control for how sessions drive the simulator](https://github.com/dashpay/platform/pull/7727) — 🔴 CI failing · areas: swift-sdk, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 66cf484752ec6cb9ab33af7128889c0e45b2a56c
- [dashpay/platform#7737 fix(platform-wallet): keep payments to a contact within the addresses the contact watches](https://github.com/dashpay/platform/pull/7737) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed cbf65c41081740415a1e56ce76ee23765b5197e6
- [dashpay/platform#7740 fix(platform-wallet): watch 20 addresses for a contact's payments instead of 10](https://github.com/dashpay/platform/pull/7740) — 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 663d1dc4edffb5d6cc406db649c1bf63ea7dc538

<a id="llbartekll-needs-action"></a>
#### Needs action (3)
- [dashpay/platform#7730 feat(platform-wallet): keep an operation open while another attempt may still execute](https://github.com/dashpay/platform/pull/7730) — 7 unresolved (7 bot) · 0 days stale · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-self-review
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`48e2273c\`; see the replies below." — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 48e2273ca1751759cedcc947925dbcf03a1a0cbb
- [dashpay/platform#7371 feat(kotlin-sdk): list, type and give up on pending operations](https://github.com/dashpay/platform/pull/7371) — 2 unresolved (2 bot) · 1 days stale · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Top thread: "✅ **Withdrawn** at \`b555fdf7\`; see the replies below." — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 60f857fec30533603adb0b65ceb883b6afed99bf
- [dashpay/platform#7446 feat(sdk): prepare and send an invitation claim as separate steps](https://github.com/dashpay/platform/pull/7446) — 1 unresolved (1 bot) · 2 days stale · areas: rust-sdk · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`e08ff36f\`; see the replies below." — 2 days old
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/platform#7446 feat(sdk): prepare and send an invitation claim as separate steps](https://github.com/dashpay/platform/pull/7446) — 1 unresolved (1 bot) · 2 days stale · areas: rust-sdk · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`e08ff36f\`; see the replies below." — 2 days old
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-unresolved-comments"></a>
#### Unresolved Comments (3)
- [dashpay/platform#7730 feat(platform-wallet): keep an operation open while another attempt may still execute](https://github.com/dashpay/platform/pull/7730) — 7 unresolved (7 bot) · 0 days stale · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-self-review
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`48e2273c\`; see the replies below." — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 48e2273ca1751759cedcc947925dbcf03a1a0cbb
- [dashpay/platform#7371 feat(kotlin-sdk): list, type and give up on pending operations](https://github.com/dashpay/platform/pull/7371) — 2 unresolved (2 bot) · 1 days stale · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Top thread: "✅ **Withdrawn** at \`b555fdf7\`; see the replies below." — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 60f857fec30533603adb0b65ceb883b6afed99bf
- [dashpay/platform#7446 feat(sdk): prepare and send an invitation claim as separate steps](https://github.com/dashpay/platform/pull/7446) — 1 unresolved (1 bot) · 2 days stale · areas: rust-sdk · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`e08ff36f\`; see the replies below." — 2 days old
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-ci-failing"></a>
#### CI Failing (4)
- [dashpay/platform#7554 fix(platform-wallet): reconcile a resumed asset lock with the state Platform proves](https://github.com/dashpay/platform/pull/7554) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 34e58aceef95815197d553c01f730bc8733b266b
- [dashpay/platform#7727 docs(skills): rewrite simulator-control for how sessions drive the simulator](https://github.com/dashpay/platform/pull/7727) — 🔴 CI failing · areas: swift-sdk, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 66cf484752ec6cb9ab33af7128889c0e45b2a56c
- [dashpay/platform#7737 fix(platform-wallet): keep payments to a contact within the addresses the contact watches](https://github.com/dashpay/platform/pull/7737) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed cbf65c41081740415a1e56ce76ee23765b5197e6
- [dashpay/platform#7740 fix(platform-wallet): watch 20 addresses for a contact's payments instead of 10](https://github.com/dashpay/platform/pull/7740) — 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 663d1dc4edffb5d6cc406db649c1bf63ea7dc538

<a id="llbartekll-draft"></a>
#### Draft (1)
- [dashpay/platform#7379 feat(kotlin-sdk): keep pending operations in Room](https://github.com/dashpay/platform/pull/7379) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="llbartekll-ready-for-review"></a>
#### Ready for Review (2)
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7769 fix(platform-wallet): let an identity be topped up more than five times](https://github.com/dashpay/platform/pull/7769) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="pastapastapasta"></a>
### @PastaPastaPasta
<a id="pastapastapasta-open"></a>
#### Open (31)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 81 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 81 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 2 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 2 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 27 days stale · 🔴 CI failing · 📝 draft · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 27 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 26 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 26 days old
- [dashpay/rust-dashcore#1694 fix(dash-spv)!: settle disputed filter headers from the block](https://github.com/dashpay/rust-dashcore/pull/1694) — 2 unresolved (2 CodeRabbit) · 3 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/tenderdash#1779 ci: run only the bottom and the top of a stack](https://github.com/dashpay/tenderdash/pull/1779) — 2 unresolved (2 bot) · 1 days stale · 🐢 targets ci/tiered-checks · areas: github, fallback
  - Top thread: "✅ **Resolved** at \`12a40ce3\`; see the replies below." — 1 days old
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — 1 unresolved (1 CodeRabbit) · 2 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 🔴 CI failing · 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 439f372dae02fec2b3dd697558c3b91f636c87ef
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5610 perf(sdk): verify each block's signature once instead of on every proved response](https://github.com/dashpay/platform/pull/5610) — 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a9a42b2e9bdb851f99c86b9e02610660331fe405
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet, rs-platform-wallet-ffi
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7349 feat(platform): explore a Rust consensus engine that matches Tenderdash](https://github.com/dashpay/platform/pull/7349) — ✋ changes requested · 📝 draft · areas: rs-drive-abci, dashmate, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7422 feat(platform)!: run smart contracts on Dash Platform (DashVM)](https://github.com/dashpay/platform/pull/7422) — ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9953d312681838511898ac0589a00972c43e8461
- [dashpay/platform#7660 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/7660) — 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7fc8d54f89b4c338cbd862744039478eb8aa8316
- [dashpay/platform#7664 fix(drive-abci): stop queries from hanging when a block commits](https://github.com/dashpay/platform/pull/7664) — 🔴 CI failing · areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 62b155c87d9f09f7c8fa3c39f2d100dcc0646e6b
- [dashpay/platform#7670 fix(drive): refuse a startsWith value whose last byte is 255](https://github.com/dashpay/platform/pull/7670) — areas: rs-drive · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 36fa88067a2f54152489609bfdc6827f216e97f9
- [dashpay/platform#7674 fix(drive-abci): schedule checkpoints by block time after a restart](https://github.com/dashpay/platform/pull/7674) — 🔴 CI failing · areas: rs-drive, rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8929679871158efe7e2c82eb78a3360c4943ece3
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1710 fix(dash-spv): drop a \`cfheaders\` the peer was not asked for](https://github.com/dashpay/rust-dashcore/pull/1710) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1719 fix(dash-spv): need the block of a filter that cannot be decoded](https://github.com/dashpay/rust-dashcore/pull/1719) — 🔴 CI failing · areas: dash-spv, key-wallet-manager · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1724 ci: run Linux jobs on self-hosted runners](https://github.com/dashpay/rust-dashcore/pull/1724) — 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/tenderdash#1780 feat(consensus)!: block seeds, a random value released once a block is final](https://github.com/dashpay/tenderdash/pull/1780) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-needs-action"></a>
#### Needs action (3)
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 2 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 2 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/rust-dashcore#1694 fix(dash-spv)!: settle disputed filter headers from the block](https://github.com/dashpay/rust-dashcore/pull/1694) — 2 unresolved (2 CodeRabbit) · 3 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — 1 unresolved (1 CodeRabbit) · 2 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="pastapastapasta-ready-for-human"></a>
#### Ready for human (2)
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 2 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 2 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta-unresolved-comments"></a>
#### Unresolved Comments (3)
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 2 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 2 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/rust-dashcore#1694 fix(dash-spv)!: settle disputed filter headers from the block](https://github.com/dashpay/rust-dashcore/pull/1694) — 2 unresolved (2 CodeRabbit) · 3 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — 1 unresolved (1 CodeRabbit) · 2 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="pastapastapasta-ci-failing"></a>
#### CI Failing (8)
- [dashpay/platform#5610 perf(sdk): verify each block's signature once instead of on every proved response](https://github.com/dashpay/platform/pull/5610) — 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a9a42b2e9bdb851f99c86b9e02610660331fe405
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9953d312681838511898ac0589a00972c43e8461
- [dashpay/platform#7660 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/7660) — 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7fc8d54f89b4c338cbd862744039478eb8aa8316
- [dashpay/platform#7664 fix(drive-abci): stop queries from hanging when a block commits](https://github.com/dashpay/platform/pull/7664) — 🔴 CI failing · areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 62b155c87d9f09f7c8fa3c39f2d100dcc0646e6b
- [dashpay/platform#7674 fix(drive-abci): schedule checkpoints by block time after a restart](https://github.com/dashpay/platform/pull/7674) — 🔴 CI failing · areas: rs-drive, rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8929679871158efe7e2c82eb78a3360c4943ece3
- [dashpay/rust-dashcore#1710 fix(dash-spv): drop a \`cfheaders\` the peer was not asked for](https://github.com/dashpay/rust-dashcore/pull/1710) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1719 fix(dash-spv): need the block of a filter that cannot be decoded](https://github.com/dashpay/rust-dashcore/pull/1719) — 🔴 CI failing · areas: dash-spv, key-wallet-manager · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1724 ci: run Linux jobs on self-hosted runners](https://github.com/dashpay/rust-dashcore/pull/1724) — 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="pastapastapasta-draft"></a>
#### Draft (8)
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 🔴 CI failing · 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7349 feat(platform): explore a Rust consensus engine that matches Tenderdash](https://github.com/dashpay/platform/pull/7349) — ✋ changes requested · 📝 draft · areas: rs-drive-abci, dashmate, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7422 feat(platform)!: run smart contracts on Dash Platform (DashVM)](https://github.com/dashpay/platform/pull/7422) — ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1780 feat(consensus)!: block seeds, a random value released once a block is final](https://github.com/dashpay/tenderdash/pull/1780) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-stale"></a>
#### Stale (9)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 81 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 81 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 27 days stale · 🔴 CI failing · 📝 draft · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 27 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 26 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 26 days old
- [dashpay/tenderdash#1779 ci: run only the bottom and the top of a stack](https://github.com/dashpay/tenderdash/pull/1779) — 2 unresolved (2 bot) · 1 days stale · 🐢 targets ci/tiered-checks · areas: github, fallback
  - Top thread: "✅ **Resolved** at \`12a40ce3\`; see the replies below." — 1 days old
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet, rs-platform-wallet-ffi
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-clean"></a>
#### Clean (3)
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 439f372dae02fec2b3dd697558c3b91f636c87ef
- [dashpay/platform#7670 fix(drive): refuse a startsWith value whose last byte is 255](https://github.com/dashpay/platform/pull/7670) — areas: rs-drive · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 36fa88067a2f54152489609bfdc6827f216e97f9
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="shumkov"></a>
### @shumkov
<a id="shumkov-open"></a>
#### Open (38)
- [dashpay/platform#7526 feat(dashmate): coordinate automatic updates with one Debian host timer](https://github.com/dashpay/platform/pull/7526) — 1 unresolved (1 CodeRabbit) · 0 days stale · 🔴 CI failing · areas: dashmate, github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#7618 test(test-suite): port the identity cases to platform-e2e](https://github.com/dashpay/platform/pull/7618) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · 🐢 targets unified-e2e/02-funding-smoke · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The operator identity fallback also accepts a different BLS public key**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8a647a7617036ed6ac9a4cc041d727c7086956a6
- [dashpay/dash-evo-tool#1361 refactor: spawn backend requests as Send futures](https://github.com/dashpay/dash-evo-tool/pull/1361) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#7535 feat(sdk)!: expose typed 40156 document permission refusal fields to Swift, Kotlin and React Native](https://github.com/dashpay/platform/pull/7535) — 🔴 CI failing · areas: rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 506b697fc789c0043cecaa9d426221bf4a7df9b1
- [dashpay/platform#7540 fix(drive-abci): reserve reference and document reads in check tx](https://github.com/dashpay/platform/pull/7540) — 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 012571ec69bae7d82d6748ff313acd15a5e255d7
- [dashpay/platform#7542 refactor(dpp): own the base structure rules of identity, moderation and fee claim transitions](https://github.com/dashpay/platform/pull/7542) — 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive-abci, dpp · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23dd829ebddb7e4f5ee328b33313f60cf396e8f6
- [dashpay/platform#7544 refactor(dpp): own the base structure rules of contract create and update](https://github.com/dashpay/platform/pull/7544) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr1-dpp-identity-rules · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 538d113919da95fdd453500544bf1751a8975c2f
- [dashpay/platform#7549 feat(sdk)!: check a state transition's structure before sending it](https://github.com/dashpay/platform/pull/7549) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr2-dpp-contract-rules · areas: rs-platform-wallet, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3041f56688b54a8f7af306ce20acfe6dad46ab05
- [dashpay/platform#7550 fix(drive-abci): keep the voting threshold of a local genesis](https://github.com/dashpay/platform/pull/7550) — 🔴 CI failing · areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a0bc125739b7880071acf44f1ca8932f90b0df61
- [dashpay/platform#7551 feat(dashmate): support a single-node local network](https://github.com/dashpay/platform/pull/7551) — 🔴 CI failing · 🐢 targets single-node/local-genesis · areas: dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 277b897419d3cba05a51e97622b85eb91ff7f063
- [dashpay/platform#7552 test(test-suite): run on a single-node network](https://github.com/dashpay/platform/pull/7552) — 🔴 CI failing · 🐢 targets single-node/dashmate · areas: dashmate, github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5dc535f636fdd6cd5d86300e4bf88312b17273b0
- [dashpay/platform#7555 feat(sdk): refuse invalid writes before reading a nonce or signing](https://github.com/dashpay/platform/pull/7555) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr3-sdk-send-check · areas: rs-platform-wallet-ffi, swift-sdk, rust-sdk, js-wasm-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#7564 feat(sdk): check contracts and document properties before signing](https://github.com/dashpay/platform/pull/7564) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr4-sdk-before-signing · areas: rust-sdk, js-wasm-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed cb8569eeae2488696d0a16287c7f29d58abb9681
- [dashpay/platform#7592 refactor(platform-wallet): replace ad-hoc contract and withdrawal checks with the SDK's](https://github.com/dashpay/platform/pull/7592) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr5-sdk-contract-document-checks · areas: rs-platform-wallet, rust-sdk · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7603 test(test-suite): add the platform-e2e runner and its read-only cases](https://github.com/dashpay/platform/pull/7603) — 🔴 CI failing · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7baefdbb207c43f88df4dd4e8cf1f6f0570816db
- [dashpay/platform#7610 test(test-suite): fund platform-e2e identities from a Core faucet and add the write smoke cases](https://github.com/dashpay/platform/pull/7610) — 🔴 CI failing · 🐢 targets unified-e2e/01-runner · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0c38f5d4d3cecff543422e282f8131d55fc46395
- [dashpay/platform#7621 test(test-suite): port the contract, document and batch cases to platform-e2e](https://github.com/dashpay/platform/pull/7621) — 🐢 targets unified-e2e/03-identities · areas: fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7625 test(test-suite): port the index-only and keep-history document cases to platform-e2e](https://github.com/dashpay/platform/pull/7625) — 🐢 targets unified-e2e/04-contracts-documents · areas: fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7629 test(test-suite): port the DPNS and contacts cases to platform-e2e](https://github.com/dashpay/platform/pull/7629) — 🔴 CI failing · 🐢 targets unified-e2e/05-document-features · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8c1cc1bed45c2a60cb8c0e1b2c47e6fe1758807b
- [dashpay/platform#7634 test(test-suite): port the withdrawal cases to platform-e2e](https://github.com/dashpay/platform/pull/7634) — 🔴 CI failing · 🐢 targets unified-e2e/06-dpns-dashpay · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed fce28972b2c4317c497aac95fe70ecf5df66812f
- [dashpay/platform#7637 fix: wire dash-spv freshness checks and quorum history policy](https://github.com/dashpay/platform/pull/7637) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 210dc181332144c18bc174f26727153b7e6586ce
- [dashpay/platform#7640 test(test-suite): port the Core transaction and DAPI stream cases to platform-e2e](https://github.com/dashpay/platform/pull/7640) — 🔴 CI failing · 🐢 targets unified-e2e/07-withdrawals · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 29cc94da284c720920824ad29ff6ddb3f64600df
- [dashpay/platform#7653 build(test-suite): run platform-e2e on devnets and testnet and ship it as an image](https://github.com/dashpay/platform/pull/7653) — 🔴 CI failing · 🐢 targets unified-e2e/08-core-streams · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3324a7bf09c2f724b4d35c3bfae1db76cb4ad3ff
- [dashpay/platform#7654 docs: update the roadmap skill for Roadmap v2](https://github.com/dashpay/platform/pull/7654) — areas: claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f7923f1d7565c94bd5ed36a233c76bd424fba98f
- [dashpay/platform#7658 ci(test-suite): run platform-e2e smoke on pull requests and the full tier nightly](https://github.com/dashpay/platform/pull/7658) — 🔴 CI failing · 🐢 targets unified-e2e/09-remote-image · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0afb3d0741cd90b1e354eb1bec1bae7a8e0cd431
- [dashpay/platform#7661 test(test-suite)!: replace the JavaScript test suite with platform-e2e](https://github.com/dashpay/platform/pull/7661) — 🔴 CI failing · 🐢 targets unified-e2e/10-ci · areas: rust-sdk, dashmate, js-wasm-sdk, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 193b979679a6687825d5745d8327d4862acd23bc
- [dashpay/platform#7717 fix(sdk): make address sync futures Send](https://github.com/dashpay/platform/pull/7717) — 🔴 CI failing · 🐢 targets v5.3-dev · areas: rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 44b9d9a546e83f111bf04e64aa8648a15f33d169
- [dashpay/platform#7718 fix(sdk): make the asset lock proof wait future Send](https://github.com/dashpay/platform/pull/7718) — 🔴 CI failing · 🐢 targets fix/sdk-address-sync-send · areas: rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 089a4e817d04ccd2d7c74d5bd6c89aa2b3c557c3
- [dashpay/platform#7719 fix(platform-wallet): run platform address Sync Now on a runtime worker](https://github.com/dashpay/platform/pull/7719) — 🔴 CI failing · 🐢 targets fix/sdk-asset-lock-wait-send · areas: rs-platform-wallet-ffi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8a348383fcf11bc95360297ede66548642dcc57e
- [dashpay/platform#7731 test: guard SDK and wallet futures against losing Send](https://github.com/dashpay/platform/pull/7731) — 🔴 CI failing · 🐢 targets fix/platform-wallet-address-sync-runtime · areas: rs-platform-wallet, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9aa15c67e14f9e8e238487970a5fd3784f8afa68
- [dashpay/platform#7783 fix(dashmate): stop compressing grpc-web responses at the gateway](https://github.com/dashpay/platform/pull/7783) — 🔴 CI failing · areas: dashmate, rust-dapi, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed bda071bfa08554ddfb4d60502a35ca5f44177960
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1729 fix(dashcore)!: accept one signer for regtest quorums](https://github.com/dashpay/rust-dashcore/pull/1729) — areas: dash-spv, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9e515601a7e9f3a29965f11ce0c8fe11c385340b
- [dashpay/rust-dashcore#1730 fix(dash-spv)!: check quorum commitment bits against members](https://github.com/dashpay/rust-dashcore/pull/1730) — 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="shumkov-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#7526 feat(dashmate): coordinate automatic updates with one Debian host timer](https://github.com/dashpay/platform/pull/7526) — 1 unresolved (1 CodeRabbit) · 0 days stale · 🔴 CI failing · areas: dashmate, github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="shumkov-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#7526 feat(dashmate): coordinate automatic updates with one Debian host timer](https://github.com/dashpay/platform/pull/7526) — 1 unresolved (1 CodeRabbit) · 0 days stale · 🔴 CI failing · areas: dashmate, github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="shumkov-ci-failing"></a>
#### CI Failing (7)
- [dashpay/platform#7535 feat(sdk)!: expose typed 40156 document permission refusal fields to Swift, Kotlin and React Native](https://github.com/dashpay/platform/pull/7535) — 🔴 CI failing · areas: rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 506b697fc789c0043cecaa9d426221bf4a7df9b1
- [dashpay/platform#7540 fix(drive-abci): reserve reference and document reads in check tx](https://github.com/dashpay/platform/pull/7540) — 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 012571ec69bae7d82d6748ff313acd15a5e255d7
- [dashpay/platform#7550 fix(drive-abci): keep the voting threshold of a local genesis](https://github.com/dashpay/platform/pull/7550) — 🔴 CI failing · areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a0bc125739b7880071acf44f1ca8932f90b0df61
- [dashpay/platform#7603 test(test-suite): add the platform-e2e runner and its read-only cases](https://github.com/dashpay/platform/pull/7603) — 🔴 CI failing · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7baefdbb207c43f88df4dd4e8cf1f6f0570816db
- [dashpay/platform#7637 fix: wire dash-spv freshness checks and quorum history policy](https://github.com/dashpay/platform/pull/7637) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 210dc181332144c18bc174f26727153b7e6586ce
- [dashpay/platform#7783 fix(dashmate): stop compressing grpc-web responses at the gateway](https://github.com/dashpay/platform/pull/7783) — 🔴 CI failing · areas: dashmate, rust-dapi, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed bda071bfa08554ddfb4d60502a35ca5f44177960
- [dashpay/rust-dashcore#1730 fix(dash-spv)!: check quorum commitment bits against members](https://github.com/dashpay/rust-dashcore/pull/1730) — 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="shumkov-draft"></a>
#### Draft (3)
- [dashpay/dash-evo-tool#1361 refactor: spawn backend requests as Send futures](https://github.com/dashpay/dash-evo-tool/pull/1361) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-stale"></a>
#### Stale (25)
- [dashpay/platform#7618 test(test-suite): port the identity cases to platform-e2e](https://github.com/dashpay/platform/pull/7618) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · 🐢 targets unified-e2e/02-funding-smoke · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The operator identity fallback also accepts a different BLS public key**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8a647a7617036ed6ac9a4cc041d727c7086956a6
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#7542 refactor(dpp): own the base structure rules of identity, moderation and fee claim transitions](https://github.com/dashpay/platform/pull/7542) — 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive-abci, dpp · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23dd829ebddb7e4f5ee328b33313f60cf396e8f6
- [dashpay/platform#7544 refactor(dpp): own the base structure rules of contract create and update](https://github.com/dashpay/platform/pull/7544) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr1-dpp-identity-rules · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 538d113919da95fdd453500544bf1751a8975c2f
- [dashpay/platform#7549 feat(sdk)!: check a state transition's structure before sending it](https://github.com/dashpay/platform/pull/7549) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr2-dpp-contract-rules · areas: rs-platform-wallet, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3041f56688b54a8f7af306ce20acfe6dad46ab05
- [dashpay/platform#7551 feat(dashmate): support a single-node local network](https://github.com/dashpay/platform/pull/7551) — 🔴 CI failing · 🐢 targets single-node/local-genesis · areas: dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 277b897419d3cba05a51e97622b85eb91ff7f063
- [dashpay/platform#7552 test(test-suite): run on a single-node network](https://github.com/dashpay/platform/pull/7552) — 🔴 CI failing · 🐢 targets single-node/dashmate · areas: dashmate, github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5dc535f636fdd6cd5d86300e4bf88312b17273b0
- [dashpay/platform#7555 feat(sdk): refuse invalid writes before reading a nonce or signing](https://github.com/dashpay/platform/pull/7555) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr3-sdk-send-check · areas: rs-platform-wallet-ffi, swift-sdk, rust-sdk, js-wasm-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#7564 feat(sdk): check contracts and document properties before signing](https://github.com/dashpay/platform/pull/7564) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr4-sdk-before-signing · areas: rust-sdk, js-wasm-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed cb8569eeae2488696d0a16287c7f29d58abb9681
- [dashpay/platform#7592 refactor(platform-wallet): replace ad-hoc contract and withdrawal checks with the SDK's](https://github.com/dashpay/platform/pull/7592) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr5-sdk-contract-document-checks · areas: rs-platform-wallet, rust-sdk · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7610 test(test-suite): fund platform-e2e identities from a Core faucet and add the write smoke cases](https://github.com/dashpay/platform/pull/7610) — 🔴 CI failing · 🐢 targets unified-e2e/01-runner · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0c38f5d4d3cecff543422e282f8131d55fc46395
- [dashpay/platform#7621 test(test-suite): port the contract, document and batch cases to platform-e2e](https://github.com/dashpay/platform/pull/7621) — 🐢 targets unified-e2e/03-identities · areas: fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7625 test(test-suite): port the index-only and keep-history document cases to platform-e2e](https://github.com/dashpay/platform/pull/7625) — 🐢 targets unified-e2e/04-contracts-documents · areas: fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7629 test(test-suite): port the DPNS and contacts cases to platform-e2e](https://github.com/dashpay/platform/pull/7629) — 🔴 CI failing · 🐢 targets unified-e2e/05-document-features · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8c1cc1bed45c2a60cb8c0e1b2c47e6fe1758807b
- [dashpay/platform#7634 test(test-suite): port the withdrawal cases to platform-e2e](https://github.com/dashpay/platform/pull/7634) — 🔴 CI failing · 🐢 targets unified-e2e/06-dpns-dashpay · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed fce28972b2c4317c497aac95fe70ecf5df66812f
- [dashpay/platform#7640 test(test-suite): port the Core transaction and DAPI stream cases to platform-e2e](https://github.com/dashpay/platform/pull/7640) — 🔴 CI failing · 🐢 targets unified-e2e/07-withdrawals · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 29cc94da284c720920824ad29ff6ddb3f64600df
- [dashpay/platform#7653 build(test-suite): run platform-e2e on devnets and testnet and ship it as an image](https://github.com/dashpay/platform/pull/7653) — 🔴 CI failing · 🐢 targets unified-e2e/08-core-streams · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3324a7bf09c2f724b4d35c3bfae1db76cb4ad3ff
- [dashpay/platform#7658 ci(test-suite): run platform-e2e smoke on pull requests and the full tier nightly](https://github.com/dashpay/platform/pull/7658) — 🔴 CI failing · 🐢 targets unified-e2e/09-remote-image · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0afb3d0741cd90b1e354eb1bec1bae7a8e0cd431
- [dashpay/platform#7661 test(test-suite)!: replace the JavaScript test suite with platform-e2e](https://github.com/dashpay/platform/pull/7661) — 🔴 CI failing · 🐢 targets unified-e2e/10-ci · areas: rust-sdk, dashmate, js-wasm-sdk, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 193b979679a6687825d5745d8327d4862acd23bc
- [dashpay/platform#7717 fix(sdk): make address sync futures Send](https://github.com/dashpay/platform/pull/7717) — 🔴 CI failing · 🐢 targets v5.3-dev · areas: rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 44b9d9a546e83f111bf04e64aa8648a15f33d169
- [dashpay/platform#7718 fix(sdk): make the asset lock proof wait future Send](https://github.com/dashpay/platform/pull/7718) — 🔴 CI failing · 🐢 targets fix/sdk-address-sync-send · areas: rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 089a4e817d04ccd2d7c74d5bd6c89aa2b3c557c3
- [dashpay/platform#7719 fix(platform-wallet): run platform address Sync Now on a runtime worker](https://github.com/dashpay/platform/pull/7719) — 🔴 CI failing · 🐢 targets fix/sdk-asset-lock-wait-send · areas: rs-platform-wallet-ffi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8a348383fcf11bc95360297ede66548642dcc57e
- [dashpay/platform#7731 test: guard SDK and wallet futures against losing Send](https://github.com/dashpay/platform/pull/7731) — 🔴 CI failing · 🐢 targets fix/platform-wallet-address-sync-runtime · areas: rs-platform-wallet, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9aa15c67e14f9e8e238487970a5fd3784f8afa68
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback

<a id="shumkov-clean"></a>
#### Clean (2)
- [dashpay/platform#7654 docs: update the roadmap skill for Roadmap v2](https://github.com/dashpay/platform/pull/7654) — areas: claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f7923f1d7565c94bd5ed36a233c76bd424fba98f
- [dashpay/rust-dashcore#1729 fix(dashcore)!: accept one signer for regtest quorums](https://github.com/dashpay/rust-dashcore/pull/1729) — areas: dash-spv, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9e515601a7e9f3a29965f11ce0c8fe11c385340b

<a id="shumkov-ready-for-review"></a>
#### Ready for Review (5)
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — by @PastaPastaPasta · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 439f372dae02fec2b3dd697558c3b91f636c87ef
- [dashpay/platform#7670 fix(drive): refuse a startsWith value whose last byte is 255](https://github.com/dashpay/platform/pull/7670) — by @PastaPastaPasta · areas: rs-drive · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 36fa88067a2f54152489609bfdc6827f216e97f9
- [dashpay/platform#7769 fix(platform-wallet): let an identity be topped up more than five times](https://github.com/dashpay/platform/pull/7769) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — by @ZocoLini · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="hashengineering"></a>
### @HashEngineering
<a id="hashengineering-open"></a>
#### Open (2)
- [dashpay/platform#7558 feat(kotlin-sdk)!: create, unlock and sign for wallets with a BIP-39 passphrase](https://github.com/dashpay/platform/pull/7558) — 8 unresolved (1 CodeRabbit, 7 bot) · 1 days stale · ⚠ merge conflict · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`b0a78b1b\`; see the replies below." — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: kotlin-sdk

<a id="hashengineering-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#7558 feat(kotlin-sdk)!: create, unlock and sign for wallets with a BIP-39 passphrase](https://github.com/dashpay/platform/pull/7558) — 8 unresolved (1 CodeRabbit, 7 bot) · 1 days stale · ⚠ merge conflict · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`b0a78b1b\`; see the replies below." — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="hashengineering-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#7558 feat(kotlin-sdk)!: create, unlock and sign for wallets with a BIP-39 passphrase](https://github.com/dashpay/platform/pull/7558) — 8 unresolved (1 CodeRabbit, 7 bot) · 1 days stale · ⚠ merge conflict · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`b0a78b1b\`; see the replies below." — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="hashengineering-stale"></a>
#### Stale (1)
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: kotlin-sdk

<a id="hashengineering-ready-for-review"></a>
#### Ready for Review (1)
- [dashpay/platform#7769 fix(platform-wallet): let an identity be topped up more than five times](https://github.com/dashpay/platform/pull/7769) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="xdustinface"></a>
### @xdustinface
<a id="xdustinface-open"></a>
#### Open (12)
- [dashpay/rust-dashcore#1375 fix(dash-spv): rank a stalled peer last when routing](https://github.com/dashpay/rust-dashcore/pull/1375) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1586 fix(dash-spv): keep parked InstantSend locks on disconnect](https://github.com/dashpay/rust-dashcore/pull/1586) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1588 fix(dash-spv)!: stop header segments at their target](https://github.com/dashpay/rust-dashcore/pull/1588) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1594 fix(dash-spv)!: request InstantSend locks through the broker](https://github.com/dashpay/rust-dashcore/pull/1594) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1600 fix(key-wallet)!: refuse caller outputs on an asset lock](https://github.com/dashpay/rust-dashcore/pull/1600) — ⚠ merge conflict · 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1602 fix(dash-spv)!: match new scripts against recent committed filters](https://github.com/dashpay/rust-dashcore/pull/1602) — 🔴 CI failing · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet, key-wallet-manager
- [dashpay/rust-dashcore#1643 fix(rpc-json)!: read the masternode address Core 24 hides](https://github.com/dashpay/rust-dashcore/pull/1643) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1644 test: run the dashd tests on Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1644) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 83788142b2b8012ac6ee82b049b22e8ff935f9e9
- [dashpay/rust-dashcore#1726 fix(dash-spv): download unusable stored blocks](https://github.com/dashpay/rust-dashcore/pull/1726) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="xdustinface-needs-action"></a>
#### Needs action (1)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="xdustinface-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="xdustinface-draft"></a>
#### Draft (9)
- [dashpay/rust-dashcore#1375 fix(dash-spv): rank a stalled peer last when routing](https://github.com/dashpay/rust-dashcore/pull/1375) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1586 fix(dash-spv): keep parked InstantSend locks on disconnect](https://github.com/dashpay/rust-dashcore/pull/1586) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1588 fix(dash-spv)!: stop header segments at their target](https://github.com/dashpay/rust-dashcore/pull/1588) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1594 fix(dash-spv)!: request InstantSend locks through the broker](https://github.com/dashpay/rust-dashcore/pull/1594) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1600 fix(key-wallet)!: refuse caller outputs on an asset lock](https://github.com/dashpay/rust-dashcore/pull/1600) — ⚠ merge conflict · 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1602 fix(dash-spv)!: match new scripts against recent committed filters](https://github.com/dashpay/rust-dashcore/pull/1602) — 🔴 CI failing · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1643 fix(rpc-json)!: read the masternode address Core 24 hides](https://github.com/dashpay/rust-dashcore/pull/1643) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1644 test: run the dashd tests on Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1644) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1726 fix(dash-spv): download unusable stored blocks](https://github.com/dashpay/rust-dashcore/pull/1726) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="xdustinface-stale"></a>
#### Stale (1)
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet, key-wallet-manager

<a id="xdustinface-clean"></a>
#### Clean (1)
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 83788142b2b8012ac6ee82b049b22e8ff935f9e9

<a id="xdustinface-ready-for-review"></a>
#### Ready for Review (5)
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: split \`platform\` crypto, del. Core PQ types](https://github.com/dashpay/rust-dashcore/pull/1681) — by @kwvg · areas: key-wallet, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — by @ZocoLini · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — by @PastaPastaPasta · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1714 feat(dashcore-crypto)!: split \`bls\` mod per-&#123;curve,type&#125;, BLS24 support](https://github.com/dashpay/rust-dashcore/pull/1714) — by @kwvg · areas: fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1729 fix(dashcore)!: accept one signer for regtest quorums](https://github.com/dashpay/rust-dashcore/pull/1729) — by @shumkov · areas: dash-spv, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9e515601a7e9f3a29965f11ce0c8fe11c385340b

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
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — by @PastaPastaPasta · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 439f372dae02fec2b3dd697558c3b91f636c87ef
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

<a id="romchornyi"></a>
### @romchornyi
<a id="romchornyi-open"></a>
#### Open (1)
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-draft"></a>
#### Draft (1)
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-ready-for-review"></a>
#### Ready for Review (2)
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7769 fix(platform-wallet): let an identity be topped up more than five times](https://github.com/dashpay/platform/pull/7769) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="bfoss765"></a>
### @bfoss765
<a id="bfoss765-open"></a>
#### Open (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 116 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 116 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 116 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 116 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="bfoss765-draft"></a>
#### Draft (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 116 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 116 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 116 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 116 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="kwvg"></a>
### @kwvg
<a id="kwvg-open"></a>
#### Open (3)
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: split \`platform\` crypto, del. Core PQ types](https://github.com/dashpay/rust-dashcore/pull/1681) — areas: key-wallet, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1714 feat(dashcore-crypto)!: split \`bls\` mod per-&#123;curve,type&#125;, BLS24 support](https://github.com/dashpay/rust-dashcore/pull/1714) — areas: fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/tenderdash#1754 build(deps)!: replace BLS12-381 implementation from \`dashpay/bls-signatures\` with \`dash-pkc\` from \`dashpay/base-sdk\`](https://github.com/dashpay/tenderdash/pull/1754) — ⏸ deferred · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed da9442e63680a3ac01fc20f42f3624b45697a321

<a id="kwvg-deferred"></a>
#### Deferred (1)
- [dashpay/tenderdash#1754 build(deps)!: replace BLS12-381 implementation from \`dashpay/bls-signatures\` with \`dash-pkc\` from \`dashpay/base-sdk\`](https://github.com/dashpay/tenderdash/pull/1754) — ⏸ deferred · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed da9442e63680a3ac01fc20f42f3624b45697a321

<a id="kwvg-clean"></a>
#### Clean (2)
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: split \`platform\` crypto, del. Core PQ types](https://github.com/dashpay/rust-dashcore/pull/1681) — areas: key-wallet, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1714 feat(dashcore-crypto)!: split \`bls\` mod per-&#123;curve,type&#125;, BLS24 support](https://github.com/dashpay/rust-dashcore/pull/1714) — areas: fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

## Methodology
Generated nightly by [pr-hygiene](https://github.com/dashpay/stale_prs_are_bad). A thread counts as "unresolved" when it is open, not outdated, has a comment from someone other than the PR author, and the most recent comment is from a reviewer. **Dirty** = at least one such thread. **Unresolved Comments** = at least one such thread. **Changes Requested** = no unresolved threads but a reviewer's most recent review is CHANGES_REQUESTED (still blocking until someone re-approves or dismisses). **Deferred** = carries a configured deferred label (e.g. `postponed`) — visible but not counted toward unresolved-comment counts. **Stale** = targets a non-default branch OR hasn't been touched in the configured threshold (default 120 days, but clean PRs are never reclassified as stale). **Draft** = the PR is still marked draft on GitHub. **CI failing** = no unresolved comments, no changes-requested, but the latest commit's status check is failing. **Clean** = open, not draft, not deferred, not stale, no unresolved comments, no changes-requested, CI green. **Needs action** further requires changes-requested, merge conflict, or that the reviewer commented more recently than the author last pushed. **Ready for human** counts a person's own PRs that the shared review engine marks `ready-for-human` or `ready-to-merge`; each PR bullet shows the engine's state as `Policy:` with its blockers. **Ready for Review** counts clean PRs (authored by someone else) where this person owes a review: the union of the shared policy's routing (owners and reviewers of every area the changed files fall into, or the repository fallback for files no area claims) and GitHub's explicit review requests. The author is never routed to their own PR, and anyone who has already submitted any review is excluded — their job is done. `⚠ ownership unresolved` marks areas whose roster the policy still lists as open. Configurable via [`https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml`](https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml)—edit defaults there; ownership lives in `policies/`.
