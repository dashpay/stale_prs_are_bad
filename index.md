---
---
# PR Hygiene Report
*Last updated: 2026-12-22 06:32 UTC · commit 4ee32fd*

## Summary
- Open PRs: **195** (34 clean · 4 CI failing · 9 changes requested · 30 unresolved comments · 9 deferred · 42 draft · 67 stale)
- PRs needing author action: **47**
- Total unresolved comments: **256**
- dashpay/platform: **119** open (20 clean · 4 CI failing · 5 changes requested · 14 unresolved comments · 6 deferred · 22 draft · 48 stale) · engine: 39 draft · 14 ready-for-human · 1 ready-to-merge · 16 waiting-author · 2 waiting-bots · 11 waiting-build · 10 waiting-self-review · 26 no verdict
- dashpay/rust-dashcore: **32** open (6 clean · 0 CI failing · 4 changes requested · 5 unresolved comments · 0 deferred · 15 draft · 2 stale) · engine: 15 draft · 3 ready-for-human · 12 waiting-author · 2 no verdict
- dashpay/tenderdash: **16** open (6 clean · 0 CI failing · 0 changes requested · 2 unresolved comments · 1 deferred · 1 draft · 6 stale) · engine: 4 draft · 5 ready-for-human · 2 ready-to-merge · 2 waiting-author · 3 waiting-self-review
- dashpay/grovedb: **8** open (1 clean · 0 CI failing · 0 changes requested · 0 unresolved comments · 0 deferred · 2 draft · 5 stale) · engine: 2 draft · 1 ready-for-human · 5 no verdict
- dashpay/dash-evo-tool: **20** open (1 clean · 0 CI failing · 0 changes requested · 9 unresolved comments · 2 deferred · 2 draft · 6 stale) · engine: 3 draft · 9 waiting-author · 2 waiting-self-review · 6 no verdict

## Scoreboard
_Sort: unresolved-comments desc → needs-action desc → ready-for-review desc. Click any number to jump to the specific PRs it covers._

| Author | Open | Clean | CI failing | Unresolved Comments | Changes Requested | Deferred | Draft | Stale | Needs action | Ready for human | Total Unresolved Comments | Ready for Review | Δ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [@Claudius-Maginificent](#claudius-maginificent) | [50](#claudius-maginificent-open) | [5](#claudius-maginificent-clean) | — | [15](#claudius-maginificent-unresolved-comments) | — | [5](#claudius-maginificent-deferred) | [5](#claudius-maginificent-draft) | [20](#claudius-maginificent-stale) | [15](#claudius-maginificent-needs-action) | [8](#claudius-maginificent-ready-for-human) | [87](#claudius-maginificent-unresolved-comments) | — | — |
| [@ZocoLini](#zocolini) | [11](#zocolini-open) | [5](#zocolini-clean) | — | [4](#zocolini-unresolved-comments) | [2](#zocolini-changes-requested) | — | — | — | [6](#zocolini-needs-action) | [2](#zocolini-ready-for-human) | [7](#zocolini-unresolved-comments) | [10](#zocolini-ready-for-review) | ↓ 1 |
| [@lklimek](#lklimek) | [16](#lklimek-open) | [2](#lklimek-clean) | [1](#lklimek-ci-failing) | [3](#lklimek-unresolved-comments) | — | [3](#lklimek-deferred) | [2](#lklimek-draft) | [5](#lklimek-stale) | [4](#lklimek-needs-action) | — | [7](#lklimek-unresolved-comments) | [8](#lklimek-ready-for-review) | ↓ 3 |
| [@romchornyi](#romchornyi) | [13](#romchornyi-open) | [4](#romchornyi-clean) | — | [2](#romchornyi-unresolved-comments) | — | — | [3](#romchornyi-draft) | [4](#romchornyi-stale) | [6](#romchornyi-needs-action) | [4](#romchornyi-ready-for-human) | [47](#romchornyi-unresolved-comments) | [8](#romchornyi-ready-for-review) | ↑ 5 |
| [@QuantumExplorer](#quantumexplorer) | [20](#quantumexplorer-open) | [2](#quantumexplorer-clean) | — | [2](#quantumexplorer-unresolved-comments) | [1](#quantumexplorer-changes-requested) | — | [1](#quantumexplorer-draft) | [14](#quantumexplorer-stale) | [4](#quantumexplorer-needs-action) | — | [60](#quantumexplorer-unresolved-comments) | [12](#quantumexplorer-ready-for-review) | — |
| [@llbartekll](#llbartekll) | [8](#llbartekll-open) | [4](#llbartekll-clean) | [1](#llbartekll-ci-failing) | [1](#llbartekll-unresolved-comments) | [1](#llbartekll-changes-requested) | — | [1](#llbartekll-draft) | — | [4](#llbartekll-needs-action) | [5](#llbartekll-ready-for-human) | [1](#llbartekll-unresolved-comments) | [6](#llbartekll-ready-for-review) | ↑ 3 |
| [@shumkov](#shumkov) | [17](#shumkov-open) | [4](#shumkov-clean) | — | [1](#shumkov-unresolved-comments) | — | — | [3](#shumkov-draft) | [9](#shumkov-stale) | [1](#shumkov-needs-action) | [1](#shumkov-ready-for-human) | [4](#shumkov-unresolved-comments) | [15](#shumkov-ready-for-review) | — |
| [@HashEngineering](#hashengineering) | [6](#hashengineering-open) | — | — | [1](#hashengineering-unresolved-comments) | — | — | [3](#hashengineering-draft) | [2](#hashengineering-stale) | [1](#hashengineering-needs-action) | — | [10](#hashengineering-unresolved-comments) | [9](#hashengineering-ready-for-review) | — |
| [@thepastaclaw](#thepastaclaw) | [1](#thepastaclaw-open) | — | — | [1](#thepastaclaw-unresolved-comments) | — | — | — | — | [1](#thepastaclaw-needs-action) | — | [2](#thepastaclaw-unresolved-comments) | — | ↑ 1 |
| [@xdustinface](#xdustinface) | [11](#xdustinface-open) | — | — | — | [1](#xdustinface-changes-requested) | — | [9](#xdustinface-draft) | [1](#xdustinface-stale) | [1](#xdustinface-needs-action) | — | — | [6](#xdustinface-ready-for-review) | — |
| [@ktechmidas](#ktechmidas) | [2](#ktechmidas-open) | [1](#ktechmidas-clean) | — | — | [1](#ktechmidas-changes-requested) | — | — | — | [1](#ktechmidas-needs-action) | — | — | [5](#ktechmidas-ready-for-review) | — |
| [@PastaPastaPasta](#pastapastapasta) | [31](#pastapastapasta-open) | [7](#pastapastapasta-clean) | [1](#pastapastapasta-ci-failing) | — | [1](#pastapastapasta-changes-requested) | — | [12](#pastapastapasta-draft) | [10](#pastapastapasta-stale) | [1](#pastapastapasta-needs-action) | [5](#pastapastapasta-ready-for-human) | [24](#pastapastapasta-unresolved-comments) | — | — |
| [@DCG-Claude](#dcg-claude) | [3](#dcg-claude-open) | — | — | — | [1](#dcg-claude-changes-requested) | — | — | [2](#dcg-claude-stale) | [1](#dcg-claude-needs-action) | — | — | — | — |
| [@kwvg](#kwvg) | [3](#kwvg-open) | — | — | — | [1](#kwvg-changes-requested) | [1](#kwvg-deferred) | [1](#kwvg-draft) | — | [1](#kwvg-needs-action) | [1](#kwvg-ready-for-human) | — | — | — |
| [@bfoss765](#bfoss765) | [2](#bfoss765-open) | — | — | — | — | — | [2](#bfoss765-draft) | — | — | — | [7](#bfoss765-unresolved-comments) | — | — |
| [@thephez](#thephez) | [1](#thephez-open) | — | [1](#thephez-ci-failing) | — | — | — | — | — | — | — | — | — | — |

## Per-author detail

<a id="claudius-maginificent"></a>
### @Claudius-Maginificent
<a id="claudius-maginificent-open"></a>
#### Open (50)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 31 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 31 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6797 fix(platform)!: check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 8 unresolved (8 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: An old signed block can make an already-expired key pass the pre-funding margin**" — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6346 fix(sdk)!: reject duplicate identity top-ups and retry chain-lock height lag](https://github.com/dashpay/platform/pull/6346) — 6 unresolved (6 bot) · 19 days stale · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A malformed consensus-error header disappears from the recorded response**" — 19 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 11 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 11 days old
- [dashpay/platform#6826 fix(platform-wallet)!: refuse to overwrite a contactInfo document the wallet cannot fully read](https://github.com/dashpay/platform/pull/6826) — 5 unresolved (5 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-contact-info-keep-accepted-accounts · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Exhaustive wallet-error handlers can stop compiling on SDK upgrade**" — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1344 fix(wallet): keep secret writes out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1344) — 7 unresolved (4 CodeRabbit, 3 bot) · 5 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The imported-key race test pauses before either write and misses the metadata-first recovery path**" — 5 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 7 unresolved (4 CodeRabbit, 3 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 33 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 33 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 CodeRabbit) · 13 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 13 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 6 unresolved (6 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
  - Top thread: "🟡 Suggestion: The two-wallet regression test passes if the managing wallet is prompted twice and the older wallet is ski…" — 0 days old
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 11 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 0 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 33 days stale · ✋ changes requested · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 33 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat!: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 28 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 28 days old
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1716 feat(blocksync): omit witnesses below an operator's trust anchor](https://github.com/dashpay/tenderdash/pull/1716) — 3 unresolved (3 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "⚖️ **Disputed** (left to the maintainers; not blocking) at \`8bea884f\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 14 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 14 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6682 fix(platform-wallet): pass over a key that cannot sign in a pool purchase](https://github.com/dashpay/platform/pull/6682) — 1 unresolved (1 bot) · 14 days stale · ✋ changes requested · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🔴 Blocking: The shielded token-pool test file conflicts with current v5.2-dev**" — 14 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 12 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 12 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-platform-wallet, rust-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A tracked node can show its original P2SH address after rewards move to a split payout**" — 11 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 10 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1353 fix(wallet): spend only final coins and top up other wallets' identities](https://github.com/dashpay/dash-evo-tool/pull/1353) — 1 unresolved (1 bot) · 0 days stale · 🐢 targets chore/bump-platform-e6456e49 · areas: fallback
  - Top thread: "🟡 Suggestion: A rejected broadcast can be treated as saved funding when the lock list is unreadable**" — 0 days old
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 1 unresolved (1 bot) · 1 days stale · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Apply the document-create verdict in DPP signing preflight**" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/dash-evo-tool#1272 fix(wallet): make Clear Database find what to delete from durable records](https://github.com/dashpay/dash-evo-tool/pull/1272) — 📝 draft · ⏸ deferred · ⚠ routing unavailable: no changed-file evidence · Policy: draft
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
- [dashpay/platform#6027 feat(platform-wallet): return the proved block height with a withdrawal's remaining balance](https://github.com/dashpay/platform/pull/6027) — 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6295 fix(platform-wallet)!: discover identities whose master key is ECDSA_HASH160](https://github.com/dashpay/platform/pull/6295) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6798 fix(platform-wallet): let the host's last shielded sync request win over a tree rebuild](https://github.com/dashpay/platform/pull/6798) — 📝 draft · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback
- [dashpay/platform#6799 fix(platform-wallet): keep saving notes and spends when the shielded tree is inconsistent](https://github.com/dashpay/platform/pull/6799) — 📝 draft · 🐢 targets fix/platform-wallet-rebuild-host-intents · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7306 feat(platform-wallet)!: refuse a chosen signing key of a type an emergency switch stops before signing](https://github.com/dashpay/platform/pull/7306) — 📝 draft · 🐢 targets fix/platform-wallet-contact-info-hash160 · areas: rs-platform-wallet, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1720 test(consensus): cover restart from stored activation responses](https://github.com/dashpay/tenderdash/pull/1720) — 🐢 targets feat/blocksync-trust-anchor · areas: fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1737 refactor: collect SegWit stack follow-ups](https://github.com/dashpay/tenderdash/pull/1737) — 🐢 targets test/replay-stored-activation · areas: fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1739 refactor(consensus): move proposal creation helper into tests](https://github.com/dashpay/tenderdash/pull/1739) — 🐢 targets chore/segwit-stack-followups · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1753 fix(blocksync): use witness archive peers on demand](https://github.com/dashpay/tenderdash/pull/1753) — 📝 draft · 🐢 targets test/move-create-proposal-block · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1755 fix(consensus)!: merge genesis parameter fields over defaults](https://github.com/dashpay/tenderdash/pull/1755) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/witness-archive-peer-fallback · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1756 fix(statesync): reject a light block response without a header](https://github.com/dashpay/tenderdash/pull/1756) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-needs-action"></a>
#### Needs action (15)
- [dashpay/platform#6797 fix(platform)!: check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 8 unresolved (8 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: An old signed block can make an already-expired key pass the pre-funding margin**" — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1344 fix(wallet): keep secret writes out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1344) — 7 unresolved (4 CodeRabbit, 3 bot) · 5 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The imported-key race test pauses before either write and misses the metadata-first recovery path**" — 5 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 7 unresolved (4 CodeRabbit, 3 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 33 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 33 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 CodeRabbit) · 13 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 13 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 11 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 0 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1716 feat(blocksync): omit witnesses below an operator's trust anchor](https://github.com/dashpay/tenderdash/pull/1716) — 3 unresolved (3 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "⚖️ **Disputed** (left to the maintainers; not blocking) at \`8bea884f\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 14 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 14 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 12 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 12 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-platform-wallet, rust-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A tracked node can show its original P2SH address after rewards move to a split payout**" — 11 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 10 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 1 unresolved (1 bot) · 1 days stale · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Apply the document-create verdict in DPP signing preflight**" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="claudius-maginificent-ready-for-human"></a>
#### Ready for human (8)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1720 test(consensus): cover restart from stored activation responses](https://github.com/dashpay/tenderdash/pull/1720) — 🐢 targets feat/blocksync-trust-anchor · areas: fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1737 refactor: collect SegWit stack follow-ups](https://github.com/dashpay/tenderdash/pull/1737) — 🐢 targets test/replay-stored-activation · areas: fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1739 refactor(consensus): move proposal creation helper into tests](https://github.com/dashpay/tenderdash/pull/1739) — 🐢 targets chore/segwit-stack-followups · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1756 fix(statesync): reject a light block response without a header](https://github.com/dashpay/tenderdash/pull/1756) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-unresolved-comments"></a>
#### Unresolved Comments (15)
- [dashpay/platform#6797 fix(platform)!: check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 8 unresolved (8 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: An old signed block can make an already-expired key pass the pre-funding margin**" — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1344 fix(wallet): keep secret writes out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1344) — 7 unresolved (4 CodeRabbit, 3 bot) · 5 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The imported-key race test pauses before either write and misses the metadata-first recovery path**" — 5 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 7 unresolved (4 CodeRabbit, 3 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 33 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 33 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 CodeRabbit) · 13 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 13 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 11 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 11 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 4 unresolved (3 CodeRabbit, 1 bot) · 0 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`746c62e7\`; see the replies below." — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1716 feat(blocksync): omit witnesses below an operator's trust anchor](https://github.com/dashpay/tenderdash/pull/1716) — 3 unresolved (3 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "⚖️ **Disputed** (left to the maintainers; not blocking) at \`8bea884f\`; see the replies below." — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 14 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 14 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 12 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 12 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-platform-wallet, rust-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A tracked node can show its original P2SH address after rewards move to a split payout**" — 11 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 10 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 1 unresolved (1 bot) · 1 days stale · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Apply the document-create verdict in DPP signing preflight**" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="claudius-maginificent-deferred"></a>
#### Deferred (5)
- [dashpay/dash-evo-tool#1272 fix(wallet): make Clear Database find what to delete from durable records](https://github.com/dashpay/dash-evo-tool/pull/1272) — 📝 draft · ⏸ deferred · ⚠ routing unavailable: no changed-file evidence · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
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
#### Draft (5)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 31 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 31 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6346 fix(sdk)!: reject duplicate identity top-ups and retry chain-lock height lag](https://github.com/dashpay/platform/pull/6346) — 6 unresolved (6 bot) · 19 days stale · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A malformed consensus-error header disappears from the recorded response**" — 19 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6682 fix(platform-wallet): pass over a key that cannot sign in a pool purchase](https://github.com/dashpay/platform/pull/6682) — 1 unresolved (1 bot) · 14 days stale · ✋ changes requested · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🔴 Blocking: The shielded token-pool test file conflicts with current v5.2-dev**" — 14 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6027 feat(platform-wallet): return the proved block height with a withdrawal's remaining balance](https://github.com/dashpay/platform/pull/6027) — 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-stale"></a>
#### Stale (20)
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 11 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 11 days old
- [dashpay/platform#6826 fix(platform-wallet)!: refuse to overwrite a contactInfo document the wallet cannot fully read](https://github.com/dashpay/platform/pull/6826) — 5 unresolved (5 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-contact-info-keep-accepted-accounts · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Exhaustive wallet-error handlers can stop compiling on SDK upgrade**" — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 6 unresolved (6 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
  - Top thread: "🟡 Suggestion: The two-wallet regression test passes if the managing wallet is prompted twice and the older wallet is ski…" — 0 days old
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 33 days stale · ✋ changes requested · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 33 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat!: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 28 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 28 days old
- [dashpay/dash-evo-tool#1353 fix(wallet): spend only final coins and top up other wallets' identities](https://github.com/dashpay/dash-evo-tool/pull/1353) — 1 unresolved (1 bot) · 0 days stale · 🐢 targets chore/bump-platform-e6456e49 · areas: fallback
  - Top thread: "🟡 Suggestion: A rejected broadcast can be treated as saved funding when the lock list is unreadable**" — 0 days old
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/platform#5546 fix(platform-wallet): pin HASH160 DashPay contact signing and report a missing profile or contactInfo key as not sent](https://github.com/dashpay/platform/pull/5546) — 📝 draft · 🐢 targets fix/platform-wallet-contract-key-limits · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5783 fix(wallet-storage): reconcile historical AssetUnlock identities](https://github.com/dashpay/platform/pull/5783) — ⚠ merge conflict · 📝 draft · 🐢 targets chore/storage-drop-unreachable-refill-guard · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5961 fix(platform-wallet): don't pick a limited key to sign a data contract create or update](https://github.com/dashpay/platform/pull/5961) — 📝 draft · 🐢 targets feat/platform-wallet-signing-requirement · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6798 fix(platform-wallet): let the host's last shielded sync request win over a tree rebuild](https://github.com/dashpay/platform/pull/6798) — 📝 draft · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback
- [dashpay/platform#6799 fix(platform-wallet): keep saving notes and spends when the shielded tree is inconsistent](https://github.com/dashpay/platform/pull/6799) — 📝 draft · 🐢 targets fix/platform-wallet-rebuild-host-intents · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#7306 feat(platform-wallet)!: refuse a chosen signing key of a type an emergency switch stops before signing](https://github.com/dashpay/platform/pull/7306) — 📝 draft · 🐢 targets fix/platform-wallet-contact-info-hash160 · areas: rs-platform-wallet, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1720 test(consensus): cover restart from stored activation responses](https://github.com/dashpay/tenderdash/pull/1720) — 🐢 targets feat/blocksync-trust-anchor · areas: fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1737 refactor: collect SegWit stack follow-ups](https://github.com/dashpay/tenderdash/pull/1737) — 🐢 targets test/replay-stored-activation · areas: fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1739 refactor(consensus): move proposal creation helper into tests](https://github.com/dashpay/tenderdash/pull/1739) — 🐢 targets chore/segwit-stack-followups · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1753 fix(blocksync): use witness archive peers on demand](https://github.com/dashpay/tenderdash/pull/1753) — 📝 draft · 🐢 targets test/move-create-proposal-block · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1755 fix(consensus)!: merge genesis parameter fields over defaults](https://github.com/dashpay/tenderdash/pull/1755) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/witness-archive-peer-fallback · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-clean"></a>
#### Clean (5)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1756 fix(statesync): reject a light block response without a header](https://github.com/dashpay/tenderdash/pull/1756) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="zocolini"></a>
### @ZocoLini
<a id="zocolini-open"></a>
#### Open (11)
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 4 days stale · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 3 unresolved (3 CodeRabbit) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 1 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 1 unresolved (1 CodeRabbit) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1558 fix(dash-spv)!: report quorum lookups the masternode lists do not cover](https://github.com/dashpay/rust-dashcore/pull/1558) — areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1647 fix(dash-spv)!: handle invalid peer data inside the sync managers](https://github.com/dashpay/rust-dashcore/pull/1647) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="zocolini-needs-action"></a>
#### Needs action (6)
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 4 days stale · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 3 unresolved (3 CodeRabbit) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 1 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 1 unresolved (1 CodeRabbit) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-ready-for-human"></a>
#### Ready for human (2)
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1647 fix(dash-spv)!: handle invalid peer data inside the sync managers](https://github.com/dashpay/rust-dashcore/pull/1647) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="zocolini-unresolved-comments"></a>
#### Unresolved Comments (4)
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 4 days stale · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1693 fix(key-wallet)!: keep the InstantSend lock of a mined transaction](https://github.com/dashpay/rust-dashcore/pull/1693) — 3 unresolved (3 CodeRabbit) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: key-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 1 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1692 fix(dash-spv)!: report only verified ChainLocks](https://github.com/dashpay/rust-dashcore/pull/1692) — 1 unresolved (1 CodeRabbit) · 0 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-changes-requested"></a>
#### Changes Requested (2)
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-clean"></a>
#### Clean (5)
- [dashpay/rust-dashcore#1558 fix(dash-spv)!: report quorum lookups the masternode lists do not cover](https://github.com/dashpay/rust-dashcore/pull/1558) — areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1647 fix(dash-spv)!: handle invalid peer data inside the sync managers](https://github.com/dashpay/rust-dashcore/pull/1647) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="zocolini-ready-for-review"></a>
#### Ready for Review (10)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — by @lklimek · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a3d4958cd178e0ed893bdafed8b874bc8213697
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — by @PastaPastaPasta · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — by @llbartekll · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7346 feat(platform-wallet): sign and submit a state transition an app built](https://github.com/dashpay/platform/pull/7346) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/rust-dashcore#1691 fix(rpc-json)!: read the \`warnings\` array of Dash Core 24.1](https://github.com/dashpay/rust-dashcore/pull/1691) — by @PastaPastaPasta · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="lklimek"></a>
### @lklimek
<a id="lklimek-open"></a>
#### Open (16)
- [dashpay/platform#6469 fix(platform-wallet): count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 3 unresolved (3 bot) · 19 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The raw task tracker lets new read paths bypass shutdown admission**" — 19 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 847bb611c36049cf3afb280d32cd2629ca8e9ce7
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 19 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 19 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — 1 unresolved (1 bot) · 12 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Cancellation rejects a finality proof on a Built or Broadcast lock before the resume can use it**" — 12 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed e9cff2ae8b7d6dd5bf227022bcd822e46d78dab1
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — 1 unresolved (1 bot) · 1 days stale · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Automatic credit selection ranks a non-wallet P-384 key ahead of the wallet's composite key**" — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 73f278436d92d1a03c0680743960948ce1bd9c60
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — ⏸ deferred · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 4c21c169291a0c4ac92a0d4d2e413ecb43b4597b
- [dashpay/platform#5220 fix(platform-wallet)!: replay recorded transaction history on load for every persister](https://github.com/dashpay/platform/pull/5220) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity, fallback
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6481 fix(platform-wallet): report a note beyond the rebuilt tree as retryable while a scan is pending](https://github.com/dashpay/platform/pull/6481) — ⚠ merge conflict · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#6482 test(platform-wallet): cover restored spend write-back through the bind path](https://github.com/dashpay/platform/pull/6482) — 📝 draft · 🐢 targets fix/shielded-retryable-witness-after-rebuild · areas: rs-platform-wallet
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — ⚠ merge conflict · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b0dee73b2d91a3761019bba4f6a0f81edfd07e00
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a3d4958cd178e0ed893bdafed8b874bc8213697
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · 🐢 targets refactor/dpp-security-level-strongest · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6676 ci: scan the commits a pull request adds for secrets with gitleaks](https://github.com/dashpay/platform/pull/6676) — 📝 draft · ⏸ deferred · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 86b63dab5a411cfc45618eac41b842990798b2c5
- [dashpay/tenderdash#1663 ci: route test parts by a per-slot runner list with hosted fallback](https://github.com/dashpay/tenderdash/pull/1663) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-needs-action"></a>
#### Needs action (4)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 19 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 19 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — 1 unresolved (1 bot) · 12 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Cancellation rejects a finality proof on a Built or Broadcast lock before the resume can use it**" — 12 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed e9cff2ae8b7d6dd5bf227022bcd822e46d78dab1
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — 1 unresolved (1 bot) · 1 days stale · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Automatic credit selection ranks a non-wallet P-384 key ahead of the wallet's composite key**" — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 73f278436d92d1a03c0680743960948ce1bd9c60
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — ⚠ merge conflict · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b0dee73b2d91a3761019bba4f6a0f81edfd07e00

<a id="lklimek-unresolved-comments"></a>
#### Unresolved Comments (3)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 19 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 19 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — 1 unresolved (1 bot) · 12 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Cancellation rejects a finality proof on a Built or Broadcast lock before the resume can use it**" — 12 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed e9cff2ae8b7d6dd5bf227022bcd822e46d78dab1
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — 1 unresolved (1 bot) · 1 days stale · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Automatic credit selection ranks a non-wallet P-384 key ahead of the wallet's composite key**" — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 73f278436d92d1a03c0680743960948ce1bd9c60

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
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1663 ci: route test parts by a per-slot runner list with hosted fallback](https://github.com/dashpay/tenderdash/pull/1663) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-stale"></a>
#### Stale (5)
- [dashpay/platform#6469 fix(platform-wallet): count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 3 unresolved (3 bot) · 19 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The raw task tracker lets new read paths bypass shutdown admission**" — 19 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 847bb611c36049cf3afb280d32cd2629ca8e9ce7
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6481 fix(platform-wallet): report a note beyond the rebuilt tree as retryable while a scan is pending](https://github.com/dashpay/platform/pull/6481) — ⚠ merge conflict · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#6482 test(platform-wallet): cover restored spend write-back through the bind path](https://github.com/dashpay/platform/pull/6482) — 📝 draft · 🐢 targets fix/shielded-retryable-witness-after-rebuild · areas: rs-platform-wallet
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · 🐢 targets refactor/dpp-security-level-strongest · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-clean"></a>
#### Clean (2)
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a3d4958cd178e0ed893bdafed8b874bc8213697
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 86b63dab5a411cfc45618eac41b842990798b2c5

<a id="lklimek-ready-for-review"></a>
#### Ready for Review (8)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6259 fix(platform-wallet-storage): drop InstantSend locks stored before they were verified](https://github.com/dashpay/platform/pull/6259) — by @PastaPastaPasta · areas: wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — by @shumkov · areas: dashmate, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 137287597994e27cbc938ec13aeaf27a2acfaffb
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — by @Claudius-Maginificent · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1740 ci: run unit tests and Go checks on self-hosted runners when configured](https://github.com/dashpay/tenderdash/pull/1740) — by @ktechmidas · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 64b3b92b2e51263b5da466b01b1abea5bb73785d
- [dashpay/tenderdash#1756 fix(statesync): reject a light block response without a header](https://github.com/dashpay/tenderdash/pull/1756) — by @Claudius-Maginificent · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi"></a>
### @romchornyi
<a id="romchornyi-open"></a>
#### Open (13)
- [dashpay/platform#5930 feat(platform-wallet): record the payment intent of external asset locks](https://github.com/dashpay/platform/pull/5930) — 12 unresolved (12 bot) · 34 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-recipients-store · areas: rs-platform-wallet, rs-platform-wallet-ffi
  - Top thread: "✅ **Resolved** at \`a2ed9e10\`; see the replies below." — 34 days old
- [dashpay/platform#6273 feat(kotlin-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6273) — 10 unresolved (10 bot) · 27 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: kotlin-sdk, sdk-parity
  - Top thread: "🔴 Blocking: The Android wallet database cannot open after upgrading from the published 5.1 dev SDKs**" — 27 days old
- [dashpay/platform#6272 feat(swift-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6272) — 6 unresolved (6 bot) · 27 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: swift-sdk, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`c154235e\`; see the replies below." — 27 days old
- [dashpay/platform#5540 fix(platform-wallet): store externally supplied identity keys without a derivation breadcrumb](https://github.com/dashpay/platform/pull/5540) — 3 unresolved (3 bot) · 61 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`b25b2543\`; see the replies below." — 61 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5549 fix(platform-wallet-storage): restore DashPay contact address pools on SQLite load](https://github.com/dashpay/platform/pull/5549) — 3 unresolved (3 bot) · 59 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "✅ **Withdrawn** at \`2bee2705\`; see the replies below." — 59 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6549 feat(platform-wallet): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/6549) — 6 unresolved (3 CodeRabbit, 3 bot) · 1 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7321 fix(platform-wallet): hand a pending shielded spend row to the host only after its redrive record](https://github.com/dashpay/platform/pull/7321) — 6 unresolved (6 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A renamed held-spend case can silently exercise the wrong setup**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6736 feat(platform-wallet)!: type the shielded tip's missing name, missing address and changed recipient](https://github.com/dashpay/platform/pull/6736) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · 📝 draft · 🐢 targets feat/plan-bound-shielded-tip · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
  - Top thread: "🟡 Suggestion: A typed-name recipient moving to another identity is documented and exposed as only an address change**" — 3 days old
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — ⚠ merge conflict · areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7165 fix(platform-wallet): date a shielded payment received after the first scan by when a sync saw it](https://github.com/dashpay/platform/pull/7165) — ⚠ merge conflict · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi-needs-action"></a>
#### Needs action (6)
- [dashpay/platform#6549 feat(platform-wallet): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/6549) — 6 unresolved (3 CodeRabbit, 3 bot) · 1 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7321 fix(platform-wallet): hand a pending shielded spend row to the host only after its redrive record](https://github.com/dashpay/platform/pull/7321) — 6 unresolved (6 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A renamed held-spend case can silently exercise the wrong setup**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — ⚠ merge conflict · areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7165 fix(platform-wallet): date a shielded payment received after the first scan by when a sync saw it](https://github.com/dashpay/platform/pull/7165) — ⚠ merge conflict · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi-ready-for-human"></a>
#### Ready for human (4)
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — ⚠ merge conflict · areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7165 fix(platform-wallet): date a shielded payment received after the first scan by when a sync saw it](https://github.com/dashpay/platform/pull/7165) — ⚠ merge conflict · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/platform#6549 feat(platform-wallet): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/6549) — 6 unresolved (3 CodeRabbit, 3 bot) · 1 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7321 fix(platform-wallet): hand a pending shielded spend row to the host only after its redrive record](https://github.com/dashpay/platform/pull/7321) — 6 unresolved (6 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A renamed held-spend case can silently exercise the wrong setup**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="romchornyi-draft"></a>
#### Draft (3)
- [dashpay/platform#5540 fix(platform-wallet): store externally supplied identity keys without a derivation breadcrumb](https://github.com/dashpay/platform/pull/5540) — 3 unresolved (3 bot) · 61 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`b25b2543\`; see the replies below." — 61 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5549 fix(platform-wallet-storage): restore DashPay contact address pools on SQLite load](https://github.com/dashpay/platform/pull/5549) — 3 unresolved (3 bot) · 59 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "✅ **Withdrawn** at \`2bee2705\`; see the replies below." — 59 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-stale"></a>
#### Stale (4)
- [dashpay/platform#5930 feat(platform-wallet): record the payment intent of external asset locks](https://github.com/dashpay/platform/pull/5930) — 12 unresolved (12 bot) · 34 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-recipients-store · areas: rs-platform-wallet, rs-platform-wallet-ffi
  - Top thread: "✅ **Resolved** at \`a2ed9e10\`; see the replies below." — 34 days old
- [dashpay/platform#6273 feat(kotlin-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6273) — 10 unresolved (10 bot) · 27 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: kotlin-sdk, sdk-parity
  - Top thread: "🔴 Blocking: The Android wallet database cannot open after upgrading from the published 5.1 dev SDKs**" — 27 days old
- [dashpay/platform#6272 feat(swift-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6272) — 6 unresolved (6 bot) · 27 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: swift-sdk, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`c154235e\`; see the replies below." — 27 days old
- [dashpay/platform#6736 feat(platform-wallet)!: type the shielded tip's missing name, missing address and changed recipient](https://github.com/dashpay/platform/pull/6736) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · 📝 draft · 🐢 targets feat/plan-bound-shielded-tip · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
  - Top thread: "🟡 Suggestion: A typed-name recipient moving to another identity is documented and exposed as only an address change**" — 3 days old

<a id="romchornyi-clean"></a>
#### Clean (4)
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — ⚠ merge conflict · areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7165 fix(platform-wallet): date a shielded payment received after the first scan by when a sync saw it](https://github.com/dashpay/platform/pull/7165) — ⚠ merge conflict · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi-ready-for-review"></a>
#### Ready for Review (8)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — by @lklimek · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a3d4958cd178e0ed893bdafed8b874bc8213697
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — by @llbartekll · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7346 feat(platform-wallet): sign and submit a state transition an app built](https://github.com/dashpay/platform/pull/7346) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish

<a id="quantumexplorer"></a>
### @QuantumExplorer
<a id="quantumexplorer-open"></a>
#### Open (20)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 20 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 20 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 48 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 48 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 48 days stale · ⚠ merge conflict · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 48 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 48 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 48 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 16 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 16 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 24 days stale · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 24 days old
- [dashpay/platform#7315 feat(sdk): wait with version 1 and return the state before the transition's block](https://github.com/dashpay/platform/pull/7315) — 4 unresolved (3 CodeRabbit, 1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 46 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 46 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 16 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 16 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 16 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 16 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 16 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 16 days old
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#7357 feat(sdk): refuse key exchanges appended once ECDSA P-384 is turned off](https://github.com/dashpay/platform/pull/7357) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7358 docs(platform): cover 5.0 to 5.2 features in the QA plans and add a JS Evo SDK app](https://github.com/dashpay/platform/pull/7358) — 🐢 targets docs/qa-v52-unified-test-plan · areas: swift-sdk, dashmate, js-wasm-sdk, kotlin-sdk, fallback
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-needs-action"></a>
#### Needs action (4)
- [dashpay/platform#7315 feat(sdk): wait with version 1 and return the state before the transition's block](https://github.com/dashpay/platform/pull/7315) — 4 unresolved (3 CodeRabbit, 1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 46 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 46 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7357 feat(sdk): refuse key exchanges appended once ECDSA P-384 is turned off](https://github.com/dashpay/platform/pull/7357) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/platform#7315 feat(sdk): wait with version 1 and return the state before the transition's block](https://github.com/dashpay/platform/pull/7315) — 4 unresolved (3 CodeRabbit, 1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 46 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 46 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="quantumexplorer-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#7357 feat(sdk): refuse key exchanges appended once ECDSA P-384 is turned off](https://github.com/dashpay/platform/pull/7357) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="quantumexplorer-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="quantumexplorer-stale"></a>
#### Stale (14)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 20 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 20 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 48 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 48 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 48 days stale · ⚠ merge conflict · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 48 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 48 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 48 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 16 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 16 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 24 days stale · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 24 days old
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 16 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 16 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 16 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 16 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 16 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 16 days old
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#7358 docs(platform): cover 5.0 to 5.2 features in the QA plans and add a JS Evo SDK app](https://github.com/dashpay/platform/pull/7358) — 🐢 targets docs/qa-v52-unified-test-plan · areas: swift-sdk, dashmate, js-wasm-sdk, kotlin-sdk, fallback

<a id="quantumexplorer-clean"></a>
#### Clean (2)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-ready-for-review"></a>
#### Ready for Review (12)
- [dashpay/grovedb#1105 feat(storage): add nested transaction undo scopes](https://github.com/dashpay/grovedb/pull/1105) — by @shumkov · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — by @shumkov · areas: dashmate, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 137287597994e27cbc938ec13aeaf27a2acfaffb
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — by @lklimek · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a3d4958cd178e0ed893bdafed8b874bc8213697
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — by @PastaPastaPasta · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — by @llbartekll · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7260 feat(drive-abci)!: keep the kind of masternode payouts in protocol version 16](https://github.com/dashpay/platform/pull/7260) — by @shumkov · areas: rs-drive-abci, dpp, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7343 fix(kotlin-sdk): ship the DataStore keep rule that minified apps need](https://github.com/dashpay/platform/pull/7343) — by @PastaPastaPasta · areas: kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7346 feat(platform-wallet): sign and submit a state transition an app built](https://github.com/dashpay/platform/pull/7346) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7356 fix!: support split asset lock shields and enforce witness limits at activation](https://github.com/dashpay/platform/pull/7356) — by @shumkov · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f126d71ddf666a2816e912100ce510fc3df005c9

<a id="llbartekll"></a>
### @llbartekll
<a id="llbartekll-open"></a>
#### Open (8)
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — 1 unresolved (1 bot) · 1 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: A zero-amount unshield can lose its amount error if the validation order regresses**" — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6851 fix(platform-wallet): record the identity a registration asset lock already created](https://github.com/dashpay/platform/pull/6851) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — ⚠ merge conflict · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: The build must pass before this can merge
- [dashpay/platform#7139 fix(platform-wallet): refuse a transfer to an address type the network does not credit as not sent](https://github.com/dashpay/platform/pull/7139) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7256 feat(swift-sdk): keep pending operations in SwiftData and show them in the example app](https://github.com/dashpay/platform/pull/7256) — ✋ changes requested · areas: swift-sdk, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish

<a id="llbartekll-needs-action"></a>
#### Needs action (4)
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — 1 unresolved (1 bot) · 1 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: A zero-amount unshield can lose its amount error if the validation order regresses**" — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — ⚠ merge conflict · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: The build must pass before this can merge
- [dashpay/platform#7139 fix(platform-wallet): refuse a transfer to an address type the network does not credit as not sent](https://github.com/dashpay/platform/pull/7139) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7256 feat(swift-sdk): keep pending operations in SwiftData and show them in the example app](https://github.com/dashpay/platform/pull/7256) — ✋ changes requested · areas: swift-sdk, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied

<a id="llbartekll-ready-for-human"></a>
#### Ready for human (5)
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — 1 unresolved (1 bot) · 1 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: A zero-amount unshield can lose its amount error if the validation order regresses**" — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7139 fix(platform-wallet): refuse a transfer to an address type the network does not credit as not sent](https://github.com/dashpay/platform/pull/7139) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7256 feat(swift-sdk): keep pending operations in SwiftData and show them in the example app](https://github.com/dashpay/platform/pull/7256) — ✋ changes requested · areas: swift-sdk, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied

<a id="llbartekll-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — 1 unresolved (1 bot) · 1 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: A zero-amount unshield can lose its amount error if the validation order regresses**" — 1 days old
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#7256 feat(swift-sdk): keep pending operations in SwiftData and show them in the example app](https://github.com/dashpay/platform/pull/7256) — ✋ changes requested · areas: swift-sdk, sdk-parity · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied

<a id="llbartekll-ci-failing"></a>
#### CI Failing (1)
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — ⚠ merge conflict · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: The build must pass before this can merge

<a id="llbartekll-draft"></a>
#### Draft (1)
- [dashpay/platform#6851 fix(platform-wallet): record the identity a registration asset lock already created](https://github.com/dashpay/platform/pull/6851) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="llbartekll-clean"></a>
#### Clean (4)
- [dashpay/platform#7139 fix(platform-wallet): refuse a transfer to an address type the network does not credit as not sent](https://github.com/dashpay/platform/pull/7139) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish

<a id="llbartekll-ready-for-review"></a>
#### Ready for Review (6)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — by @lklimek · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a3d4958cd178e0ed893bdafed8b874bc8213697
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — by @PastaPastaPasta · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7346 feat(platform-wallet): sign and submit a state transition an app built](https://github.com/dashpay/platform/pull/7346) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish

<a id="shumkov"></a>
### @shumkov
<a id="shumkov-open"></a>
#### Open (17)
- [dashpay/platform#7355 docs(platform): consolidate v5.2 QA test plans into qa-contract](https://github.com/dashpay/platform/pull/7355) — 4 unresolved (4 CodeRabbit) · 0 days stale · areas: swift-sdk, dashmate, kotlin-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/grovedb#1105 feat(storage): add nested transaction undo scopes](https://github.com/dashpay/grovedb/pull/1105) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — areas: dashmate, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 137287597994e27cbc938ec13aeaf27a2acfaffb
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#6943 fix(dashmate): fall back to GitHub when the apt index or pool is unusable](https://github.com/dashpay/platform/pull/6943) — 🐢 targets feat/dashmate/auto-update · areas: dashmate · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5f844bcf99df8e04b17c8d8838a2759df0f2cd42
- [dashpay/platform#6948 feat(dashmate): verify dashmate upgrades through a DPkg::Pre-Install-Pkgs apt hook](https://github.com/dashpay/platform/pull/6948) — 🐢 targets dm52-apt-fallback · areas: dashmate, github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5e49808af7ad8cfbd795077cf53a6340fd2666aa
- [dashpay/platform#7211 feat!: activate segregated witness and Tenderdash consensus v3 in PV16](https://github.com/dashpay/platform/pull/7211) — ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7260 feat(drive-abci)!: keep the kind of masternode payouts in protocol version 16](https://github.com/dashpay/platform/pull/7260) — areas: rs-drive-abci, dpp, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7265 feat(drive-abci)!: reconcile masternode payout keys with Core when protocol version 16 activates](https://github.com/dashpay/platform/pull/7265) — 🔴 CI failing · 🐢 targets mn-p2sh-pr1-core · areas: rs-drive-abci, fallback · Policy: waiting-build
  - Blocker: The build must pass before this can merge
- [dashpay/platform#7268 fix(drive-abci)!: re-enable the operator key of a masternode that returns to an earlier operator](https://github.com/dashpay/platform/pull/7268) — 🐢 targets mn-p2sh-pr2-backfill · areas: rs-drive-abci, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7294 fix(drive)!: pay an owner-key withdrawal to the enabled payout key wherever it sits](https://github.com/dashpay/platform/pull/7294) — 🐢 targets mn-p2sh-pr3-operator-bls · areas: rs-drive, rs-drive-abci, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7295 fix(dpp): offer only a key that can sign a withdrawal](https://github.com/dashpay/platform/pull/7295) — 🐢 targets mn-p2sh-pr4-withdrawal-dest · areas: rs-drive-abci, dpp, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7356 fix!: support split asset lock shields and enforce witness limits at activation](https://github.com/dashpay/platform/pull/7356) — areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f126d71ddf666a2816e912100ce510fc3df005c9
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#7355 docs(platform): consolidate v5.2 QA test plans into qa-contract](https://github.com/dashpay/platform/pull/7355) — 4 unresolved (4 CodeRabbit) · 0 days stale · areas: swift-sdk, dashmate, kotlin-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="shumkov-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/grovedb#1105 feat(storage): add nested transaction undo scopes](https://github.com/dashpay/grovedb/pull/1105) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="shumkov-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#7355 docs(platform): consolidate v5.2 QA test plans into qa-contract](https://github.com/dashpay/platform/pull/7355) — 4 unresolved (4 CodeRabbit) · 0 days stale · areas: swift-sdk, dashmate, kotlin-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="shumkov-draft"></a>
#### Draft (3)
- [dashpay/platform#7211 feat!: activate segregated witness and Tenderdash consensus v3 in PV16](https://github.com/dashpay/platform/pull/7211) — ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-stale"></a>
#### Stale (9)
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#6943 fix(dashmate): fall back to GitHub when the apt index or pool is unusable](https://github.com/dashpay/platform/pull/6943) — 🐢 targets feat/dashmate/auto-update · areas: dashmate · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5f844bcf99df8e04b17c8d8838a2759df0f2cd42
- [dashpay/platform#6948 feat(dashmate): verify dashmate upgrades through a DPkg::Pre-Install-Pkgs apt hook](https://github.com/dashpay/platform/pull/6948) — 🐢 targets dm52-apt-fallback · areas: dashmate, github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5e49808af7ad8cfbd795077cf53a6340fd2666aa
- [dashpay/platform#7265 feat(drive-abci)!: reconcile masternode payout keys with Core when protocol version 16 activates](https://github.com/dashpay/platform/pull/7265) — 🔴 CI failing · 🐢 targets mn-p2sh-pr1-core · areas: rs-drive-abci, fallback · Policy: waiting-build
  - Blocker: The build must pass before this can merge
- [dashpay/platform#7268 fix(drive-abci)!: re-enable the operator key of a masternode that returns to an earlier operator](https://github.com/dashpay/platform/pull/7268) — 🐢 targets mn-p2sh-pr2-backfill · areas: rs-drive-abci, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7294 fix(drive)!: pay an owner-key withdrawal to the enabled payout key wherever it sits](https://github.com/dashpay/platform/pull/7294) — 🐢 targets mn-p2sh-pr3-operator-bls · areas: rs-drive, rs-drive-abci, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7295 fix(dpp): offer only a key that can sign a withdrawal](https://github.com/dashpay/platform/pull/7295) — 🐢 targets mn-p2sh-pr4-withdrawal-dest · areas: rs-drive-abci, dpp, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback

<a id="shumkov-clean"></a>
#### Clean (4)
- [dashpay/grovedb#1105 feat(storage): add nested transaction undo scopes](https://github.com/dashpay/grovedb/pull/1105) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — areas: dashmate, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 137287597994e27cbc938ec13aeaf27a2acfaffb
- [dashpay/platform#7260 feat(drive-abci)!: keep the kind of masternode payouts in protocol version 16](https://github.com/dashpay/platform/pull/7260) — areas: rs-drive-abci, dpp, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7356 fix!: support split asset lock shields and enforce witness limits at activation](https://github.com/dashpay/platform/pull/7356) — areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed f126d71ddf666a2816e912100ce510fc3df005c9

<a id="shumkov-ready-for-review"></a>
#### Ready for Review (15)
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — by @lklimek · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0a3d4958cd178e0ed893bdafed8b874bc8213697
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — by @PastaPastaPasta · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — by @llbartekll · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7343 fix(kotlin-sdk): ship the DataStore keep rule that minified apps need](https://github.com/dashpay/platform/pull/7343) — by @PastaPastaPasta · areas: kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7344 fix(dashmate): stop status from crashing without Platform](https://github.com/dashpay/platform/pull/7344) — by @PastaPastaPasta · areas: dashmate · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7346 feat(platform-wallet): sign and submit a state transition an app built](https://github.com/dashpay/platform/pull/7346) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — by @ZocoLini · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — by @lklimek · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 86b63dab5a411cfc45618eac41b842990798b2c5
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — by @Claudius-Maginificent · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1740 ci: run unit tests and Go checks on self-hosted runners when configured](https://github.com/dashpay/tenderdash/pull/1740) — by @ktechmidas · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 64b3b92b2e51263b5da466b01b1abea5bb73785d
- [dashpay/tenderdash#1756 fix(statesync): reject a light block response without a header](https://github.com/dashpay/tenderdash/pull/1756) — by @Claudius-Maginificent · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="hashengineering"></a>
### @HashEngineering
<a id="hashengineering-open"></a>
#### Open (6)
- [dashpay/platform#7094 feat(kotlin-sdk): plan a shielded spend with its exact fee and spend against the plan](https://github.com/dashpay/platform/pull/7094) — 7 unresolved (7 CodeRabbit) · 6 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity · Policy: draft
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 6 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5479 feat(platform-wallet-storage): persist DashPay backfill coverage and outbound-account markers](https://github.com/dashpay/platform/pull/5479) — 2 unresolved (2 bot) · 17 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Top thread: "🟡 Suggestion: The schema guide promises a label refresh that healthy restored contacts skip**" — 17 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7052 feat(kotlin-sdk): add mnemonic, address and key derivation helpers](https://github.com/dashpay/platform/pull/7052) — 1 unresolved (1 CodeRabbit) · 3 days stale · ⚠ merge conflict · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: kotlin-sdk
- [dashpay/platform#7056 feat(kotlin-sdk): let DocumentTransactions.create take caller-supplied entropy](https://github.com/dashpay/platform/pull/7056) — 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7095 feat(kotlin-sdk): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/7095) — 📝 draft · 🐢 targets feat/typed-tip-refusals · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity

<a id="hashengineering-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#7052 feat(kotlin-sdk): add mnemonic, address and key derivation helpers](https://github.com/dashpay/platform/pull/7052) — 1 unresolved (1 CodeRabbit) · 3 days stale · ⚠ merge conflict · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="hashengineering-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#7052 feat(kotlin-sdk): add mnemonic, address and key derivation helpers](https://github.com/dashpay/platform/pull/7052) — 1 unresolved (1 CodeRabbit) · 3 days stale · ⚠ merge conflict · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="hashengineering-draft"></a>
#### Draft (3)
- [dashpay/platform#7094 feat(kotlin-sdk): plan a shielded spend with its exact fee and spend against the plan](https://github.com/dashpay/platform/pull/7094) — 7 unresolved (7 CodeRabbit) · 6 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity · Policy: draft
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 6 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5479 feat(platform-wallet-storage): persist DashPay backfill coverage and outbound-account markers](https://github.com/dashpay/platform/pull/5479) — 2 unresolved (2 bot) · 17 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Top thread: "🟡 Suggestion: The schema guide promises a label refresh that healthy restored contacts skip**" — 17 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7056 feat(kotlin-sdk): let DocumentTransactions.create take caller-supplied entropy](https://github.com/dashpay/platform/pull/7056) — 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="hashengineering-stale"></a>
#### Stale (2)
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: kotlin-sdk
- [dashpay/platform#7095 feat(kotlin-sdk): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/7095) — 📝 draft · 🐢 targets feat/typed-tip-refusals · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity

<a id="hashengineering-ready-for-review"></a>
#### Ready for Review (9)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — by @PastaPastaPasta · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — by @llbartekll · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — by @Claudius-Maginificent · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7343 fix(kotlin-sdk): ship the DataStore keep rule that minified apps need](https://github.com/dashpay/platform/pull/7343) — by @PastaPastaPasta · areas: kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7346 feat(platform-wallet): sign and submit a state transition an app built](https://github.com/dashpay/platform/pull/7346) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish

<a id="thepastaclaw"></a>
### @thepastaclaw
<a id="thepastaclaw-open"></a>
#### Open (1)
- [dashpay/platform#5581 feat(platform): add proof-backed asset lock outpoint query](https://github.com/dashpay/platform/pull/5581) — 2 unresolved (2 CodeRabbit) · 16 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, swift-sdk, rust-sdk, rust-dapi, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 16 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="thepastaclaw-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#5581 feat(platform): add proof-backed asset lock outpoint query](https://github.com/dashpay/platform/pull/5581) — 2 unresolved (2 CodeRabbit) · 16 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, swift-sdk, rust-sdk, rust-dapi, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 16 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="thepastaclaw-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#5581 feat(platform): add proof-backed asset lock outpoint query](https://github.com/dashpay/platform/pull/5581) — 2 unresolved (2 CodeRabbit) · 16 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, swift-sdk, rust-sdk, rust-dapi, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 16 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="xdustinface"></a>
### @xdustinface
<a id="xdustinface-open"></a>
#### Open (11)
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
- [dashpay/rust-dashcore#1602 fix(dash-spv)!: match new scripts against recent committed filters](https://github.com/dashpay/rust-dashcore/pull/1602) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet-manager
- [dashpay/rust-dashcore#1643 fix(rpc-json)!: read the masternode address Core 24 hides](https://github.com/dashpay/rust-dashcore/pull/1643) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1644 test: run the dashd tests on Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1644) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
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
- [dashpay/rust-dashcore#1602 fix(dash-spv)!: match new scripts against recent committed filters](https://github.com/dashpay/rust-dashcore/pull/1602) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1643 fix(rpc-json)!: read the masternode address Core 24 hides](https://github.com/dashpay/rust-dashcore/pull/1643) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1644 test: run the dashd tests on Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1644) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="xdustinface-stale"></a>
#### Stale (1)
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet-manager

<a id="xdustinface-ready-for-review"></a>
#### Ready for Review (6)
- [dashpay/rust-dashcore#1558 fix(dash-spv)!: report quorum lookups the masternode lists do not cover](https://github.com/dashpay/rust-dashcore/pull/1558) — by @ZocoLini · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — by @ZocoLini · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — by @ZocoLini · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1647 fix(dash-spv)!: handle invalid peer data inside the sync managers](https://github.com/dashpay/rust-dashcore/pull/1647) — by @ZocoLini · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1689 ci: check commit subject length](https://github.com/dashpay/rust-dashcore/pull/1689) — by @ZocoLini · areas: github, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1691 fix(rpc-json)!: read the \`warnings\` array of Dash Core 24.1](https://github.com/dashpay/rust-dashcore/pull/1691) — by @PastaPastaPasta · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="ktechmidas"></a>
### @ktechmidas
<a id="ktechmidas-open"></a>
#### Open (2)
- [dashpay/platform#5866 feat(dashmate): clean up historical Docker images after updates](https://github.com/dashpay/platform/pull/5866) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dashmate · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/tenderdash#1740 ci: run unit tests and Go checks on self-hosted runners when configured](https://github.com/dashpay/tenderdash/pull/1740) — areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 64b3b92b2e51263b5da466b01b1abea5bb73785d

<a id="ktechmidas-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#5866 feat(dashmate): clean up historical Docker images after updates](https://github.com/dashpay/platform/pull/5866) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dashmate · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="ktechmidas-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#5866 feat(dashmate): clean up historical Docker images after updates](https://github.com/dashpay/platform/pull/5866) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dashmate · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="ktechmidas-clean"></a>
#### Clean (1)
- [dashpay/tenderdash#1740 ci: run unit tests and Go checks on self-hosted runners when configured](https://github.com/dashpay/tenderdash/pull/1740) — areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 64b3b92b2e51263b5da466b01b1abea5bb73785d

<a id="ktechmidas-ready-for-review"></a>
#### Ready for Review (5)
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — by @shumkov · areas: dashmate, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 137287597994e27cbc938ec13aeaf27a2acfaffb
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7344 fix(dashmate): stop status from crashing without Platform](https://github.com/dashpay/platform/pull/7344) — by @PastaPastaPasta · areas: dashmate · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta"></a>
### @PastaPastaPasta
<a id="pastapastapasta-open"></a>
#### Open (31)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state (protocol v15)](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 78 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 78 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6370 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/6370) — 10 unresolved (10 bot) · 24 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive-abci, fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/platform/issues/6374) at \`d3ed…" — 24 days old
- [dashpay/platform#5786 feat(sdk): tri-state quorum lookups, bounded funding retries and a DPNS contest policy in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5786) — 3 unresolved (3 bot) · 45 days stale · ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-platform-wallet, rust-sdk, js-wasm-sdk, fallback · Policy: draft
  - Top thread: "✅ **Resolved** at \`e46d43eb\`; see the replies below." — 45 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — 1 unresolved (1 bot) · 76 days stale · 📝 draft · areas: github, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Correct the claim that PV13 reaches the V0 proof decoder**" — 76 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 24 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 24 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 23 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 23 days old
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 🔴 CI failing · 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5475 feat(sdk): forward DashPay profiles, invitations and masternode voting in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5475) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5610 perf(sdk): verify each block's signature once instead of on every proved response](https://github.com/dashpay/platform/pull/5610) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5802 fix(platform-wallet-storage): don't look for or count non-funds used addresses as unresolved](https://github.com/dashpay/platform/pull/5802) — ⚠ merge conflict · 📝 draft · areas: wallet-storage, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6042 feat(platform-wallet-ffi): prefetch shielded spend anchors when a send screen opens](https://github.com/dashpay/platform/pull/6042) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6259 fix(platform-wallet-storage): drop InstantSend locks stored before they were verified](https://github.com/dashpay/platform/pull/6259) — areas: wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6264 fix(platform-wallet-storage): keep a DashPay contact payable after it rotates its payment xpub](https://github.com/dashpay/platform/pull/6264) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/storage-verified-instant-locks · areas: wallet-storage
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6886 fix(platform-wallet): keep shielded receipts separate from sends in the same scan](https://github.com/dashpay/platform/pull/6886) — ✋ changes requested · areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7343 fix(kotlin-sdk): ship the DataStore keep rule that minified apps need](https://github.com/dashpay/platform/pull/7343) — areas: kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7344 fix(dashmate): stop status from crashing without Platform](https://github.com/dashpay/platform/pull/7344) — areas: dashmate · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7346 feat(platform-wallet): sign and submit a state transition an app built](https://github.com/dashpay/platform/pull/7346) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7347 fix(dashmate): request the string form of Core's RPC warnings](https://github.com/dashpay/platform/pull/7347) — 🔴 CI failing · areas: dashmate · Policy: waiting-build
  - Blocker: The build must pass before a human is asked
- [dashpay/platform#7349 feat(platform): explore a Rust consensus engine that matches Tenderdash](https://github.com/dashpay/platform/pull/7349) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1691 fix(rpc-json)!: read the \`warnings\` array of Dash Core 24.1](https://github.com/dashpay/rust-dashcore/pull/1691) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#6886 fix(platform-wallet): keep shielded receipts separate from sends in the same scan](https://github.com/dashpay/platform/pull/6886) — ✋ changes requested · areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="pastapastapasta-ready-for-human"></a>
#### Ready for human (5)
- [dashpay/platform#6259 fix(platform-wallet-storage): drop InstantSend locks stored before they were verified](https://github.com/dashpay/platform/pull/6259) — areas: wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7343 fix(kotlin-sdk): ship the DataStore keep rule that minified apps need](https://github.com/dashpay/platform/pull/7343) — areas: kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1691 fix(rpc-json)!: read the \`warnings\` array of Dash Core 24.1](https://github.com/dashpay/rust-dashcore/pull/1691) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#6886 fix(platform-wallet): keep shielded receipts separate from sends in the same scan](https://github.com/dashpay/platform/pull/6886) — ✋ changes requested · areas: rs-platform-wallet · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="pastapastapasta-ci-failing"></a>
#### CI Failing (1)
- [dashpay/platform#7347 fix(dashmate): request the string form of Core's RPC warnings](https://github.com/dashpay/platform/pull/7347) — 🔴 CI failing · areas: dashmate · Policy: waiting-build
  - Blocker: The build must pass before a human is asked

<a id="pastapastapasta-draft"></a>
#### Draft (12)
- [dashpay/platform#5786 feat(sdk): tri-state quorum lookups, bounded funding retries and a DPNS contest policy in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5786) — 3 unresolved (3 bot) · 45 days stale · ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-platform-wallet, rust-sdk, js-wasm-sdk, fallback · Policy: draft
  - Top thread: "✅ **Resolved** at \`e46d43eb\`; see the replies below." — 45 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — 1 unresolved (1 bot) · 76 days stale · 📝 draft · areas: github, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Correct the claim that PV13 reaches the V0 proof decoder**" — 76 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 🔴 CI failing · 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5475 feat(sdk): forward DashPay profiles, invitations and masternode voting in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5475) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5610 perf(sdk): verify each block's signature once instead of on every proved response](https://github.com/dashpay/platform/pull/5610) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5802 fix(platform-wallet-storage): don't look for or count non-funds used addresses as unresolved](https://github.com/dashpay/platform/pull/5802) — ⚠ merge conflict · 📝 draft · areas: wallet-storage, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6042 feat(platform-wallet-ffi): prefetch shielded spend anchors when a send screen opens](https://github.com/dashpay/platform/pull/6042) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7349 feat(platform): explore a Rust consensus engine that matches Tenderdash](https://github.com/dashpay/platform/pull/7349) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-stale"></a>
#### Stale (10)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state (protocol v15)](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 78 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 78 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6370 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/6370) — 10 unresolved (10 bot) · 24 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive-abci, fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/platform/issues/6374) at \`d3ed…" — 24 days old
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 24 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 24 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 23 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 23 days old
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6264 fix(platform-wallet-storage): keep a DashPay contact payable after it rotates its payment xpub](https://github.com/dashpay/platform/pull/6264) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/storage-verified-instant-locks · areas: wallet-storage
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-clean"></a>
#### Clean (7)
- [dashpay/platform#6259 fix(platform-wallet-storage): drop InstantSend locks stored before they were verified](https://github.com/dashpay/platform/pull/6259) — areas: wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7343 fix(kotlin-sdk): ship the DataStore keep rule that minified apps need](https://github.com/dashpay/platform/pull/7343) — areas: kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7344 fix(dashmate): stop status from crashing without Platform](https://github.com/dashpay/platform/pull/7344) — areas: dashmate · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/platform#7346 feat(platform-wallet): sign and submit a state transition an app built](https://github.com/dashpay/platform/pull/7346) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-build
  - Blocker: Waiting for the build to finish
- [dashpay/rust-dashcore#1691 fix(rpc-json)!: read the \`warnings\` array of Dash Core 24.1](https://github.com/dashpay/rust-dashcore/pull/1691) — areas: fallback · Policy: ready-for-human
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

<a id="kwvg"></a>
### @kwvg
<a id="kwvg-open"></a>
#### Open (3)
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: re-export ML-DSA-65, ML-KEM-768 and SLH-DSA-SHA2-128s from \`dash-pkc\`, split Platform-specific crypto to \`platform\`](https://github.com/dashpay/rust-dashcore/pull/1681) — 📝 draft · areas: key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1682 build: bump \`base-sdk\` crates, optimize \`dash-pkc\` and its arithmetic in \`dev\` profile builds](https://github.com/dashpay/rust-dashcore/pull/1682) — ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`
- [dashpay/tenderdash#1754 build(deps)!: replace BLS12-381 implementation from \`dashpay/bls-signatures\` with \`dash-pkc\` from \`dashpay/base-sdk\`](https://github.com/dashpay/tenderdash/pull/1754) — ⏸ deferred · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="kwvg-needs-action"></a>
#### Needs action (1)
- [dashpay/rust-dashcore#1682 build: bump \`base-sdk\` crates, optimize \`dash-pkc\` and its arithmetic in \`dev\` profile builds](https://github.com/dashpay/rust-dashcore/pull/1682) — ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="kwvg-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/tenderdash#1754 build(deps)!: replace BLS12-381 implementation from \`dashpay/bls-signatures\` with \`dash-pkc\` from \`dashpay/base-sdk\`](https://github.com/dashpay/tenderdash/pull/1754) — ⏸ deferred · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="kwvg-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/rust-dashcore#1682 build: bump \`base-sdk\` crates, optimize \`dash-pkc\` and its arithmetic in \`dev\` profile builds](https://github.com/dashpay/rust-dashcore/pull/1682) — ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="kwvg-deferred"></a>
#### Deferred (1)
- [dashpay/tenderdash#1754 build(deps)!: replace BLS12-381 implementation from \`dashpay/bls-signatures\` with \`dash-pkc\` from \`dashpay/base-sdk\`](https://github.com/dashpay/tenderdash/pull/1754) — ⏸ deferred · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="kwvg-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1681 refactor(dashcore-crypto)!: re-export ML-DSA-65, ML-KEM-768 and SLH-DSA-SHA2-128s from \`dash-pkc\`, split Platform-specific crypto to \`platform\`](https://github.com/dashpay/rust-dashcore/pull/1681) — 📝 draft · areas: key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="bfoss765"></a>
### @bfoss765
<a id="bfoss765-open"></a>
#### Open (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 113 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 113 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 113 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 113 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="bfoss765-draft"></a>
#### Draft (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 113 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 113 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 113 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 113 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="thephez"></a>
### @thephez
<a id="thephez-open"></a>
#### Open (1)
- [dashpay/platform#6466 fix(wasm-sdk): allow transferring a document to its owner to clear its price](https://github.com/dashpay/platform/pull/6466) — 🔴 CI failing · areas: rs-drive-abci, js-wasm-sdk · Policy: waiting-build
  - Blocker: The build must pass before this can merge

<a id="thephez-ci-failing"></a>
#### CI Failing (1)
- [dashpay/platform#6466 fix(wasm-sdk): allow transferring a document to its owner to clear its price](https://github.com/dashpay/platform/pull/6466) — 🔴 CI failing · areas: rs-drive-abci, js-wasm-sdk · Policy: waiting-build
  - Blocker: The build must pass before this can merge

## Methodology
Generated nightly by [pr-hygiene](https://github.com/dashpay/stale_prs_are_bad). A thread counts as "unresolved" when it is open, not outdated, has a comment from someone other than the PR author, and the most recent comment is from a reviewer. **Dirty** = at least one such thread. **Unresolved Comments** = at least one such thread. **Changes Requested** = no unresolved threads but a reviewer's most recent review is CHANGES_REQUESTED (still blocking until someone re-approves or dismisses). **Deferred** = carries a configured deferred label (e.g. `postponed`) — visible but not counted toward unresolved-comment counts. **Stale** = targets a non-default branch OR hasn't been touched in the configured threshold (default 120 days, but clean PRs are never reclassified as stale). **Draft** = the PR is still marked draft on GitHub. **CI failing** = no unresolved comments, no changes-requested, but the latest commit's status check is failing. **Clean** = open, not draft, not deferred, not stale, no unresolved comments, no changes-requested, CI green. **Needs action** further requires changes-requested, merge conflict, or that the reviewer commented more recently than the author last pushed. **Ready for human** counts a person's own PRs that the shared review engine marks `ready-for-human` or `ready-to-merge`; each PR bullet shows the engine's state as `Policy:` with its blockers. **Ready for Review** counts clean PRs (authored by someone else) where this person owes a review: the union of the shared policy's routing (owners and reviewers of every area the changed files fall into, or the repository fallback for files no area claims) and GitHub's explicit review requests. The author is never routed to their own PR, and anyone who has already submitted any review is excluded — their job is done. `⚠ ownership unresolved` marks areas whose roster the policy still lists as open. Configurable via [`https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml`](https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml)—edit defaults there; ownership lives in `policies/`.
