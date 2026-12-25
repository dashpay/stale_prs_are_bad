---
---
# PR Hygiene Report
*Last updated: 2026-12-25 13:06 UTC · commit 4ee32fd*

## Summary
- Open PRs: **221** (27 clean · 35 CI failing · 6 changes requested · 37 unresolved comments · 8 deferred · 38 draft · 70 stale)
- PRs needing author action: **49**
- Total unresolved comments: **202**
- dashpay/platform: **140** open (15 clean · 31 CI failing · 3 changes requested · 17 unresolved comments · 6 deferred · 14 draft · 54 stale) · engine: 35 draft · 7 ready-for-human · 1 ready-to-merge · 17 waiting-author · 11 waiting-bots · 1 waiting-build · 53 waiting-self-review · 15 no verdict
- dashpay/rust-dashcore: **40** open (9 clean · 4 CI failing · 3 changes requested · 7 unresolved comments · 0 deferred · 15 draft · 2 stale) · engine: 15 draft · 2 ready-for-human · 18 waiting-author · 3 waiting-self-review · 2 no verdict
- dashpay/tenderdash: **14** open (2 clean · 0 CI failing · 0 changes requested · 4 unresolved comments · 1 deferred · 4 draft · 3 stale) · engine: 6 draft · 1 ready-for-human · 1 ready-to-merge · 3 waiting-author · 2 waiting-self-review · 1 no verdict
- dashpay/grovedb: **7** open (0 clean · 0 CI failing · 0 changes requested · 0 unresolved comments · 0 deferred · 2 draft · 5 stale) · engine: 2 draft · 5 no verdict
- dashpay/dash-evo-tool: **20** open (1 clean · 0 CI failing · 0 changes requested · 9 unresolved comments · 1 deferred · 3 draft · 6 stale) · engine: 3 draft · 9 waiting-author · 2 waiting-self-review · 6 no verdict

## Scoreboard
_Sort: unresolved-comments desc → needs-action desc → ready-for-review desc. Click any number to jump to the specific PRs it covers._

| Author | Open | Clean | CI failing | Unresolved Comments | Changes Requested | Deferred | Draft | Stale | Needs action | Ready for human | Total Unresolved Comments | Ready for Review | Δ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [@Claudius-Maginificent](#claudius-maginificent) | [47](#claudius-maginificent-open) | [4](#claudius-maginificent-clean) | — | [14](#claudius-maginificent-unresolved-comments) | — | [4](#claudius-maginificent-deferred) | [10](#claudius-maginificent-draft) | [15](#claudius-maginificent-stale) | [15](#claudius-maginificent-needs-action) | [4](#claudius-maginificent-ready-for-human) | [75](#claudius-maginificent-unresolved-comments) | — | ↓ 1 |
| [@PastaPastaPasta](#pastapastapasta) | [37](#pastapastapasta-open) | [4](#pastapastapasta-clean) | [6](#pastapastapasta-ci-failing) | [8](#pastapastapasta-unresolved-comments) | — | — | [9](#pastapastapasta-draft) | [10](#pastapastapasta-stale) | [8](#pastapastapasta-needs-action) | [3](#pastapastapasta-ready-for-human) | [31](#pastapastapasta-unresolved-comments) | — | ↑ 6 |
| [@ZocoLini](#zocolini) | [11](#zocolini-open) | [3](#zocolini-clean) | [1](#zocolini-ci-failing) | [4](#zocolini-unresolved-comments) | [2](#zocolini-changes-requested) | — | [1](#zocolini-draft) | — | [8](#zocolini-needs-action) | [1](#zocolini-ready-for-human) | [7](#zocolini-unresolved-comments) | [13](#zocolini-ready-for-review) | ↑ 6 |
| [@llbartekll](#llbartekll) | [11](#llbartekll-open) | [6](#llbartekll-clean) | — | [4](#llbartekll-unresolved-comments) | — | — | [1](#llbartekll-draft) | — | [4](#llbartekll-needs-action) | [3](#llbartekll-ready-for-human) | [6](#llbartekll-unresolved-comments) | [3](#llbartekll-ready-for-review) | ↑ 4 |
| [@lklimek](#lklimek) | [13](#lklimek-open) | [1](#lklimek-clean) | [1](#lklimek-ci-failing) | [3](#lklimek-unresolved-comments) | [1](#lklimek-changes-requested) | [3](#lklimek-deferred) | [1](#lklimek-draft) | [3](#lklimek-stale) | [6](#lklimek-needs-action) | — | [6](#lklimek-unresolved-comments) | [7](#lklimek-ready-for-review) | ↑ 2 |
| [@QuantumExplorer](#quantumexplorer) | [38](#quantumexplorer-open) | [3](#quantumexplorer-clean) | [19](#quantumexplorer-ci-failing) | [2](#quantumexplorer-unresolved-comments) | — | — | [1](#quantumexplorer-draft) | [13](#quantumexplorer-stale) | [3](#quantumexplorer-needs-action) | — | [60](#quantumexplorer-unresolved-comments) | [6](#quantumexplorer-ready-for-review) | — |
| [@HashEngineering](#hashengineering) | [2](#hashengineering-open) | — | — | [1](#hashengineering-unresolved-comments) | — | — | — | [1](#hashengineering-stale) | [1](#hashengineering-needs-action) | — | [8](#hashengineering-unresolved-comments) | [7](#hashengineering-ready-for-review) | — |
| [@shumkov](#shumkov) | [40](#shumkov-open) | [3](#shumkov-clean) | [8](#shumkov-ci-failing) | [1](#shumkov-unresolved-comments) | — | — | [3](#shumkov-draft) | [25](#shumkov-stale) | [1](#shumkov-needs-action) | [1](#shumkov-ready-for-human) | [2](#shumkov-unresolved-comments) | [6](#shumkov-ready-for-review) | ↓ 1 |
| [@xdustinface](#xdustinface) | [12](#xdustinface-open) | [1](#xdustinface-clean) | — | — | [1](#xdustinface-changes-requested) | — | [9](#xdustinface-draft) | [1](#xdustinface-stale) | [1](#xdustinface-needs-action) | — | — | [5](#xdustinface-ready-for-review) | — |
| [@ktechmidas](#ktechmidas) | [1](#ktechmidas-open) | — | — | — | [1](#ktechmidas-changes-requested) | — | — | — | [1](#ktechmidas-needs-action) | — | — | [3](#ktechmidas-ready-for-review) | — |
| [@DCG-Claude](#dcg-claude) | [3](#dcg-claude-open) | — | — | — | [1](#dcg-claude-changes-requested) | — | — | [2](#dcg-claude-stale) | [1](#dcg-claude-needs-action) | — | — | — | — |
| [@romchornyi](#romchornyi) | [1](#romchornyi-open) | — | — | — | — | — | [1](#romchornyi-draft) | — | — | — | — | [8](#romchornyi-ready-for-review) | ↓ 2 |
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
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 36 days stale · ✋ changes requested · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 36 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat!: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 31 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 31 days old
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 17 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 17 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6682 fix(platform-wallet): pass over a key that cannot sign in a pool purchase](https://github.com/dashpay/platform/pull/6682) — 1 unresolved (1 bot) · 17 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🔴 Blocking: The shielded token-pool test file conflicts with current v5.2-dev**" — 17 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 16 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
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
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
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
#### Needs action (15)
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
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 16 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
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
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-ready-for-human"></a>
#### Ready for human (4)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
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
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 16 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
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
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 36 days stale · ✋ changes requested · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 36 days old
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
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta"></a>
### @PastaPastaPasta
<a id="pastapastapasta-open"></a>
#### Open (37)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state (protocol v15)](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 81 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 81 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7660 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/7660) — 6 unresolved (6 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Adding replay flags breaks existing Rust callers that construct ReplayArgs**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 27 days stale · 📝 draft · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 27 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 26 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 26 days old
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 2 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 2 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#7674 fix(drive-abci): schedule checkpoints by block time after a restart](https://github.com/dashpay/platform/pull/7674) — 3 unresolved (3 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive, rs-drive-abci · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The checkpoint-pruning test can deadlock while probing GroveDB from its tracing callback**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1694 fix(dash-spv)!: settle disputed filter headers from the block](https://github.com/dashpay/rust-dashcore/pull/1694) — 2 unresolved (2 CodeRabbit) · 3 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/platform#7650 fix(swift-sdk): keep each wallet's addresses and coins when a phrase is on two test networks](https://github.com/dashpay/platform/pull/7650) — 2 unresolved (2 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: swift-sdk · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`e98ff849\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1779 ci: run only the bottom and the top of a stack](https://github.com/dashpay/tenderdash/pull/1779) — 2 unresolved (2 bot) · 1 days stale · 🐢 targets ci/tiered-checks · areas: github, fallback
  - Top thread: "✅ **Resolved** at \`12a40ce3\`; see the replies below." — 1 days old
- [dashpay/platform#7664 fix(drive-abci): stop queries from hanging when a block commits](https://github.com/dashpay/platform/pull/7664) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive-abci · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The saturated query error omits the heights that caused the refusal**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 93e763a28c487016d81729fba841e04879aa2234
- [dashpay/platform#7670 fix(drive): refuse a startsWith value whose last byte is 255](https://github.com/dashpay/platform/pull/7670) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: \`startsWith\` prefixes ending in 0xFF behave differently across document and sum queries**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 36fa88067a2f54152489609bfdc6827f216e97f9
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — 1 unresolved (1 CodeRabbit) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 439f372dae02fec2b3dd697558c3b91f636c87ef
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5610 perf(sdk): verify each block's signature once instead of on every proved response](https://github.com/dashpay/platform/pull/5610) — 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a9a42b2e9bdb851f99c86b9e02610660331fe405
- [dashpay/platform#6264 fix(platform-wallet-storage): keep a DashPay contact payable after it rotates its payment xpub](https://github.com/dashpay/platform/pull/6264) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7349 feat(platform): explore a Rust consensus engine that matches Tenderdash](https://github.com/dashpay/platform/pull/7349) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-drive-abci, dashmate, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7422 feat(platform)!: run smart contracts on Dash Platform (DashVM)](https://github.com/dashpay/platform/pull/7422) — ✋ changes requested · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b5cd4e092c13bd14c1e720200392274ccea4a3a7
- [dashpay/platform#7615 feat(platform)!: document properties drawn at random in the next block](https://github.com/dashpay/platform/pull/7615) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7624 ci: let nightly coverage finish on the ARM64 runners](https://github.com/dashpay/platform/pull/7624) — 🔴 CI failing · areas: github · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7646 fix(dashmate): keep refreshing seeds of nodes set up by 5.1.2 and 5.1.3](https://github.com/dashpay/platform/pull/7646) — areas: dashmate, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7677 feat(platform-wallet)!: send and accept DashPay contact requests through a key exchange](https://github.com/dashpay/platform/pull/7677) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f5dd445687b547f4730b20146667ee7d994deb22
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
#### Needs action (8)
- [dashpay/platform#7660 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/7660) — 6 unresolved (6 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Adding replay flags breaks existing Rust callers that construct ReplayArgs**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 2 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 2 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#7674 fix(drive-abci): schedule checkpoints by block time after a restart](https://github.com/dashpay/platform/pull/7674) — 3 unresolved (3 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive, rs-drive-abci · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The checkpoint-pruning test can deadlock while probing GroveDB from its tracing callback**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1694 fix(dash-spv)!: settle disputed filter headers from the block](https://github.com/dashpay/rust-dashcore/pull/1694) — 2 unresolved (2 CodeRabbit) · 3 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/platform#7650 fix(swift-sdk): keep each wallet's addresses and coins when a phrase is on two test networks](https://github.com/dashpay/platform/pull/7650) — 2 unresolved (2 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: swift-sdk · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`e98ff849\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7664 fix(drive-abci): stop queries from hanging when a block commits](https://github.com/dashpay/platform/pull/7664) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive-abci · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The saturated query error omits the heights that caused the refusal**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 93e763a28c487016d81729fba841e04879aa2234
- [dashpay/platform#7670 fix(drive): refuse a startsWith value whose last byte is 255](https://github.com/dashpay/platform/pull/7670) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: \`startsWith\` prefixes ending in 0xFF behave differently across document and sum queries**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 36fa88067a2f54152489609bfdc6827f216e97f9
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — 1 unresolved (1 CodeRabbit) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="pastapastapasta-ready-for-human"></a>
#### Ready for human (3)
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 2 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 2 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#7646 fix(dashmate): keep refreshing seeds of nodes set up by 5.1.2 and 5.1.3](https://github.com/dashpay/platform/pull/7646) — areas: dashmate, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta-unresolved-comments"></a>
#### Unresolved Comments (8)
- [dashpay/platform#7660 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/7660) — 6 unresolved (6 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Adding replay flags breaks existing Rust callers that construct ReplayArgs**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1774 ci: split checks into pull request, push and daily tiers](https://github.com/dashpay/tenderdash/pull/1774) — 3 unresolved (3 bot) · 2 days stale · areas: github, fallback · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: Planner tests do not pin several file-classification branches**" — 2 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#7674 fix(drive-abci): schedule checkpoints by block time after a restart](https://github.com/dashpay/platform/pull/7674) — 3 unresolved (3 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive, rs-drive-abci · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The checkpoint-pruning test can deadlock while probing GroveDB from its tracing callback**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1694 fix(dash-spv)!: settle disputed filter headers from the block](https://github.com/dashpay/rust-dashcore/pull/1694) — 2 unresolved (2 CodeRabbit) · 3 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/platform#7650 fix(swift-sdk): keep each wallet's addresses and coins when a phrase is on two test networks](https://github.com/dashpay/platform/pull/7650) — 2 unresolved (2 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: swift-sdk · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`e98ff849\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7664 fix(drive-abci): stop queries from hanging when a block commits](https://github.com/dashpay/platform/pull/7664) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive-abci · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The saturated query error omits the heights that caused the refusal**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 93e763a28c487016d81729fba841e04879aa2234
- [dashpay/platform#7670 fix(drive): refuse a startsWith value whose last byte is 255](https://github.com/dashpay/platform/pull/7670) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: \`startsWith\` prefixes ending in 0xFF behave differently across document and sum queries**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 36fa88067a2f54152489609bfdc6827f216e97f9
- [dashpay/rust-dashcore#1703 fix(dash-spv): expire a request its peer ignores](https://github.com/dashpay/rust-dashcore/pull/1703) — 1 unresolved (1 CodeRabbit) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="pastapastapasta-ci-failing"></a>
#### CI Failing (6)
- [dashpay/platform#5610 perf(sdk): verify each block's signature once instead of on every proved response](https://github.com/dashpay/platform/pull/5610) — 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a9a42b2e9bdb851f99c86b9e02610660331fe405
- [dashpay/platform#7624 ci: let nightly coverage finish on the ARM64 runners](https://github.com/dashpay/platform/pull/7624) — 🔴 CI failing · areas: github · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7677 feat(platform-wallet)!: send and accept DashPay contact requests through a key exchange](https://github.com/dashpay/platform/pull/7677) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f5dd445687b547f4730b20146667ee7d994deb22
- [dashpay/rust-dashcore#1710 fix(dash-spv): drop a \`cfheaders\` the peer was not asked for](https://github.com/dashpay/rust-dashcore/pull/1710) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1719 fix(dash-spv): need the block of a filter that cannot be decoded](https://github.com/dashpay/rust-dashcore/pull/1719) — 🔴 CI failing · areas: dash-spv, key-wallet-manager · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1724 ci: run Linux jobs on self-hosted runners](https://github.com/dashpay/rust-dashcore/pull/1724) — 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="pastapastapasta-draft"></a>
#### Draft (9)
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6264 fix(platform-wallet-storage): keep a DashPay contact payable after it rotates its payment xpub](https://github.com/dashpay/platform/pull/6264) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7349 feat(platform): explore a Rust consensus engine that matches Tenderdash](https://github.com/dashpay/platform/pull/7349) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-drive-abci, dashmate, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7422 feat(platform)!: run smart contracts on Dash Platform (DashVM)](https://github.com/dashpay/platform/pull/7422) — ✋ changes requested · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1780 feat(consensus)!: block seeds, a random value released once a block is final](https://github.com/dashpay/tenderdash/pull/1780) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-stale"></a>
#### Stale (10)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state (protocol v15)](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 81 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 81 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 27 days stale · 📝 draft · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 27 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 26 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 26 days old
- [dashpay/tenderdash#1779 ci: run only the bottom and the top of a stack](https://github.com/dashpay/tenderdash/pull/1779) — 2 unresolved (2 bot) · 1 days stale · 🐢 targets ci/tiered-checks · areas: github, fallback
  - Top thread: "✅ **Resolved** at \`12a40ce3\`; see the replies below." — 1 days old
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7615 feat(platform)!: document properties drawn at random in the next block](https://github.com/dashpay/platform/pull/7615) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-clean"></a>
#### Clean (4)
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 439f372dae02fec2b3dd697558c3b91f636c87ef
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b5cd4e092c13bd14c1e720200392274ccea4a3a7
- [dashpay/platform#7646 fix(dashmate): keep refreshing seeds of nodes set up by 5.1.2 and 5.1.3](https://github.com/dashpay/platform/pull/7646) — areas: dashmate, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1713 fix(dash-spv)!: end no wait of a new scan with a late report](https://github.com/dashpay/rust-dashcore/pull/1713) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="zocolini"></a>
### @ZocoLini
<a id="zocolini-open"></a>
#### Open (11)
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 3 unresolved (3 CodeRabbit) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 2 days stale · ⚠ merge conflict · 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 4 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 1 unresolved (1 CodeRabbit) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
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
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 3 unresolved (3 CodeRabbit) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 2 days stale · ⚠ merge conflict · 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 4 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 1 unresolved (1 CodeRabbit) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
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
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 3 unresolved (3 CodeRabbit) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 2 days stale · ⚠ merge conflict · 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 4 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 1 unresolved (1 CodeRabbit) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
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
#### Ready for Review (13)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b5cd4e092c13bd14c1e720200392274ccea4a3a7
- [dashpay/platform#7554 fix(platform-wallet): reconcile a resumed asset lock with the state Platform proves](https://github.com/dashpay/platform/pull/7554) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 128c8ea2b9f6ef2f643a4e7358a23514d6664850
- [dashpay/platform#7730 feat(platform-wallet): keep an operation open while another attempt may still execute](https://github.com/dashpay/platform/pull/7730) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7737 fix(platform-wallet): keep payments to a contact within the addresses the contact watches](https://github.com/dashpay/platform/pull/7737) — by @llbartekll · areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7740 fix(platform-wallet): watch 20 addresses for a contact's payments instead of 10](https://github.com/dashpay/platform/pull/7740) — by @llbartekll · areas: rs-platform-wallet · Policy: waiting-bots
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
- [dashpay/rust-dashcore#1730 fix(dash-spv): check quorum commitment bits against members](https://github.com/dashpay/rust-dashcore/pull/1730) — by @shumkov · areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 362b9871f51de7b6f70995d5bef1a55435751a3d

<a id="llbartekll"></a>
### @llbartekll
<a id="llbartekll-open"></a>
#### Open (11)
- [dashpay/platform#7371 feat(kotlin-sdk): list, type and give up on pending operations](https://github.com/dashpay/platform/pull/7371) — 2 unresolved (2 bot) · 1 days stale · areas: kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`b555fdf7\`; see the replies below." — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7706 feat(swift-sdk): offer only the key types the network takes for a new identity key](https://github.com/dashpay/platform/pull/7706) — 2 unresolved (2 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The failed-query fallback can become stale when Rust adds a derivable key type**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5ffdd2ea9cfa6d226f7798a8a700c30080b97136
- [dashpay/platform#7446 feat(sdk): prepare and send an invitation claim as separate steps](https://github.com/dashpay/platform/pull/7446) — 1 unresolved (1 bot) · 2 days stale · areas: rust-sdk · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`e08ff36f\`; see the replies below." — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7702 fix(swift-sdk): list post-quantum Platform addresses in the balance history](https://github.com/dashpay/platform/pull/7702) — 1 unresolved (1 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: The new typed history structs can change C layout without a failing ABI test**" — 0 days old
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#7379 feat(kotlin-sdk): keep pending operations in Room](https://github.com/dashpay/platform/pull/7379) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7554 fix(platform-wallet): reconcile a resumed asset lock with the state Platform proves](https://github.com/dashpay/platform/pull/7554) — areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 128c8ea2b9f6ef2f643a4e7358a23514d6664850
- [dashpay/platform#7709 feat(swift-example-app): send identity credits to a Platform address](https://github.com/dashpay/platform/pull/7709) — areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7d783f016109e51604df3cdab5136d037fc26ad8
- [dashpay/platform#7727 docs(skills): rewrite simulator-control for how sessions drive the simulator](https://github.com/dashpay/platform/pull/7727) — areas: swift-sdk, claude, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7730 feat(platform-wallet): keep an operation open while another attempt may still execute](https://github.com/dashpay/platform/pull/7730) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7737 fix(platform-wallet): keep payments to a contact within the addresses the contact watches](https://github.com/dashpay/platform/pull/7737) — areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7740 fix(platform-wallet): watch 20 addresses for a contact's payments instead of 10](https://github.com/dashpay/platform/pull/7740) — areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="llbartekll-needs-action"></a>
#### Needs action (4)
- [dashpay/platform#7371 feat(kotlin-sdk): list, type and give up on pending operations](https://github.com/dashpay/platform/pull/7371) — 2 unresolved (2 bot) · 1 days stale · areas: kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`b555fdf7\`; see the replies below." — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7706 feat(swift-sdk): offer only the key types the network takes for a new identity key](https://github.com/dashpay/platform/pull/7706) — 2 unresolved (2 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The failed-query fallback can become stale when Rust adds a derivable key type**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5ffdd2ea9cfa6d226f7798a8a700c30080b97136
- [dashpay/platform#7446 feat(sdk): prepare and send an invitation claim as separate steps](https://github.com/dashpay/platform/pull/7446) — 1 unresolved (1 bot) · 2 days stale · areas: rust-sdk · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`e08ff36f\`; see the replies below." — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7702 fix(swift-sdk): list post-quantum Platform addresses in the balance history](https://github.com/dashpay/platform/pull/7702) — 1 unresolved (1 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: The new typed history structs can change C layout without a failing ABI test**" — 0 days old
  - Blocker: All policy requirements are satisfied

<a id="llbartekll-ready-for-human"></a>
#### Ready for human (3)
- [dashpay/platform#7371 feat(kotlin-sdk): list, type and give up on pending operations](https://github.com/dashpay/platform/pull/7371) — 2 unresolved (2 bot) · 1 days stale · areas: kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`b555fdf7\`; see the replies below." — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7446 feat(sdk): prepare and send an invitation claim as separate steps](https://github.com/dashpay/platform/pull/7446) — 1 unresolved (1 bot) · 2 days stale · areas: rust-sdk · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`e08ff36f\`; see the replies below." — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7702 fix(swift-sdk): list post-quantum Platform addresses in the balance history](https://github.com/dashpay/platform/pull/7702) — 1 unresolved (1 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: The new typed history structs can change C layout without a failing ABI test**" — 0 days old
  - Blocker: All policy requirements are satisfied

<a id="llbartekll-unresolved-comments"></a>
#### Unresolved Comments (4)
- [dashpay/platform#7371 feat(kotlin-sdk): list, type and give up on pending operations](https://github.com/dashpay/platform/pull/7371) — 2 unresolved (2 bot) · 1 days stale · areas: kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`b555fdf7\`; see the replies below." — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7706 feat(swift-sdk): offer only the key types the network takes for a new identity key](https://github.com/dashpay/platform/pull/7706) — 2 unresolved (2 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The failed-query fallback can become stale when Rust adds a derivable key type**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5ffdd2ea9cfa6d226f7798a8a700c30080b97136
- [dashpay/platform#7446 feat(sdk): prepare and send an invitation claim as separate steps](https://github.com/dashpay/platform/pull/7446) — 1 unresolved (1 bot) · 2 days stale · areas: rust-sdk · Policy: ready-for-human
  - Top thread: "✅ **Withdrawn** at \`e08ff36f\`; see the replies below." — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7702 fix(swift-sdk): list post-quantum Platform addresses in the balance history](https://github.com/dashpay/platform/pull/7702) — 1 unresolved (1 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-to-merge
  - Top thread: "🟡 Suggestion: The new typed history structs can change C layout without a failing ABI test**" — 0 days old
  - Blocker: All policy requirements are satisfied

<a id="llbartekll-draft"></a>
#### Draft (1)
- [dashpay/platform#7379 feat(kotlin-sdk): keep pending operations in Room](https://github.com/dashpay/platform/pull/7379) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="llbartekll-clean"></a>
#### Clean (6)
- [dashpay/platform#7554 fix(platform-wallet): reconcile a resumed asset lock with the state Platform proves](https://github.com/dashpay/platform/pull/7554) — areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 128c8ea2b9f6ef2f643a4e7358a23514d6664850
- [dashpay/platform#7709 feat(swift-example-app): send identity credits to a Platform address](https://github.com/dashpay/platform/pull/7709) — areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7d783f016109e51604df3cdab5136d037fc26ad8
- [dashpay/platform#7727 docs(skills): rewrite simulator-control for how sessions drive the simulator](https://github.com/dashpay/platform/pull/7727) — areas: swift-sdk, claude, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7730 feat(platform-wallet): keep an operation open while another attempt may still execute](https://github.com/dashpay/platform/pull/7730) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7737 fix(platform-wallet): keep payments to a contact within the addresses the contact watches](https://github.com/dashpay/platform/pull/7737) — areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7740 fix(platform-wallet): watch 20 addresses for a contact's payments instead of 10](https://github.com/dashpay/platform/pull/7740) — areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="llbartekll-ready-for-review"></a>
#### Ready for Review (3)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b5cd4e092c13bd14c1e720200392274ccea4a3a7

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
#### Ready for Review (7)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b5cd4e092c13bd14c1e720200392274ccea4a3a7
- [dashpay/platform#7654 docs: update the roadmap skill for Roadmap v2](https://github.com/dashpay/platform/pull/7654) — by @shumkov · areas: claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f7923f1d7565c94bd5ed36a233c76bd424fba98f
- [dashpay/platform#7727 docs(skills): rewrite simulator-control for how sessions drive the simulator](https://github.com/dashpay/platform/pull/7727) — by @llbartekll · areas: swift-sdk, claude, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7730 feat(platform-wallet): keep an operation open while another attempt may still execute](https://github.com/dashpay/platform/pull/7730) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="quantumexplorer"></a>
### @QuantumExplorer
<a id="quantumexplorer-open"></a>
#### Open (38)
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
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 19 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 19 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 27 days stale · ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 27 days old
- [dashpay/platform#7647 fix(swift-sdk)!: keep each wallet's address rows when a phrase is imported on a second test network](https://github.com/dashpay/platform/pull/7647) — 4 unresolved (4 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: An output without an owner is attached to the first wallet that emits its address**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 49 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 49 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 19 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 19 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 19 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 19 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 19 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 19 days old
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — ⚠ merge conflict · 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#7666 feat(sdk)!: take back an interrupted payment that the network can no longer make](https://github.com/dashpay/platform/pull/7666) — 🔴 CI failing · areas: swift-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 67d50e94134bb7a2597bac36ae384da219a15110
- [dashpay/platform#7667 fix(drive-abci): refuse a key's contract bounds in check tx with the consensus error](https://github.com/dashpay/platform/pull/7667) — 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e7e98adf847fac37f7bdc16461ef0c634aa7db5d
- [dashpay/platform#7682 fix(swift-example-app): scroll the whole wallet screen so every account can be opened](https://github.com/dashpay/platform/pull/7682) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 97538c373271ed360d9134ae1ed3cec4ddc7a896
- [dashpay/platform#7683 feat(platform)!: keep the older DashPay contact requests open at protocol version 16](https://github.com/dashpay/platform/pull/7683) — 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, js-wasm-sdk, system-contracts, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 1bb4c5eede52fa07719604f4dbd5271150b04693
- [dashpay/platform#7684 docs(sdk): parity manifest says Swift Load Identity takes only the voting key](https://github.com/dashpay/platform/pull/7684) — 🔴 CI failing · areas: sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 07d3b225dec45d79835362ba7114e767da69896a
- [dashpay/platform#7685 fix(kotlin-example-app): block screenshots on every screen that shows a secret](https://github.com/dashpay/platform/pull/7685) — 🔴 CI failing · areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed ccd5163ab4665b2841dbf57afb0d5d2849a3e824
- [dashpay/platform#7689 fix(react-native-sdk): fund identities and shield from post-quantum Platform addresses](https://github.com/dashpay/platform/pull/7689) — 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 03bf091024492e26d0a10cbbfc1b92062a593bd9
- [dashpay/platform#7690 feat(platform-wallet): add the classical DashPay keys to an identity that lacks them](https://github.com/dashpay/platform/pull/7690) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f77f5b8d5c2a230e633d37d9bafb45f1b40ca78e
- [dashpay/platform#7697 fix(swift-example-app): keep iOS from offering to save private keys as passwords](https://github.com/dashpay/platform/pull/7697) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f88bec39082597ad75c7f21c31a0f8d45c048638
- [dashpay/platform#7703 fix(sdk): refuse an empty DashPay profile before signing it](https://github.com/dashpay/platform/pull/7703) — 🔴 CI failing · areas: rs-platform-wallet, swift-sdk, rust-sdk, kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3d6f5d12d6286b6c21ec92ae50e5676db33ff9ac
- [dashpay/platform#7704 fix(swift-example-app): expire every copied secret and keep it on the device](https://github.com/dashpay/platform/pull/7704) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 454e5139b2170412c4c5a47d4748e948a071559c
- [dashpay/platform#7705 fix(kotlin-example-app): clear a copied invitation link and recovery phrase](https://github.com/dashpay/platform/pull/7705) — 🔴 CI failing · areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f44e911a20c9bc8f96de44f7144cd804fcd2a63f
- [dashpay/platform#7710 fix: start the token sync in the example apps so token balances follow a transfer](https://github.com/dashpay/platform/pull/7710) — 🔴 CI failing · areas: swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 44d1a06f9bc096846cdad4ad0ebc265a340ec016
- [dashpay/platform#7712 fix(swift-example-app): let every number pad be closed](https://github.com/dashpay/platform/pull/7712) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 1f0c857bc02f9ca8d4fb0cdfd84716549966bc16
- [dashpay/platform#7721 fix(swift-sdk): link a synced token balance to its token](https://github.com/dashpay/platform/pull/7721) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 03cec67a53a588e4a5ce12d8b49f09f25801ce71
- [dashpay/platform#7722 fix(swift-example-app): keep a registration paid from Platform credits in the pending list](https://github.com/dashpay/platform/pull/7722) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c595ef748f130a1341539d7364b8c68bf18d3828
- [dashpay/platform#7725 fix(kotlin-sdk): start a key's new expiry at a date the network takes](https://github.com/dashpay/platform/pull/7725) — 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed d8fe8174a1b7cb2bf0b320ac443c2cd9897a168d
- [dashpay/platform#7729 fix(kotlin-example-app): say how a key repair ended and name external keys](https://github.com/dashpay/platform/pull/7729) — areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a8fc4bb28f51ae7f9ff0b2abe1eed596f69e38fa
- [dashpay/platform#7735 fix(kotlin-example-app): watch the wallet's post-quantum addresses in Live Events](https://github.com/dashpay/platform/pull/7735) — 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 936ef54e51df95587ec823be9f780a155dc7e21a
- [dashpay/platform#7736 fix(swift-example-app): watch the wallet's post-quantum addresses in Live Events](https://github.com/dashpay/platform/pull/7736) — 🔴 CI failing · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 52e5212ac95033a4b4cbb7b734fb64484f5c5bf2
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-needs-action"></a>
#### Needs action (3)
- [dashpay/platform#7647 fix(swift-sdk)!: keep each wallet's address rows when a phrase is imported on a second test network](https://github.com/dashpay/platform/pull/7647) — 4 unresolved (4 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: An output without an owner is attached to the first wallet that emits its address**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 49 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 49 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/platform#7647 fix(swift-sdk)!: keep each wallet's address rows when a phrase is imported on a second test network](https://github.com/dashpay/platform/pull/7647) — 4 unresolved (4 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: An output without an owner is attached to the first wallet that emits its address**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 49 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 49 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="quantumexplorer-ci-failing"></a>
#### CI Failing (19)
- [dashpay/platform#7666 feat(sdk)!: take back an interrupted payment that the network can no longer make](https://github.com/dashpay/platform/pull/7666) — 🔴 CI failing · areas: swift-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 67d50e94134bb7a2597bac36ae384da219a15110
- [dashpay/platform#7667 fix(drive-abci): refuse a key's contract bounds in check tx with the consensus error](https://github.com/dashpay/platform/pull/7667) — 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e7e98adf847fac37f7bdc16461ef0c634aa7db5d
- [dashpay/platform#7682 fix(swift-example-app): scroll the whole wallet screen so every account can be opened](https://github.com/dashpay/platform/pull/7682) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 97538c373271ed360d9134ae1ed3cec4ddc7a896
- [dashpay/platform#7683 feat(platform)!: keep the older DashPay contact requests open at protocol version 16](https://github.com/dashpay/platform/pull/7683) — 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, js-wasm-sdk, system-contracts, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 1bb4c5eede52fa07719604f4dbd5271150b04693
- [dashpay/platform#7684 docs(sdk): parity manifest says Swift Load Identity takes only the voting key](https://github.com/dashpay/platform/pull/7684) — 🔴 CI failing · areas: sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 07d3b225dec45d79835362ba7114e767da69896a
- [dashpay/platform#7685 fix(kotlin-example-app): block screenshots on every screen that shows a secret](https://github.com/dashpay/platform/pull/7685) — 🔴 CI failing · areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed ccd5163ab4665b2841dbf57afb0d5d2849a3e824
- [dashpay/platform#7689 fix(react-native-sdk): fund identities and shield from post-quantum Platform addresses](https://github.com/dashpay/platform/pull/7689) — 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 03bf091024492e26d0a10cbbfc1b92062a593bd9
- [dashpay/platform#7690 feat(platform-wallet): add the classical DashPay keys to an identity that lacks them](https://github.com/dashpay/platform/pull/7690) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f77f5b8d5c2a230e633d37d9bafb45f1b40ca78e
- [dashpay/platform#7697 fix(swift-example-app): keep iOS from offering to save private keys as passwords](https://github.com/dashpay/platform/pull/7697) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f88bec39082597ad75c7f21c31a0f8d45c048638
- [dashpay/platform#7703 fix(sdk): refuse an empty DashPay profile before signing it](https://github.com/dashpay/platform/pull/7703) — 🔴 CI failing · areas: rs-platform-wallet, swift-sdk, rust-sdk, kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3d6f5d12d6286b6c21ec92ae50e5676db33ff9ac
- [dashpay/platform#7704 fix(swift-example-app): expire every copied secret and keep it on the device](https://github.com/dashpay/platform/pull/7704) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 454e5139b2170412c4c5a47d4748e948a071559c
- [dashpay/platform#7705 fix(kotlin-example-app): clear a copied invitation link and recovery phrase](https://github.com/dashpay/platform/pull/7705) — 🔴 CI failing · areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f44e911a20c9bc8f96de44f7144cd804fcd2a63f
- [dashpay/platform#7710 fix: start the token sync in the example apps so token balances follow a transfer](https://github.com/dashpay/platform/pull/7710) — 🔴 CI failing · areas: swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 44d1a06f9bc096846cdad4ad0ebc265a340ec016
- [dashpay/platform#7712 fix(swift-example-app): let every number pad be closed](https://github.com/dashpay/platform/pull/7712) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 1f0c857bc02f9ca8d4fb0cdfd84716549966bc16
- [dashpay/platform#7721 fix(swift-sdk): link a synced token balance to its token](https://github.com/dashpay/platform/pull/7721) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 03cec67a53a588e4a5ce12d8b49f09f25801ce71
- [dashpay/platform#7722 fix(swift-example-app): keep a registration paid from Platform credits in the pending list](https://github.com/dashpay/platform/pull/7722) — 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c595ef748f130a1341539d7364b8c68bf18d3828
- [dashpay/platform#7725 fix(kotlin-sdk): start a key's new expiry at a date the network takes](https://github.com/dashpay/platform/pull/7725) — 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed d8fe8174a1b7cb2bf0b320ac443c2cd9897a168d
- [dashpay/platform#7735 fix(kotlin-example-app): watch the wallet's post-quantum addresses in Live Events](https://github.com/dashpay/platform/pull/7735) — 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 936ef54e51df95587ec823be9f780a155dc7e21a
- [dashpay/platform#7736 fix(swift-example-app): watch the wallet's post-quantum addresses in Live Events](https://github.com/dashpay/platform/pull/7736) — 🔴 CI failing · areas: swift-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 52e5212ac95033a4b4cbb7b734fb64484f5c5bf2

<a id="quantumexplorer-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="quantumexplorer-stale"></a>
#### Stale (13)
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
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 19 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 19 days old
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

<a id="quantumexplorer-clean"></a>
#### Clean (3)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#7729 fix(kotlin-example-app): say how a key repair ended and name external keys](https://github.com/dashpay/platform/pull/7729) — areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a8fc4bb28f51ae7f9ff0b2abe1eed596f69e38fa
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-ready-for-review"></a>
#### Ready for Review (6)
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — by @PastaPastaPasta · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 439f372dae02fec2b3dd697558c3b91f636c87ef
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b5cd4e092c13bd14c1e720200392274ccea4a3a7
- [dashpay/platform#7646 fix(dashmate): keep refreshing seeds of nodes set up by 5.1.2 and 5.1.3](https://github.com/dashpay/platform/pull/7646) — by @PastaPastaPasta · areas: dashmate, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7654 docs: update the roadmap skill for Roadmap v2](https://github.com/dashpay/platform/pull/7654) — by @shumkov · areas: claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f7923f1d7565c94bd5ed36a233c76bd424fba98f
- [dashpay/platform#7727 docs(skills): rewrite simulator-control for how sessions drive the simulator](https://github.com/dashpay/platform/pull/7727) — by @llbartekll · areas: swift-sdk, claude, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1714 feat(dashcore-crypto)!: split \`bls\` mod per-&#123;curve,type&#125;, BLS24 support](https://github.com/dashpay/rust-dashcore/pull/1714) — by @kwvg · areas: fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="hashengineering"></a>
### @HashEngineering
<a id="hashengineering-open"></a>
#### Open (2)
- [dashpay/platform#7558 feat(kotlin-sdk)!: create, unlock and sign for wallets with a BIP-39 passphrase](https://github.com/dashpay/platform/pull/7558) — 8 unresolved (1 CodeRabbit, 7 bot) · 1 days stale · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`b0a78b1b\`; see the replies below." — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: kotlin-sdk

<a id="hashengineering-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#7558 feat(kotlin-sdk)!: create, unlock and sign for wallets with a BIP-39 passphrase](https://github.com/dashpay/platform/pull/7558) — 8 unresolved (1 CodeRabbit, 7 bot) · 1 days stale · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`b0a78b1b\`; see the replies below." — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="hashengineering-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#7558 feat(kotlin-sdk)!: create, unlock and sign for wallets with a BIP-39 passphrase](https://github.com/dashpay/platform/pull/7558) — 8 unresolved (1 CodeRabbit, 7 bot) · 1 days stale · 🔴 CI failing · areas: kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`b0a78b1b\`; see the replies below." — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="hashengineering-stale"></a>
#### Stale (1)
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: kotlin-sdk

<a id="hashengineering-ready-for-review"></a>
#### Ready for Review (7)
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b5cd4e092c13bd14c1e720200392274ccea4a3a7
- [dashpay/platform#7554 fix(platform-wallet): reconcile a resumed asset lock with the state Platform proves](https://github.com/dashpay/platform/pull/7554) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 128c8ea2b9f6ef2f643a4e7358a23514d6664850
- [dashpay/platform#7729 fix(kotlin-example-app): say how a key repair ended and name external keys](https://github.com/dashpay/platform/pull/7729) — by @QuantumExplorer · areas: kotlin-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a8fc4bb28f51ae7f9ff0b2abe1eed596f69e38fa
- [dashpay/platform#7730 feat(platform-wallet): keep an operation open while another attempt may still execute](https://github.com/dashpay/platform/pull/7730) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7737 fix(platform-wallet): keep payments to a contact within the addresses the contact watches](https://github.com/dashpay/platform/pull/7737) — by @llbartekll · areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7740 fix(platform-wallet): watch 20 addresses for a contact's payments instead of 10](https://github.com/dashpay/platform/pull/7740) — by @llbartekll · areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="shumkov"></a>
### @shumkov
<a id="shumkov-open"></a>
#### Open (40)
- [dashpay/platform#7526 feat(dashmate): coordinate automatic updates with one Debian host timer](https://github.com/dashpay/platform/pull/7526) — 1 unresolved (1 CodeRabbit) · 0 days stale · 🔴 CI failing · areas: dashmate, github, fallback · Policy: waiting-bots
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 0 days old
  - Blocker: thepastaclaw has not reported for the current head
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#7618 test(test-suite): port the identity cases to platform-e2e](https://github.com/dashpay/platform/pull/7618) — 1 unresolved (1 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets unified-e2e/02-funding-smoke · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Masternodes with zero operator reward are checked without their operator identity**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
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
- [dashpay/platform#7551 feat(dashmate): support a single-node local network](https://github.com/dashpay/platform/pull/7551) — 🔴 CI failing · 🐢 targets single-node/local-genesis · areas: dashmate, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7552 test(test-suite): run on a single-node network](https://github.com/dashpay/platform/pull/7552) — 🔴 CI failing · 🐢 targets single-node/dashmate · areas: dashmate, github, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7555 feat(sdk): refuse invalid writes before reading a nonce or signing](https://github.com/dashpay/platform/pull/7555) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr3-sdk-send-check · areas: rs-platform-wallet-ffi, swift-sdk, rust-sdk, js-wasm-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#7564 feat(sdk): check contracts and document properties before signing](https://github.com/dashpay/platform/pull/7564) — 🐢 targets sdk-pre-val-pr4-sdk-before-signing · areas: rust-sdk, js-wasm-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed cb8569eeae2488696d0a16287c7f29d58abb9681
- [dashpay/platform#7592 refactor(platform-wallet): replace ad-hoc contract and withdrawal checks with the SDK's](https://github.com/dashpay/platform/pull/7592) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr5-sdk-contract-document-checks · areas: rs-platform-wallet, rust-sdk · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7603 test(test-suite): add the platform-e2e runner and its read-only cases](https://github.com/dashpay/platform/pull/7603) — 🔴 CI failing · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7baefdbb207c43f88df4dd4e8cf1f6f0570816db
- [dashpay/platform#7604 build: bump rust-dashcore to f161db86](https://github.com/dashpay/platform/pull/7604) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7606 ci: run full CI on release PRs and gate stable releases](https://github.com/dashpay/platform/pull/7606) — 🔴 CI failing · areas: github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed bc3a3a58b5603690660e7736a5b7ba73e214b562
- [dashpay/platform#7610 test(test-suite): fund platform-e2e identities from a Core faucet and add the write smoke cases](https://github.com/dashpay/platform/pull/7610) — 🔴 CI failing · 🐢 targets unified-e2e/01-runner · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0c38f5d4d3cecff543422e282f8131d55fc46395
- [dashpay/platform#7621 test(test-suite): port the contract, document and batch cases to platform-e2e](https://github.com/dashpay/platform/pull/7621) — 🔴 CI failing · 🐢 targets unified-e2e/03-identities · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed fb4bec7acfe311806df5a857bcad8fe75b46908f
- [dashpay/platform#7625 test(test-suite): port the index-only and keep-history document cases to platform-e2e](https://github.com/dashpay/platform/pull/7625) — 🔴 CI failing · 🐢 targets unified-e2e/04-contracts-documents · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c397f0346103a0060a6f826e93ecedcf2a7f0d22
- [dashpay/platform#7629 test(test-suite): port the DPNS and contacts cases to platform-e2e](https://github.com/dashpay/platform/pull/7629) — 🔴 CI failing · 🐢 targets unified-e2e/05-document-features · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8679f4a31e810482485177e2b159d679d343cfe2
- [dashpay/platform#7634 test(test-suite): port the withdrawal cases to platform-e2e](https://github.com/dashpay/platform/pull/7634) — 🔴 CI failing · 🐢 targets unified-e2e/06-dpns-dashpay · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f87514bb09c879ddec9fa7497c080e72e7afaca8
- [dashpay/platform#7637 fix: wire dash-spv freshness checks and quorum history policy](https://github.com/dashpay/platform/pull/7637) — 🔴 CI failing · 🐢 targets spv-freshness-repin · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7640 test(test-suite): port the Core transaction and DAPI stream cases to platform-e2e](https://github.com/dashpay/platform/pull/7640) — 🔴 CI failing · 🐢 targets unified-e2e/07-withdrawals · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 49ecaa66d5c7f95280a200a92f6002560143a0a3
- [dashpay/platform#7653 build(test-suite): run platform-e2e on devnets and testnet and ship it as an image](https://github.com/dashpay/platform/pull/7653) — 🔴 CI failing · 🐢 targets unified-e2e/08-core-streams · areas: github, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7654 docs: update the roadmap skill for Roadmap v2](https://github.com/dashpay/platform/pull/7654) — areas: claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f7923f1d7565c94bd5ed36a233c76bd424fba98f
- [dashpay/platform#7658 ci(test-suite): run platform-e2e smoke on pull requests and the full tier nightly](https://github.com/dashpay/platform/pull/7658) — 🔴 CI failing · 🐢 targets unified-e2e/09-remote-image · areas: github, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7659 test(drive): hold withdrawal documents to their triggers through the bindings](https://github.com/dashpay/platform/pull/7659) — 🔴 CI failing · areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5d5c43032470fe5da5ab794aaf1d6cb0861f0162
- [dashpay/platform#7661 test(test-suite)!: replace the JavaScript test suite with platform-e2e](https://github.com/dashpay/platform/pull/7661) — 🔴 CI failing · 🐢 targets unified-e2e/10-ci · areas: rust-sdk, js-wasm-sdk, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed d498e72432c8956862e8fdedc743688694ec0bd9
- [dashpay/platform#7662 fix(rs-dapi): send the chain lock alone on the block header stream](https://github.com/dashpay/platform/pull/7662) — 🔴 CI failing · areas: rust-dapi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 29c4e0e78c2bdffe85e2cc9cdbea34313e9f4979
- [dashpay/platform#7717 fix(sdk): make address sync futures Send](https://github.com/dashpay/platform/pull/7717) — 🔴 CI failing · 📝 draft · areas: rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7718 fix(sdk): make the asset lock proof wait future Send](https://github.com/dashpay/platform/pull/7718) — 🔴 CI failing · 📝 draft · 🐢 targets fix/sdk-address-sync-send · areas: rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7719 fix(platform-wallet): run platform address Sync Now on a runtime worker](https://github.com/dashpay/platform/pull/7719) — 🔴 CI failing · 📝 draft · 🐢 targets fix/sdk-asset-lock-wait-send · areas: rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7731 test: guard SDK and wallet futures against losing Send](https://github.com/dashpay/platform/pull/7731) — 🔴 CI failing · 📝 draft · 🐢 targets fix/platform-wallet-address-sync-runtime · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1729 fix(dashcore)!: accept one signer for regtest quorums](https://github.com/dashpay/rust-dashcore/pull/1729) — areas: dash-spv, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9e515601a7e9f3a29965f11ce0c8fe11c385340b
- [dashpay/rust-dashcore#1730 fix(dash-spv): check quorum commitment bits against members](https://github.com/dashpay/rust-dashcore/pull/1730) — areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 362b9871f51de7b6f70995d5bef1a55435751a3d

<a id="shumkov-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#7526 feat(dashmate): coordinate automatic updates with one Debian host timer](https://github.com/dashpay/platform/pull/7526) — 1 unresolved (1 CodeRabbit) · 0 days stale · 🔴 CI failing · areas: dashmate, github, fallback · Policy: waiting-bots
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 0 days old
  - Blocker: thepastaclaw has not reported for the current head
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="shumkov-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/platform#7604 build: bump rust-dashcore to f161db86](https://github.com/dashpay/platform/pull/7604) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="shumkov-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#7526 feat(dashmate): coordinate automatic updates with one Debian host timer](https://github.com/dashpay/platform/pull/7526) — 1 unresolved (1 CodeRabbit) · 0 days stale · 🔴 CI failing · areas: dashmate, github, fallback · Policy: waiting-bots
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 0 days old
  - Blocker: thepastaclaw has not reported for the current head
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="shumkov-ci-failing"></a>
#### CI Failing (8)
- [dashpay/platform#7535 feat(sdk)!: expose typed 40156 document permission refusal fields to Swift, Kotlin and React Native](https://github.com/dashpay/platform/pull/7535) — 🔴 CI failing · areas: rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 506b697fc789c0043cecaa9d426221bf4a7df9b1
- [dashpay/platform#7540 fix(drive-abci): reserve reference and document reads in check tx](https://github.com/dashpay/platform/pull/7540) — 🔴 CI failing · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 012571ec69bae7d82d6748ff313acd15a5e255d7
- [dashpay/platform#7550 fix(drive-abci): keep the voting threshold of a local genesis](https://github.com/dashpay/platform/pull/7550) — 🔴 CI failing · areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed a0bc125739b7880071acf44f1ca8932f90b0df61
- [dashpay/platform#7603 test(test-suite): add the platform-e2e runner and its read-only cases](https://github.com/dashpay/platform/pull/7603) — 🔴 CI failing · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7baefdbb207c43f88df4dd4e8cf1f6f0570816db
- [dashpay/platform#7604 build: bump rust-dashcore to f161db86](https://github.com/dashpay/platform/pull/7604) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7606 ci: run full CI on release PRs and gate stable releases](https://github.com/dashpay/platform/pull/7606) — 🔴 CI failing · areas: github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed bc3a3a58b5603690660e7736a5b7ba73e214b562
- [dashpay/platform#7659 test(drive): hold withdrawal documents to their triggers through the bindings](https://github.com/dashpay/platform/pull/7659) — 🔴 CI failing · areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5d5c43032470fe5da5ab794aaf1d6cb0861f0162
- [dashpay/platform#7662 fix(rs-dapi): send the chain lock alone on the block header stream](https://github.com/dashpay/platform/pull/7662) — 🔴 CI failing · areas: rust-dapi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 29c4e0e78c2bdffe85e2cc9cdbea34313e9f4979

<a id="shumkov-draft"></a>
#### Draft (3)
- [dashpay/platform#7717 fix(sdk): make address sync futures Send](https://github.com/dashpay/platform/pull/7717) — 🔴 CI failing · 📝 draft · areas: rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-stale"></a>
#### Stale (25)
- [dashpay/platform#7618 test(test-suite): port the identity cases to platform-e2e](https://github.com/dashpay/platform/pull/7618) — 1 unresolved (1 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets unified-e2e/02-funding-smoke · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Masternodes with zero operator reward are checked without their operator identity**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#7542 refactor(dpp): own the base structure rules of identity, moderation and fee claim transitions](https://github.com/dashpay/platform/pull/7542) — 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive-abci, dpp · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23dd829ebddb7e4f5ee328b33313f60cf396e8f6
- [dashpay/platform#7544 refactor(dpp): own the base structure rules of contract create and update](https://github.com/dashpay/platform/pull/7544) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr1-dpp-identity-rules · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 538d113919da95fdd453500544bf1751a8975c2f
- [dashpay/platform#7549 feat(sdk)!: check a state transition's structure before sending it](https://github.com/dashpay/platform/pull/7549) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr2-dpp-contract-rules · areas: rs-platform-wallet, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 3041f56688b54a8f7af306ce20acfe6dad46ab05
- [dashpay/platform#7551 feat(dashmate): support a single-node local network](https://github.com/dashpay/platform/pull/7551) — 🔴 CI failing · 🐢 targets single-node/local-genesis · areas: dashmate, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7552 test(test-suite): run on a single-node network](https://github.com/dashpay/platform/pull/7552) — 🔴 CI failing · 🐢 targets single-node/dashmate · areas: dashmate, github, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7555 feat(sdk): refuse invalid writes before reading a nonce or signing](https://github.com/dashpay/platform/pull/7555) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr3-sdk-send-check · areas: rs-platform-wallet-ffi, swift-sdk, rust-sdk, js-wasm-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#7564 feat(sdk): check contracts and document properties before signing](https://github.com/dashpay/platform/pull/7564) — 🐢 targets sdk-pre-val-pr4-sdk-before-signing · areas: rust-sdk, js-wasm-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed cb8569eeae2488696d0a16287c7f29d58abb9681
- [dashpay/platform#7592 refactor(platform-wallet): replace ad-hoc contract and withdrawal checks with the SDK's](https://github.com/dashpay/platform/pull/7592) — 🔴 CI failing · 🐢 targets sdk-pre-val-pr5-sdk-contract-document-checks · areas: rs-platform-wallet, rust-sdk · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7610 test(test-suite): fund platform-e2e identities from a Core faucet and add the write smoke cases](https://github.com/dashpay/platform/pull/7610) — 🔴 CI failing · 🐢 targets unified-e2e/01-runner · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0c38f5d4d3cecff543422e282f8131d55fc46395
- [dashpay/platform#7621 test(test-suite): port the contract, document and batch cases to platform-e2e](https://github.com/dashpay/platform/pull/7621) — 🔴 CI failing · 🐢 targets unified-e2e/03-identities · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed fb4bec7acfe311806df5a857bcad8fe75b46908f
- [dashpay/platform#7625 test(test-suite): port the index-only and keep-history document cases to platform-e2e](https://github.com/dashpay/platform/pull/7625) — 🔴 CI failing · 🐢 targets unified-e2e/04-contracts-documents · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c397f0346103a0060a6f826e93ecedcf2a7f0d22
- [dashpay/platform#7629 test(test-suite): port the DPNS and contacts cases to platform-e2e](https://github.com/dashpay/platform/pull/7629) — 🔴 CI failing · 🐢 targets unified-e2e/05-document-features · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8679f4a31e810482485177e2b159d679d343cfe2
- [dashpay/platform#7634 test(test-suite): port the withdrawal cases to platform-e2e](https://github.com/dashpay/platform/pull/7634) — 🔴 CI failing · 🐢 targets unified-e2e/06-dpns-dashpay · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f87514bb09c879ddec9fa7497c080e72e7afaca8
- [dashpay/platform#7637 fix: wire dash-spv freshness checks and quorum history policy](https://github.com/dashpay/platform/pull/7637) — 🔴 CI failing · 🐢 targets spv-freshness-repin · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7640 test(test-suite): port the Core transaction and DAPI stream cases to platform-e2e](https://github.com/dashpay/platform/pull/7640) — 🔴 CI failing · 🐢 targets unified-e2e/07-withdrawals · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 49ecaa66d5c7f95280a200a92f6002560143a0a3
- [dashpay/platform#7653 build(test-suite): run platform-e2e on devnets and testnet and ship it as an image](https://github.com/dashpay/platform/pull/7653) — 🔴 CI failing · 🐢 targets unified-e2e/08-core-streams · areas: github, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7658 ci(test-suite): run platform-e2e smoke on pull requests and the full tier nightly](https://github.com/dashpay/platform/pull/7658) — 🔴 CI failing · 🐢 targets unified-e2e/09-remote-image · areas: github, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7661 test(test-suite)!: replace the JavaScript test suite with platform-e2e](https://github.com/dashpay/platform/pull/7661) — 🔴 CI failing · 🐢 targets unified-e2e/10-ci · areas: rust-sdk, js-wasm-sdk, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed d498e72432c8956862e8fdedc743688694ec0bd9
- [dashpay/platform#7718 fix(sdk): make the asset lock proof wait future Send](https://github.com/dashpay/platform/pull/7718) — 🔴 CI failing · 📝 draft · 🐢 targets fix/sdk-address-sync-send · areas: rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7719 fix(platform-wallet): run platform address Sync Now on a runtime worker](https://github.com/dashpay/platform/pull/7719) — 🔴 CI failing · 📝 draft · 🐢 targets fix/sdk-asset-lock-wait-send · areas: rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7731 test: guard SDK and wallet futures against losing Send](https://github.com/dashpay/platform/pull/7731) — 🔴 CI failing · 📝 draft · 🐢 targets fix/platform-wallet-address-sync-runtime · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback

<a id="shumkov-clean"></a>
#### Clean (3)
- [dashpay/platform#7654 docs: update the roadmap skill for Roadmap v2](https://github.com/dashpay/platform/pull/7654) — areas: claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f7923f1d7565c94bd5ed36a233c76bd424fba98f
- [dashpay/rust-dashcore#1729 fix(dashcore)!: accept one signer for regtest quorums](https://github.com/dashpay/rust-dashcore/pull/1729) — areas: dash-spv, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 9e515601a7e9f3a29965f11ce0c8fe11c385340b
- [dashpay/rust-dashcore#1730 fix(dash-spv): check quorum commitment bits against members](https://github.com/dashpay/rust-dashcore/pull/1730) — areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 362b9871f51de7b6f70995d5bef1a55435751a3d

<a id="shumkov-ready-for-review"></a>
#### Ready for Review (6)
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — by @PastaPastaPasta · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 439f372dae02fec2b3dd697558c3b91f636c87ef
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b5cd4e092c13bd14c1e720200392274ccea4a3a7
- [dashpay/platform#7646 fix(dashmate): keep refreshing seeds of nodes set up by 5.1.2 and 5.1.3](https://github.com/dashpay/platform/pull/7646) — by @PastaPastaPasta · areas: dashmate, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7727 docs(skills): rewrite simulator-control for how sessions drive the simulator](https://github.com/dashpay/platform/pull/7727) — by @llbartekll · areas: swift-sdk, claude, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — by @ZocoLini · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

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
#### Ready for Review (3)
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — by @PastaPastaPasta · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 439f372dae02fec2b3dd697558c3b91f636c87ef
- [dashpay/platform#7646 fix(dashmate): keep refreshing seeds of nodes set up by 5.1.2 and 5.1.3](https://github.com/dashpay/platform/pull/7646) — by @PastaPastaPasta · areas: dashmate, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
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
#### Ready for Review (8)
- [dashpay/platform#7363 fix(platform-wallet): keep a tracked masternode's list entry and owner key current](https://github.com/dashpay/platform/pull/7363) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7475 refactor(platform-wallet)!: make a stored change mean a committed one](https://github.com/dashpay/platform/pull/7475) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b5cd4e092c13bd14c1e720200392274ccea4a3a7
- [dashpay/platform#7554 fix(platform-wallet): reconcile a resumed asset lock with the state Platform proves](https://github.com/dashpay/platform/pull/7554) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 128c8ea2b9f6ef2f643a4e7358a23514d6664850
- [dashpay/platform#7709 feat(swift-example-app): send identity credits to a Platform address](https://github.com/dashpay/platform/pull/7709) — by @llbartekll · areas: swift-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 7d783f016109e51604df3cdab5136d037fc26ad8
- [dashpay/platform#7727 docs(skills): rewrite simulator-control for how sessions drive the simulator](https://github.com/dashpay/platform/pull/7727) — by @llbartekll · areas: swift-sdk, claude, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7730 feat(platform-wallet): keep an operation open while another attempt may still execute](https://github.com/dashpay/platform/pull/7730) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7737 fix(platform-wallet): keep payments to a contact within the addresses the contact watches](https://github.com/dashpay/platform/pull/7737) — by @llbartekll · areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7740 fix(platform-wallet): watch 20 addresses for a contact's payments instead of 10](https://github.com/dashpay/platform/pull/7740) — by @llbartekll · areas: rs-platform-wallet · Policy: waiting-bots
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
