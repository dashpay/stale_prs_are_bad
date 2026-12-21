---
---
# PR Hygiene Report
*Last updated: 2026-12-21 12:12 UTC · commit 4ee32fd*

## Summary
- Open PRs: **201** (40 clean · 3 CI failing · 10 changes requested · 28 unresolved comments · 10 deferred · 39 draft · 71 stale)
- PRs needing author action: **40**
- Total unresolved comments: **241**
- dashpay/platform: **124** open (28 clean · 1 CI failing · 7 changes requested · 14 unresolved comments · 7 deferred · 19 draft · 48 stale) · engine: 39 draft · 14 ready-for-human · 15 waiting-author · 15 waiting-bots · 1 waiting-build · 14 waiting-self-review · 26 no verdict
- dashpay/rust-dashcore: **30** open (5 clean · 2 CI failing · 3 changes requested · 3 unresolved comments · 0 deferred · 15 draft · 2 stale) · engine: 15 draft · 2 ready-for-human · 9 waiting-author · 2 waiting-self-review · 2 no verdict
- dashpay/tenderdash: **18** open (5 clean · 0 CI failing · 0 changes requested · 2 unresolved comments · 1 deferred · 1 draft · 9 stale) · engine: 7 draft · 6 ready-for-human · 1 ready-to-merge · 1 waiting-author · 3 waiting-self-review
- dashpay/grovedb: **8** open (1 clean · 0 CI failing · 0 changes requested · 0 unresolved comments · 0 deferred · 2 draft · 5 stale) · engine: 2 draft · 1 ready-for-human · 5 no verdict
- dashpay/dash-evo-tool: **21** open (1 clean · 0 CI failing · 0 changes requested · 9 unresolved comments · 2 deferred · 2 draft · 7 stale) · engine: 4 draft · 1 ready-for-human · 9 waiting-author · 1 waiting-self-review · 6 no verdict

## Scoreboard
_Sort: unresolved-comments desc → needs-action desc → ready-for-review desc. Click any number to jump to the specific PRs it covers._

| Author | Open | Clean | CI failing | Unresolved Comments | Changes Requested | Deferred | Draft | Stale | Needs action | Ready for human | Total Unresolved Comments | Ready for Review | Δ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [@Claudius-Maginificent](#claudius-maginificent) | [55](#claudius-maginificent-open) | [4](#claudius-maginificent-clean) | — | [16](#claudius-maginificent-unresolved-comments) | — | [6](#claudius-maginificent-deferred) | [4](#claudius-maginificent-draft) | [25](#claudius-maginificent-stale) | [16](#claudius-maginificent-needs-action) | [8](#claudius-maginificent-ready-for-human) | [93](#claudius-maginificent-unresolved-comments) | — | ↑ 2 |
| [@lklimek](#lklimek) | [17](#lklimek-open) | [1](#lklimek-clean) | [1](#lklimek-ci-failing) | [4](#lklimek-unresolved-comments) | — | [3](#lklimek-deferred) | [2](#lklimek-draft) | [6](#lklimek-stale) | [6](#lklimek-needs-action) | — | [8](#lklimek-unresolved-comments) | [14](#lklimek-ready-for-review) | — |
| [@ZocoLini](#zocolini) | [8](#zocolini-open) | [4](#zocolini-clean) | [1](#zocolini-ci-failing) | [2](#zocolini-unresolved-comments) | [1](#zocolini-changes-requested) | — | — | — | [3](#zocolini-needs-action) | [2](#zocolini-ready-for-human) | [3](#zocolini-unresolved-comments) | [20](#zocolini-ready-for-review) | ↓ 5 |
| [@llbartekll](#llbartekll) | [9](#llbartekll-open) | [4](#llbartekll-clean) | — | [1](#llbartekll-unresolved-comments) | [3](#llbartekll-changes-requested) | — | [1](#llbartekll-draft) | — | [4](#llbartekll-needs-action) | [3](#llbartekll-ready-for-human) | [1](#llbartekll-unresolved-comments) | [14](#llbartekll-ready-for-review) | ↑ 2 |
| [@QuantumExplorer](#quantumexplorer) | [28](#quantumexplorer-open) | [12](#quantumexplorer-clean) | — | [1](#quantumexplorer-unresolved-comments) | [1](#quantumexplorer-changes-requested) | — | [1](#quantumexplorer-draft) | [13](#quantumexplorer-stale) | [3](#quantumexplorer-needs-action) | — | [56](#quantumexplorer-unresolved-comments) | [11](#quantumexplorer-ready-for-review) | — |
| [@PastaPastaPasta](#pastapastapasta) | [27](#pastapastapasta-open) | [4](#pastapastapasta-clean) | — | [1](#pastapastapasta-unresolved-comments) | [1](#pastapastapasta-changes-requested) | — | [10](#pastapastapasta-draft) | [11](#pastapastapasta-stale) | [2](#pastapastapasta-needs-action) | [5](#pastapastapasta-ready-for-human) | [25](#pastapastapasta-unresolved-comments) | — | ↓ 2 |
| [@HashEngineering](#hashengineering) | [6](#hashengineering-open) | — | — | [1](#hashengineering-unresolved-comments) | — | — | [3](#hashengineering-draft) | [2](#hashengineering-stale) | [1](#hashengineering-needs-action) | — | [10](#hashengineering-unresolved-comments) | [19](#hashengineering-ready-for-review) | — |
| [@romchornyi](#romchornyi) | [12](#romchornyi-open) | [4](#romchornyi-clean) | — | [1](#romchornyi-unresolved-comments) | — | — | [3](#romchornyi-draft) | [4](#romchornyi-stale) | [1](#romchornyi-needs-action) | [4](#romchornyi-ready-for-human) | [36](#romchornyi-unresolved-comments) | [14](#romchornyi-ready-for-review) | — |
| [@thepastaclaw](#thepastaclaw) | [1](#thepastaclaw-open) | — | — | [1](#thepastaclaw-unresolved-comments) | — | — | — | — | — | — | [2](#thepastaclaw-unresolved-comments) | — | — |
| [@ktechmidas](#ktechmidas) | [2](#ktechmidas-open) | [1](#ktechmidas-clean) | — | — | [1](#ktechmidas-changes-requested) | — | — | — | [1](#ktechmidas-needs-action) | — | — | [4](#ktechmidas-ready-for-review) | — |
| [@xdustinface](#xdustinface) | [13](#xdustinface-open) | [1](#xdustinface-clean) | [1](#xdustinface-ci-failing) | — | [1](#xdustinface-changes-requested) | — | [9](#xdustinface-draft) | [1](#xdustinface-stale) | [1](#xdustinface-needs-action) | — | — | [4](#xdustinface-ready-for-review) | — |
| [@DCG-Claude](#dcg-claude) | [3](#dcg-claude-open) | — | — | — | [1](#dcg-claude-changes-requested) | — | — | [2](#dcg-claude-stale) | [1](#dcg-claude-needs-action) | — | — | — | — |
| [@kwvg](#kwvg) | [3](#kwvg-open) | — | — | — | [1](#kwvg-changes-requested) | [1](#kwvg-deferred) | [1](#kwvg-draft) | — | [1](#kwvg-needs-action) | [1](#kwvg-ready-for-human) | — | — | — |
| [@shumkov](#shumkov) | [14](#shumkov-open) | [4](#shumkov-clean) | — | — | — | — | [3](#shumkov-draft) | [7](#shumkov-stale) | — | [1](#shumkov-ready-for-human) | — | [23](#shumkov-ready-for-review) | ↓ 2 |
| [@bfoss765](#bfoss765) | [2](#bfoss765-open) | — | — | — | — | — | [2](#bfoss765-draft) | — | — | — | [7](#bfoss765-unresolved-comments) | — | — |
| [@thephez](#thephez) | [1](#thephez-open) | [1](#thephez-clean) | — | — | — | — | — | — | — | [1](#thephez-ready-for-human) | — | — | ↓ 1 |

## Per-author detail

<a id="claudius-maginificent"></a>
### @Claudius-Maginificent
<a id="claudius-maginificent-open"></a>
#### Open (55)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 31 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 31 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6797 fix(platform): check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 13 unresolved (3 CodeRabbit, 10 bot) · 12 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 12 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6346 fix(sdk): reject duplicate identity top-ups and retry chain-lock height lag](https://github.com/dashpay/platform/pull/6346) — 6 unresolved (6 bot) · 18 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A malformed consensus-error header disappears from the recorded response**" — 18 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 11 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 11 days old
- [dashpay/platform#5787 fix(platform-wallet): classify asset locks funding foreign credits as outgoing](https://github.com/dashpay/platform/pull/5787) — 6 unresolved (4 CodeRabbit, 2 bot) · 7 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1344 fix(wallet): keep secret writes out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1344) — 7 unresolved (4 CodeRabbit, 3 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The imported-key race test pauses before either write and misses the metadata-first recovery path**" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 8 unresolved (4 CodeRabbit, 4 bot) · 3 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 33 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 33 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6826 fix(platform-wallet): refuse to overwrite a contactInfo document the wallet cannot fully read](https://github.com/dashpay/platform/pull/6826) — 4 unresolved (4 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-contact-info-keep-accepted-accounts · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Exhaustive wallet-error handlers can stop compiling on SDK upgrade**" — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 3 unresolved (1 CodeRabbit, 2 bot) · 18 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 18 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 CodeRabbit) · 12 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 12 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — 5 unresolved (2 CodeRabbit, 3 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 10 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 32 days stale · ✋ changes requested · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 32 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 27 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 27 days old
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 3 days stale · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Core Max can quote a lower fee than the transaction actually pays**" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 13 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 13 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6682 fix(platform-wallet): pass over a key that cannot sign in a pool purchase](https://github.com/dashpay/platform/pull/6682) — 1 unresolved (1 bot) · 13 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🔴 Blocking: The shielded token-pool test file conflicts with current v5.2-dev**" — 13 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-platform-wallet, rust-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A tracked node can show its original P2SH address after rewards move to a split payout**" — 11 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 9 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 9 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1331 fix(tokens): offer Create in the creator footer](https://github.com/dashpay/dash-evo-tool/pull/1331) — 1 unresolved (1 CodeRabbit) · 3 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1353 fix(wallet): spend only final coins and top up other wallets' identities](https://github.com/dashpay/dash-evo-tool/pull/1353) — 1 unresolved (1 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets chore/bump-platform-e6456e49 · areas: fallback
  - Top thread: "🔴 Blocking: An unfinished own-identity top-up allows a second funding transaction**" — 0 days old
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Apply the document-create verdict in DPP signing preflight**" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/dash-evo-tool#1272 fix(wallet): make Clear Database find what to delete from durable records](https://github.com/dashpay/dash-evo-tool/pull/1272) — 📝 draft · ⏸ deferred · ⚠ routing unavailable: no changed-file evidence · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 🐢 targets fix/token-creator-create-footer · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: no review within the configured window
- [dashpay/platform#3549 test(platform-wallet): e2e framework + full test suite — triage pins, Found-*/PA-* guards, fail-closed persist, Stage-2 merge](https://github.com/dashpay/platform/pull/3549) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5384 fix(platform-wallet)!: persist chain truncations so a stored wallet follows a reorg](https://github.com/dashpay/platform/pull/5384) — ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5417 fix(platform-wallet): own per-wallet transaction accounting in Rust for SwiftData](https://github.com/dashpay/platform/pull/5417) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5546 fix(platform-wallet): pin HASH160 DashPay contact signing and report a missing profile or contactInfo key as not sent](https://github.com/dashpay/platform/pull/5546) — 📝 draft · 🐢 targets fix/platform-wallet-contract-key-limits · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5644 fix!: follow DIP-11 key rules when disabling keys and reading contact requests](https://github.com/dashpay/platform/pull/5644) — 📝 draft · ⏸ deferred · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5783 fix(wallet-storage): reconcile historical AssetUnlock identities](https://github.com/dashpay/platform/pull/5783) — 📝 draft · 🐢 targets chore/storage-drop-unreachable-refill-guard · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5961 fix(platform-wallet): don't pick a limited key to sign a data contract create or update](https://github.com/dashpay/platform/pull/5961) — 📝 draft · 🐢 targets feat/platform-wallet-signing-requirement · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6027 feat(platform-wallet): return the proved block height with a withdrawal's remaining balance](https://github.com/dashpay/platform/pull/6027) — ⚠ merge conflict · 📝 draft · 🐢 targets feat/mn-key-reference · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6028 feat(platform-wallet): withdraw masternode credits with a wallet master-key provider or a host signer](https://github.com/dashpay/platform/pull/6028) — 📝 draft · 🐢 targets feat/mn-withdrawal-height · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6295 fix(platform-wallet)!: discover identities whose master key is ECDSA_HASH160](https://github.com/dashpay/platform/pull/6295) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6798 fix(platform-wallet): let the host's last shielded sync request win over a tree rebuild](https://github.com/dashpay/platform/pull/6798) — 📝 draft · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback
- [dashpay/platform#6799 fix(platform-wallet): keep saving notes and spends when the shielded tree is inconsistent](https://github.com/dashpay/platform/pull/6799) — 📝 draft · 🐢 targets fix/platform-wallet-rebuild-host-intents · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1710 feat(store)!: prune sidecars outside the retention window](https://github.com/dashpay/tenderdash/pull/1710) — areas: fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1711 feat(rpc): serve witnesses and witness bases](https://github.com/dashpay/tenderdash/pull/1711) — 🐢 targets feat/store-prune-sidecars · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1715 feat(consensus)!: enable CONSENSUS_VERSION_3](https://github.com/dashpay/tenderdash/pull/1715) — 🐢 targets feat/rpc-witnesses · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1716 feat(blocksync): omit witnesses below an operator's trust anchor](https://github.com/dashpay/tenderdash/pull/1716) — 🐢 targets feat/consensus-enable-version-3 · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1720 test(consensus): cover restart from stored activation responses](https://github.com/dashpay/tenderdash/pull/1720) — 📝 draft · 🐢 targets feat/blocksync-trust-anchor · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1737 refactor: collect SegWit stack follow-ups](https://github.com/dashpay/tenderdash/pull/1737) — ⚠ merge conflict · 📝 draft · 🐢 targets test/replay-stored-activation · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1739 refactor(consensus): move proposal creation helper into tests](https://github.com/dashpay/tenderdash/pull/1739) — 📝 draft · 🐢 targets chore/segwit-stack-followups · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1753 fix(blocksync): use witness archive peers on demand](https://github.com/dashpay/tenderdash/pull/1753) — 📝 draft · 🐢 targets test/move-create-proposal-block · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1755 fix(consensus): reject explicitly zero genesis parameter groups](https://github.com/dashpay/tenderdash/pull/1755) — 📝 draft · 🐢 targets fix/witness-archive-peer-fallback · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-needs-action"></a>
#### Needs action (16)
- [dashpay/platform#6797 fix(platform): check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 13 unresolved (3 CodeRabbit, 10 bot) · 12 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 12 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5787 fix(platform-wallet): classify asset locks funding foreign credits as outgoing](https://github.com/dashpay/platform/pull/5787) — 6 unresolved (4 CodeRabbit, 2 bot) · 7 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1344 fix(wallet): keep secret writes out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1344) — 7 unresolved (4 CodeRabbit, 3 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The imported-key race test pauses before either write and misses the metadata-first recovery path**" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 8 unresolved (4 CodeRabbit, 4 bot) · 3 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 33 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 33 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 3 unresolved (1 CodeRabbit, 2 bot) · 18 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 18 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 CodeRabbit) · 12 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 12 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — 5 unresolved (2 CodeRabbit, 3 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 10 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 3 days stale · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Core Max can quote a lower fee than the transaction actually pays**" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 13 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 13 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-platform-wallet, rust-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A tracked node can show its original P2SH address after rewards move to a split payout**" — 11 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 9 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 9 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1331 fix(tokens): offer Create in the creator footer](https://github.com/dashpay/dash-evo-tool/pull/1331) — 1 unresolved (1 CodeRabbit) · 3 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Apply the document-create verdict in DPP signing preflight**" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="claudius-maginificent-ready-for-human"></a>
#### Ready for human (8)
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 🐢 targets fix/token-creator-create-footer · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: no review within the configured window
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1710 feat(store)!: prune sidecars outside the retention window](https://github.com/dashpay/tenderdash/pull/1710) — areas: fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1711 feat(rpc): serve witnesses and witness bases](https://github.com/dashpay/tenderdash/pull/1711) — 🐢 targets feat/store-prune-sidecars · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1715 feat(consensus)!: enable CONSENSUS_VERSION_3](https://github.com/dashpay/tenderdash/pull/1715) — 🐢 targets feat/rpc-witnesses · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1716 feat(blocksync): omit witnesses below an operator's trust anchor](https://github.com/dashpay/tenderdash/pull/1716) — 🐢 targets feat/consensus-enable-version-3 · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-unresolved-comments"></a>
#### Unresolved Comments (16)
- [dashpay/platform#6797 fix(platform): check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 13 unresolved (3 CodeRabbit, 10 bot) · 12 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 12 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5787 fix(platform-wallet): classify asset locks funding foreign credits as outgoing](https://github.com/dashpay/platform/pull/5787) — 6 unresolved (4 CodeRabbit, 2 bot) · 7 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 7 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1344 fix(wallet): keep secret writes out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1344) — 7 unresolved (4 CodeRabbit, 3 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The imported-key race test pauses before either write and misses the metadata-first recovery path**" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1350 docs: require a real-app GUI test before human review of GUI-changing PRs](https://github.com/dashpay/dash-evo-tool/pull/1350) — 8 unresolved (4 CodeRabbit, 4 bot) · 3 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 33 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 33 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 3 unresolved (1 CodeRabbit, 2 bot) · 18 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 18 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 CodeRabbit) · 12 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 12 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#7267 fix(platform-wallet)!: refuse a stale masternode list in the remaining blocking reads](https://github.com/dashpay/platform/pull/7267) — 5 unresolved (2 CodeRabbit, 3 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 10 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 10 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev de5371a3](https://github.com/dashpay/dash-evo-tool/pull/1339) — 2 unresolved (2 bot) · 3 days stale · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Core Max can quote a lower fee than the transaction actually pays**" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 13 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 13 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-platform-wallet, rust-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A tracked node can show its original P2SH address after rewards move to a split payout**" — 11 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 9 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 9 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1331 fix(tokens): offer Create in the creator footer](https://github.com/dashpay/dash-evo-tool/pull/1331) — 1 unresolved (1 CodeRabbit) · 3 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 1 unresolved (1 bot) · 0 days stale · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Apply the document-create verdict in DPP signing preflight**" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="claudius-maginificent-deferred"></a>
#### Deferred (6)
- [dashpay/dash-evo-tool#1272 fix(wallet): make Clear Database find what to delete from durable records](https://github.com/dashpay/dash-evo-tool/pull/1272) — 📝 draft · ⏸ deferred · ⚠ routing unavailable: no changed-file evidence · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#3549 test(platform-wallet): e2e framework + full test suite — triage pins, Found-*/PA-* guards, fail-closed persist, Stage-2 merge](https://github.com/dashpay/platform/pull/3549) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5384 fix(platform-wallet)!: persist chain truncations so a stored wallet follows a reorg](https://github.com/dashpay/platform/pull/5384) — ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5417 fix(platform-wallet): own per-wallet transaction accounting in Rust for SwiftData](https://github.com/dashpay/platform/pull/5417) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5644 fix!: follow DIP-11 key rules when disabling keys and reading contact requests](https://github.com/dashpay/platform/pull/5644) — 📝 draft · ⏸ deferred · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6295 fix(platform-wallet)!: discover identities whose master key is ECDSA_HASH160](https://github.com/dashpay/platform/pull/6295) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-draft"></a>
#### Draft (4)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 31 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 31 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6346 fix(sdk): reject duplicate identity top-ups and retry chain-lock height lag](https://github.com/dashpay/platform/pull/6346) — 6 unresolved (6 bot) · 18 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A malformed consensus-error header disappears from the recorded response**" — 18 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6682 fix(platform-wallet): pass over a key that cannot sign in a pool purchase](https://github.com/dashpay/platform/pull/6682) — 1 unresolved (1 bot) · 13 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🔴 Blocking: The shielded token-pool test file conflicts with current v5.2-dev**" — 13 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-stale"></a>
#### Stale (25)
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 11 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 11 days old
- [dashpay/platform#6826 fix(platform-wallet): refuse to overwrite a contactInfo document the wallet cannot fully read](https://github.com/dashpay/platform/pull/6826) — 4 unresolved (4 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-contact-info-keep-accepted-accounts · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Exhaustive wallet-error handlers can stop compiling on SDK upgrade**" — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 32 days stale · ✋ changes requested · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 32 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 27 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 27 days old
- [dashpay/dash-evo-tool#1353 fix(wallet): spend only final coins and top up other wallets' identities](https://github.com/dashpay/dash-evo-tool/pull/1353) — 1 unresolved (1 bot) · 0 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets chore/bump-platform-e6456e49 · areas: fallback
  - Top thread: "🔴 Blocking: An unfinished own-identity top-up allows a second funding transaction**" — 0 days old
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 🐢 targets fix/token-creator-create-footer · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: no review within the configured window
- [dashpay/platform#5546 fix(platform-wallet): pin HASH160 DashPay contact signing and report a missing profile or contactInfo key as not sent](https://github.com/dashpay/platform/pull/5546) — 📝 draft · 🐢 targets fix/platform-wallet-contract-key-limits · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5783 fix(wallet-storage): reconcile historical AssetUnlock identities](https://github.com/dashpay/platform/pull/5783) — 📝 draft · 🐢 targets chore/storage-drop-unreachable-refill-guard · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5961 fix(platform-wallet): don't pick a limited key to sign a data contract create or update](https://github.com/dashpay/platform/pull/5961) — 📝 draft · 🐢 targets feat/platform-wallet-signing-requirement · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6027 feat(platform-wallet): return the proved block height with a withdrawal's remaining balance](https://github.com/dashpay/platform/pull/6027) — ⚠ merge conflict · 📝 draft · 🐢 targets feat/mn-key-reference · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6028 feat(platform-wallet): withdraw masternode credits with a wallet master-key provider or a host signer](https://github.com/dashpay/platform/pull/6028) — 📝 draft · 🐢 targets feat/mn-withdrawal-height · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6798 fix(platform-wallet): let the host's last shielded sync request win over a tree rebuild](https://github.com/dashpay/platform/pull/6798) — 📝 draft · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback
- [dashpay/platform#6799 fix(platform-wallet): keep saving notes and spends when the shielded tree is inconsistent](https://github.com/dashpay/platform/pull/6799) — 📝 draft · 🐢 targets fix/platform-wallet-rebuild-host-intents · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/tenderdash#1711 feat(rpc): serve witnesses and witness bases](https://github.com/dashpay/tenderdash/pull/1711) — 🐢 targets feat/store-prune-sidecars · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1715 feat(consensus)!: enable CONSENSUS_VERSION_3](https://github.com/dashpay/tenderdash/pull/1715) — 🐢 targets feat/rpc-witnesses · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1716 feat(blocksync): omit witnesses below an operator's trust anchor](https://github.com/dashpay/tenderdash/pull/1716) — 🐢 targets feat/consensus-enable-version-3 · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1720 test(consensus): cover restart from stored activation responses](https://github.com/dashpay/tenderdash/pull/1720) — 📝 draft · 🐢 targets feat/blocksync-trust-anchor · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1737 refactor: collect SegWit stack follow-ups](https://github.com/dashpay/tenderdash/pull/1737) — ⚠ merge conflict · 📝 draft · 🐢 targets test/replay-stored-activation · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1739 refactor(consensus): move proposal creation helper into tests](https://github.com/dashpay/tenderdash/pull/1739) — 📝 draft · 🐢 targets chore/segwit-stack-followups · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1753 fix(blocksync): use witness archive peers on demand](https://github.com/dashpay/tenderdash/pull/1753) — 📝 draft · 🐢 targets test/move-create-proposal-block · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1755 fix(consensus): reject explicitly zero genesis parameter groups](https://github.com/dashpay/tenderdash/pull/1755) — 📝 draft · 🐢 targets fix/witness-archive-peer-fallback · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-clean"></a>
#### Clean (4)
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1710 feat(store)!: prune sidecars outside the retention window](https://github.com/dashpay/tenderdash/pull/1710) — areas: fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied

<a id="lklimek"></a>
### @lklimek
<a id="lklimek-open"></a>
#### Open (17)
- [dashpay/platform#6469 fix(platform-wallet): count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 3 unresolved (3 bot) · 18 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The raw task tracker lets new read paths bypass shutdown admission**" — 18 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 847bb611c36049cf3afb280d32cd2629ca8e9ce7
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 18 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 18 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Cancellation rejects a finality proof on a Built or Broadcast lock before the resume can use it**" — 11 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed e9cff2ae8b7d6dd5bf227022bcd822e46d78dab1
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — 1 unresolved (1 bot) · 0 days stale · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Automatic credit selection ranks a non-wallet P-384 key ahead of the wallet's composite key**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 73f278436d92d1a03c0680743960948ce1bd9c60
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 1 unresolved (1 bot) · 0 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Version-3 genesis synchrony \`&#123;&#125;\` is described as rejected but the code fills it with defaults**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed a969f401d3c61f5a3be2d92706caa0b7b7b18e11
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — 📝 draft · ⏸ deferred · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5220 fix(platform-wallet)!: replay recorded transaction history on load for every persister](https://github.com/dashpay/platform/pull/5220) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity, fallback
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6481 fix(platform-wallet): report a note beyond the rebuilt tree as retryable while a scan is pending](https://github.com/dashpay/platform/pull/6481) — 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#6482 test(platform-wallet): cover restored spend write-back through the bind path](https://github.com/dashpay/platform/pull/6482) — 📝 draft · 🐢 targets fix/shielded-retryable-witness-after-rebuild · areas: rs-platform-wallet
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — ⚠ merge conflict · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b0dee73b2d91a3761019bba4f6a0f81edfd07e00
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — ⚠ merge conflict · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 982be15435aa9ad575258d2d65d19994019ce040
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · 🐢 targets refactor/dpp-security-level-strongest · areas: dpp, rs-platform-wallet, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6676 ci: scan the commits a pull request adds for secrets with gitleaks](https://github.com/dashpay/platform/pull/6676) — 📝 draft · ⏸ deferred · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6907 fix(platform-wallet): keep credit-key ownership in its own evidence table](https://github.com/dashpay/platform/pull/6907) — 📝 draft · 🐢 targets fix/asset-lock-credit-direction · areas: rs-platform-wallet, wallet-storage
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1663 ci: route test parts by a per-slot runner list with hosted fallback](https://github.com/dashpay/tenderdash/pull/1663) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-needs-action"></a>
#### Needs action (6)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 18 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 18 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Cancellation rejects a finality proof on a Built or Broadcast lock before the resume can use it**" — 11 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed e9cff2ae8b7d6dd5bf227022bcd822e46d78dab1
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — 1 unresolved (1 bot) · 0 days stale · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Automatic credit selection ranks a non-wallet P-384 key ahead of the wallet's composite key**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 73f278436d92d1a03c0680743960948ce1bd9c60
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 1 unresolved (1 bot) · 0 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Version-3 genesis synchrony \`&#123;&#125;\` is described as rejected but the code fills it with defaults**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed a969f401d3c61f5a3be2d92706caa0b7b7b18e11
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — ⚠ merge conflict · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b0dee73b2d91a3761019bba4f6a0f81edfd07e00
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — ⚠ merge conflict · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 982be15435aa9ad575258d2d65d19994019ce040

<a id="lklimek-unresolved-comments"></a>
#### Unresolved Comments (4)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 18 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 18 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — 1 unresolved (1 bot) · 11 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Cancellation rejects a finality proof on a Built or Broadcast lock before the resume can use it**" — 11 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed e9cff2ae8b7d6dd5bf227022bcd822e46d78dab1
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — 1 unresolved (1 bot) · 0 days stale · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Automatic credit selection ranks a non-wallet P-384 key ahead of the wallet's composite key**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 73f278436d92d1a03c0680743960948ce1bd9c60
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 1 unresolved (1 bot) · 0 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Version-3 genesis synchrony \`&#123;&#125;\` is described as rejected but the code fills it with defaults**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed a969f401d3c61f5a3be2d92706caa0b7b7b18e11

<a id="lklimek-ci-failing"></a>
#### CI Failing (1)
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — ⚠ merge conflict · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed b0dee73b2d91a3761019bba4f6a0f81edfd07e00

<a id="lklimek-deferred"></a>
#### Deferred (3)
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — 📝 draft · ⏸ deferred · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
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
#### Stale (6)
- [dashpay/platform#6469 fix(platform-wallet): count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 3 unresolved (3 bot) · 18 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The raw task tracker lets new read paths bypass shutdown admission**" — 18 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 847bb611c36049cf3afb280d32cd2629ca8e9ce7
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6481 fix(platform-wallet): report a note beyond the rebuilt tree as retryable while a scan is pending](https://github.com/dashpay/platform/pull/6481) — 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#6482 test(platform-wallet): cover restored spend write-back through the bind path](https://github.com/dashpay/platform/pull/6482) — 📝 draft · 🐢 targets fix/shielded-retryable-witness-after-rebuild · areas: rs-platform-wallet
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · 🐢 targets refactor/dpp-security-level-strongest · areas: dpp, rs-platform-wallet, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6907 fix(platform-wallet): keep credit-key ownership in its own evidence table](https://github.com/dashpay/platform/pull/6907) — 📝 draft · 🐢 targets fix/asset-lock-credit-direction · areas: rs-platform-wallet, wallet-storage

<a id="lklimek-clean"></a>
#### Clean (1)
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — ⚠ merge conflict · areas: dpp, rs-platform-wallet, rust-sdk · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 982be15435aa9ad575258d2d65d19994019ce040

<a id="lklimek-ready-for-review"></a>
#### Ready for Review (14)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#5934 fix(platform-wallet): wipe host shielded rows inside Clear and keep identity accounts through it](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — by @romchornyi · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — by @shumkov · areas: dashmate, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 137287597994e27cbc938ec13aeaf27a2acfaffb
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — by @romchornyi · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — by @romchornyi · areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7285 fix(sdk): read a token's last perpetual claim without loading its contract first](https://github.com/dashpay/platform/pull/7285) — by @QuantumExplorer · areas: rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7287 fix(platform-wallet): list a contested name an identity joined as a contest, not as owned](https://github.com/dashpay/platform/pull/7287) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7289 fix(platform-wallet): store the fee of transactions the wallet funded](https://github.com/dashpay/platform/pull/7289) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — by @Claudius-Maginificent · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1740 ci: run unit tests and Go checks on self-hosted runners when configured](https://github.com/dashpay/tenderdash/pull/1740) — by @ktechmidas · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 64b3b92b2e51263b5da466b01b1abea5bb73785d

<a id="zocolini"></a>
### @ZocoLini
<a id="zocolini-open"></a>
#### Open (8)
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 3 days stale · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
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
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-needs-action"></a>
#### Needs action (3)
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 3 days stale · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="zocolini-ready-for-human"></a>
#### Ready for human (2)
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1647 fix(dash-spv)!: handle invalid peer data inside the sync managers](https://github.com/dashpay/rust-dashcore/pull/1647) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="zocolini-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/rust-dashcore#1679 fix(dashcore-crypto): keep ML-DSA keys off the stack](https://github.com/dashpay/rust-dashcore/pull/1679) — 2 unresolved (2 CodeRabbit) · 3 days stale · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 0 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 0 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="zocolini-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="zocolini-ci-failing"></a>
#### CI Failing (1)
- [dashpay/rust-dashcore#1685 fix(dash-spv): settle a \`notfound\` in one pass over the ledger](https://github.com/dashpay/rust-dashcore/pull/1685) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Review incomplete); fix or answer its threads, or post \`/manki review\`

<a id="zocolini-clean"></a>
#### Clean (4)
- [dashpay/rust-dashcore#1558 fix(dash-spv)!: report quorum lookups the masternode lists do not cover](https://github.com/dashpay/rust-dashcore/pull/1558) — areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1647 fix(dash-spv)!: handle invalid peer data inside the sync managers](https://github.com/dashpay/rust-dashcore/pull/1647) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="zocolini-ready-for-review"></a>
#### Ready for Review (20)
- [dashpay/platform#5934 fix(platform-wallet): wipe host shielded rows inside Clear and keep identity accounts through it](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — by @romchornyi · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — by @romchornyi · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6911 refactor(platform-wallet): give each wallet registration one owner for its state](https://github.com/dashpay/platform/pull/6911) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — by @romchornyi · areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — by @PastaPastaPasta · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — by @llbartekll · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7165 fix(platform-wallet): date a shielded payment received after the first scan by when a sync saw it](https://github.com/dashpay/platform/pull/7165) — by @romchornyi · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7287 fix(platform-wallet): list a contested name an identity joined as a contest, not as owned](https://github.com/dashpay/platform/pull/7287) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7288 fix(platform-wallet): scan watched token pools in every shielded sync pass](https://github.com/dashpay/platform/pull/7288) — by @QuantumExplorer · areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7289 fix(platform-wallet): store the fee of transactions the wallet funded](https://github.com/dashpay/platform/pull/7289) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7290 fix(platform-wallet)!: plain wallet error texts, and syncProfiles counts identities with a profile](https://github.com/dashpay/platform/pull/7290) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7291 fix(platform-wallet): read a paid private contact request back from its payment's block](https://github.com/dashpay/platform/pull/7291) — by @QuantumExplorer · areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7292 fix(platform-wallet): return a proved public contact request instead of paying for a private one](https://github.com/dashpay/platform/pull/7292) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1642 feat(dashcore-rpc)!: choose the wallet type in \`create_wallet\`](https://github.com/dashpay/rust-dashcore/pull/1642) — by @xdustinface · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 6d35bdaba540895f230edca9afc67b95c6d1accc

<a id="llbartekll"></a>
### @llbartekll
<a id="llbartekll-open"></a>
#### Open (9)
- [dashpay/platform#7139 fix(platform-wallet): refuse a transfer to an address type the network does not credit as not sent](https://github.com/dashpay/platform/pull/7139) — 1 unresolved (1 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: waiting-build
  - Top thread: "🟡 Suggestion: A cold wallet reports that unshielding itself is unavailable when only the destination type is inactive**" — 0 days old
  - Blocker: Waiting for the build to finish
- [dashpay/platform#6851 fix(platform-wallet): record the identity a registration asset lock already created](https://github.com/dashpay/platform/pull/6851) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6974 feat(platform-wallet)!: resume pending operations and let a host keep them in its storage](https://github.com/dashpay/platform/pull/6974) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7256 feat(swift-sdk): keep pending operations in SwiftData and show them in the example app](https://github.com/dashpay/platform/pull/7256) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="llbartekll-needs-action"></a>
#### Needs action (4)
- [dashpay/platform#7139 fix(platform-wallet): refuse a transfer to an address type the network does not credit as not sent](https://github.com/dashpay/platform/pull/7139) — 1 unresolved (1 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: waiting-build
  - Top thread: "🟡 Suggestion: A cold wallet reports that unshielding itself is unavailable when only the destination type is inactive**" — 0 days old
  - Blocker: Waiting for the build to finish
- [dashpay/platform#6974 feat(platform-wallet)!: resume pending operations and let a host keep them in its storage](https://github.com/dashpay/platform/pull/6974) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7256 feat(swift-sdk): keep pending operations in SwiftData and show them in the example app](https://github.com/dashpay/platform/pull/7256) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="llbartekll-ready-for-human"></a>
#### Ready for human (3)
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#7139 fix(platform-wallet): refuse a transfer to an address type the network does not credit as not sent](https://github.com/dashpay/platform/pull/7139) — 1 unresolved (1 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: waiting-build
  - Top thread: "🟡 Suggestion: A cold wallet reports that unshielding itself is unavailable when only the destination type is inactive**" — 0 days old
  - Blocker: Waiting for the build to finish

<a id="llbartekll-changes-requested"></a>
#### Changes Requested (3)
- [dashpay/platform#6974 feat(platform-wallet)!: resume pending operations and let a host keep them in its storage](https://github.com/dashpay/platform/pull/6974) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7256 feat(swift-sdk): keep pending operations in SwiftData and show them in the example app](https://github.com/dashpay/platform/pull/7256) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7259 feat(platform-wallet): hold a transfer or withdrawal from Platform addresses to a fee limit, and preflight a transfer](https://github.com/dashpay/platform/pull/7259) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity, github, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="llbartekll-draft"></a>
#### Draft (1)
- [dashpay/platform#6851 fix(platform-wallet): record the identity a registration asset lock already created](https://github.com/dashpay/platform/pull/6851) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="llbartekll-clean"></a>
#### Clean (4)
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-ready-for-review"></a>
#### Ready for Review (14)
- [dashpay/platform#5934 fix(platform-wallet): wipe host shielded rows inside Clear and keep identity accounts through it](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — by @romchornyi · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6911 refactor(platform-wallet): give each wallet registration one owner for its state](https://github.com/dashpay/platform/pull/6911) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — by @romchornyi · areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — by @PastaPastaPasta · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7165 fix(platform-wallet): date a shielded payment received after the first scan by when a sync saw it](https://github.com/dashpay/platform/pull/7165) — by @romchornyi · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7287 fix(platform-wallet): list a contested name an identity joined as a contest, not as owned](https://github.com/dashpay/platform/pull/7287) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7288 fix(platform-wallet): scan watched token pools in every shielded sync pass](https://github.com/dashpay/platform/pull/7288) — by @QuantumExplorer · areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7289 fix(platform-wallet): store the fee of transactions the wallet funded](https://github.com/dashpay/platform/pull/7289) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7290 fix(platform-wallet)!: plain wallet error texts, and syncProfiles counts identities with a profile](https://github.com/dashpay/platform/pull/7290) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7291 fix(platform-wallet): read a paid private contact request back from its payment's block](https://github.com/dashpay/platform/pull/7291) — by @QuantumExplorer · areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7292 fix(platform-wallet): return a proved public contact request instead of paying for a private one](https://github.com/dashpay/platform/pull/7292) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="quantumexplorer"></a>
### @QuantumExplorer
<a id="quantumexplorer-open"></a>
#### Open (28)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 19 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 19 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 48 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 48 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 48 days stale · ⚠ merge conflict · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 48 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 47 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 47 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 15 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 15 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 23 days stale · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 23 days old
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 45 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 45 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 15 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 15 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 15 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 15 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 15 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 15 days old
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#7274 fix(rs-sdk-ffi)!: return null for an identity, contract or token claim Platform proves absent](https://github.com/dashpay/platform/pull/7274) — ✋ changes requested · areas: rust-sdk-ffi, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7277 fix(react-native-example-app): keep secret fields masked on iOS](https://github.com/dashpay/platform/pull/7277) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 903863f01ce28719e251f45f4a20ce5a5bd083cb
- [dashpay/platform#7279 fix(sdk): price the hash of the signed bytes in the document create estimate](https://github.com/dashpay/platform/pull/7279) — areas: rs-drive, js-wasm-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7283 fix(react-native-example-app): expose text testIDs as accessibility identifiers on iOS](https://github.com/dashpay/platform/pull/7283) — areas: fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7285 fix(sdk): read a token's last perpetual claim without loading its contract first](https://github.com/dashpay/platform/pull/7285) — areas: rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7287 fix(platform-wallet): list a contested name an identity joined as a contest, not as owned](https://github.com/dashpay/platform/pull/7287) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7288 fix(platform-wallet): scan watched token pools in every shielded sync pass](https://github.com/dashpay/platform/pull/7288) — areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7289 fix(platform-wallet): store the fee of transactions the wallet funded](https://github.com/dashpay/platform/pull/7289) — areas: rs-platform-wallet, wallet-storage, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7290 fix(platform-wallet)!: plain wallet error texts, and syncProfiles counts identities with a profile](https://github.com/dashpay/platform/pull/7290) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7291 fix(platform-wallet): read a paid private contact request back from its payment's block](https://github.com/dashpay/platform/pull/7291) — areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7292 fix(platform-wallet): return a proved public contact request instead of paying for a private one](https://github.com/dashpay/platform/pull/7292) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-needs-action"></a>
#### Needs action (3)
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 45 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 45 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#7274 fix(rs-sdk-ffi)!: return null for an identity, contract or token claim Platform proves absent](https://github.com/dashpay/platform/pull/7274) — ✋ changes requested · areas: rust-sdk-ffi, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 45 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 45 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="quantumexplorer-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#7274 fix(rs-sdk-ffi)!: return null for an identity, contract or token claim Platform proves absent](https://github.com/dashpay/platform/pull/7274) — ✋ changes requested · areas: rust-sdk-ffi, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="quantumexplorer-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="quantumexplorer-stale"></a>
#### Stale (13)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 19 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 19 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 48 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 48 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 48 days stale · ⚠ merge conflict · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 48 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 47 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 47 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 15 days stale · ⚠ merge conflict · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 15 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 23 days stale · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 23 days old
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 15 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 15 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 15 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 15 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 15 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 15 days old
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback

<a id="quantumexplorer-clean"></a>
#### Clean (12)
- [dashpay/dash-evo-tool#1347 feat(masternodes): show Platform's emergency switches and vote on them](https://github.com/dashpay/dash-evo-tool/pull/1347) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed edfffc2e4228d6a850809395f78f94cd3343336f
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#7277 fix(react-native-example-app): keep secret fields masked on iOS](https://github.com/dashpay/platform/pull/7277) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 903863f01ce28719e251f45f4a20ce5a5bd083cb
- [dashpay/platform#7279 fix(sdk): price the hash of the signed bytes in the document create estimate](https://github.com/dashpay/platform/pull/7279) — areas: rs-drive, js-wasm-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7283 fix(react-native-example-app): expose text testIDs as accessibility identifiers on iOS](https://github.com/dashpay/platform/pull/7283) — areas: fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7285 fix(sdk): read a token's last perpetual claim without loading its contract first](https://github.com/dashpay/platform/pull/7285) — areas: rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7287 fix(platform-wallet): list a contested name an identity joined as a contest, not as owned](https://github.com/dashpay/platform/pull/7287) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7288 fix(platform-wallet): scan watched token pools in every shielded sync pass](https://github.com/dashpay/platform/pull/7288) — areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7289 fix(platform-wallet): store the fee of transactions the wallet funded](https://github.com/dashpay/platform/pull/7289) — areas: rs-platform-wallet, wallet-storage, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7290 fix(platform-wallet)!: plain wallet error texts, and syncProfiles counts identities with a profile](https://github.com/dashpay/platform/pull/7290) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7291 fix(platform-wallet): read a paid private contact request back from its payment's block](https://github.com/dashpay/platform/pull/7291) — areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7292 fix(platform-wallet): return a proved public contact request instead of paying for a private one](https://github.com/dashpay/platform/pull/7292) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-ready-for-review"></a>
#### Ready for Review (11)
- [dashpay/grovedb#1105 feat(storage): add nested transaction undo scopes](https://github.com/dashpay/grovedb/pull/1105) — by @shumkov · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#5934 fix(platform-wallet): wipe host shielded rows inside Clear and keep identity accounts through it](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6466 fix(wasm-sdk): allow transferring a document to its owner to clear its price](https://github.com/dashpay/platform/pull/6466) — by @thephez · areas: rs-drive-abci, js-wasm-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — by @shumkov · areas: dashmate, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 137287597994e27cbc938ec13aeaf27a2acfaffb
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — by @romchornyi · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — by @romchornyi · areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — by @PastaPastaPasta · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — by @llbartekll · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7260 feat(drive-abci)!: keep the kind of masternode payouts in protocol version 16](https://github.com/dashpay/platform/pull/7260) — by @shumkov · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c242db289301be28767303ed07ab1044cb4ae94c

<a id="pastapastapasta"></a>
### @PastaPastaPasta
<a id="pastapastapasta-open"></a>
#### Open (27)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state (protocol v15)](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 77 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 77 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6370 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/6370) — 10 unresolved (10 bot) · 24 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive-abci, fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/platform/issues/6374) at \`d3ed…" — 24 days old
- [dashpay/platform#5786 feat(sdk): tri-state quorum lookups, bounded funding retries and a DPNS contest policy in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5786) — 3 unresolved (3 bot) · 44 days stale · ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-platform-wallet, rust-sdk, js-wasm-sdk, fallback · Policy: draft
  - Top thread: "✅ **Resolved** at \`e46d43eb\`; see the replies below." — 44 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — 1 unresolved (1 bot) · 76 days stale · 📝 draft · areas: github, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Correct the claim that PV13 reaches the V0 proof decoder**" — 76 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 23 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 23 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 22 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 22 days old
- [dashpay/platform#6259 fix(platform-wallet-storage)!: restore only InstantSend locks stored as verified](https://github.com/dashpay/platform/pull/6259) — 1 unresolved (1 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-self-review
  - Top thread: "✅ **Withdrawn** at \`697f0204\`; see the replies below." — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 697f0204e3492a56dd5d5e146297dfc6498cdbbd
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 📝 draft · areas: github, fallback · Policy: draft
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
- [dashpay/platform#5934 fix(platform-wallet): wipe host shielded rows inside Clear and keep identity accounts through it](https://github.com/dashpay/platform/pull/5934) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6042 feat(platform-wallet-ffi): prefetch shielded spend anchors when a send screen opens](https://github.com/dashpay/platform/pull/6042) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6264 fix(platform-wallet-storage): keep a DashPay contact payable after it rotates its payment xpub](https://github.com/dashpay/platform/pull/6264) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/storage-verified-instant-locks · areas: wallet-storage
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6886 fix(platform-wallet): keep shielded receipts separate from sends in the same scan](https://github.com/dashpay/platform/pull/6886) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6911 refactor(platform-wallet): give each wallet registration one owner for its state](https://github.com/dashpay/platform/pull/6911) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — 📝 draft · 🐢 targets refactor/platform-wallet-ledger · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-needs-action"></a>
#### Needs action (2)
- [dashpay/platform#6259 fix(platform-wallet-storage)!: restore only InstantSend locks stored as verified](https://github.com/dashpay/platform/pull/6259) — 1 unresolved (1 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-self-review
  - Top thread: "✅ **Withdrawn** at \`697f0204\`; see the replies below." — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 697f0204e3492a56dd5d5e146297dfc6498cdbbd
- [dashpay/platform#6886 fix(platform-wallet): keep shielded receipts separate from sends in the same scan](https://github.com/dashpay/platform/pull/6886) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta-ready-for-human"></a>
#### Ready for human (5)
- [dashpay/platform#5934 fix(platform-wallet): wipe host shielded rows inside Clear and keep identity accounts through it](https://github.com/dashpay/platform/pull/5934) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6886 fix(platform-wallet): keep shielded receipts separate from sends in the same scan](https://github.com/dashpay/platform/pull/6886) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6911 refactor(platform-wallet): give each wallet registration one owner for its state](https://github.com/dashpay/platform/pull/6911) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#6259 fix(platform-wallet-storage)!: restore only InstantSend locks stored as verified](https://github.com/dashpay/platform/pull/6259) — 1 unresolved (1 bot) · 0 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-self-review
  - Top thread: "✅ **Withdrawn** at \`697f0204\`; see the replies below." — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 697f0204e3492a56dd5d5e146297dfc6498cdbbd

<a id="pastapastapasta-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#6886 fix(platform-wallet): keep shielded receipts separate from sends in the same scan](https://github.com/dashpay/platform/pull/6886) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta-draft"></a>
#### Draft (10)
- [dashpay/platform#5786 feat(sdk): tri-state quorum lookups, bounded funding retries and a DPNS contest policy in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5786) — 3 unresolved (3 bot) · 44 days stale · ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-platform-wallet, rust-sdk, js-wasm-sdk, fallback · Policy: draft
  - Top thread: "✅ **Resolved** at \`e46d43eb\`; see the replies below." — 44 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — 1 unresolved (1 bot) · 76 days stale · 📝 draft · areas: github, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Correct the claim that PV13 reaches the V0 proof decoder**" — 76 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 📝 draft · areas: github, fallback · Policy: draft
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
- [dashpay/rust-dashcore#1673 ci: run Manki reviews on light runners](https://github.com/dashpay/rust-dashcore/pull/1673) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-stale"></a>
#### Stale (11)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state (protocol v15)](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 77 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 77 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6370 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/6370) — 10 unresolved (10 bot) · 24 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive-abci, fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/platform/issues/6374) at \`d3ed…" — 24 days old
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 23 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 23 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 22 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 22 days old
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6264 fix(platform-wallet-storage): keep a DashPay contact payable after it rotates its payment xpub](https://github.com/dashpay/platform/pull/6264) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/storage-verified-instant-locks · areas: wallet-storage
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6940 fix(platform-wallet): store an identity's record again after the store refuses it](https://github.com/dashpay/platform/pull/6940) — 📝 draft · 🐢 targets refactor/platform-wallet-ledger · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-clean"></a>
#### Clean (4)
- [dashpay/platform#5934 fix(platform-wallet): wipe host shielded rows inside Clear and keep identity accounts through it](https://github.com/dashpay/platform/pull/5934) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6911 refactor(platform-wallet): give each wallet registration one owner for its state](https://github.com/dashpay/platform/pull/6911) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="hashengineering"></a>
### @HashEngineering
<a id="hashengineering-open"></a>
#### Open (6)
- [dashpay/platform#7094 feat(kotlin-sdk): plan a shielded spend with its exact fee and spend against the plan](https://github.com/dashpay/platform/pull/7094) — 7 unresolved (7 CodeRabbit) · 5 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity · Policy: draft
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 5 days old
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
- [dashpay/platform#7094 feat(kotlin-sdk): plan a shielded spend with its exact fee and spend against the plan](https://github.com/dashpay/platform/pull/7094) — 7 unresolved (7 CodeRabbit) · 5 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity · Policy: draft
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 5 days old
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
#### Ready for Review (19)
- [dashpay/platform#5934 fix(platform-wallet): wipe host shielded rows inside Clear and keep identity accounts through it](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — by @romchornyi · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — by @romchornyi · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6911 refactor(platform-wallet): give each wallet registration one owner for its state](https://github.com/dashpay/platform/pull/6911) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — by @romchornyi · areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — by @PastaPastaPasta · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — by @llbartekll · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7165 fix(platform-wallet): date a shielded payment received after the first scan by when a sync saw it](https://github.com/dashpay/platform/pull/7165) — by @romchornyi · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7287 fix(platform-wallet): list a contested name an identity joined as a contest, not as owned](https://github.com/dashpay/platform/pull/7287) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7288 fix(platform-wallet): scan watched token pools in every shielded sync pass](https://github.com/dashpay/platform/pull/7288) — by @QuantumExplorer · areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7289 fix(platform-wallet): store the fee of transactions the wallet funded](https://github.com/dashpay/platform/pull/7289) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7290 fix(platform-wallet)!: plain wallet error texts, and syncProfiles counts identities with a profile](https://github.com/dashpay/platform/pull/7290) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7291 fix(platform-wallet): read a paid private contact request back from its payment's block](https://github.com/dashpay/platform/pull/7291) — by @QuantumExplorer · areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7292 fix(platform-wallet): return a proved public contact request instead of paying for a private one](https://github.com/dashpay/platform/pull/7292) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="romchornyi"></a>
### @romchornyi
<a id="romchornyi-open"></a>
#### Open (12)
- [dashpay/platform#5930 feat(platform-wallet): record the payment intent of external asset locks](https://github.com/dashpay/platform/pull/5930) — 12 unresolved (12 bot) · 33 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-recipients-store · areas: rs-platform-wallet, rs-platform-wallet-ffi
  - Top thread: "✅ **Resolved** at \`a2ed9e10\`; see the replies below." — 33 days old
- [dashpay/platform#6273 feat(kotlin-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6273) — 10 unresolved (10 bot) · 26 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: kotlin-sdk, sdk-parity
  - Top thread: "🔴 Blocking: The Android wallet database cannot open after upgrading from the published 5.1 dev SDKs**" — 26 days old
- [dashpay/platform#6272 feat(swift-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6272) — 6 unresolved (6 bot) · 26 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: swift-sdk, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`c154235e\`; see the replies below." — 26 days old
- [dashpay/platform#5540 fix(platform-wallet): store externally supplied identity keys without a derivation breadcrumb](https://github.com/dashpay/platform/pull/5540) — 3 unresolved (3 bot) · 60 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`b25b2543\`; see the replies below." — 60 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5549 fix(platform-wallet-storage): restore DashPay contact address pools on SQLite load](https://github.com/dashpay/platform/pull/5549) — 3 unresolved (3 bot) · 59 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "✅ **Withdrawn** at \`2bee2705\`; see the replies below." — 59 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6736 feat(platform-wallet)!: type the shielded tip's missing name, missing address and changed recipient](https://github.com/dashpay/platform/pull/6736) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · 📝 draft · 🐢 targets feat/plan-bound-shielded-tip · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
  - Top thread: "🟡 Suggestion: A typed-name recipient moving to another identity is documented and exposed as only an address change**" — 3 days old
- [dashpay/platform#6549 feat(platform-wallet): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/6549) — 1 unresolved (1 bot) · 2 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: A successful tip can be sent twice after the process stops before recipient settlement**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7165 fix(platform-wallet): date a shielded payment received after the first scan by when a sync saw it](https://github.com/dashpay/platform/pull/7165) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#6549 feat(platform-wallet): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/6549) — 1 unresolved (1 bot) · 2 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: A successful tip can be sent twice after the process stops before recipient settlement**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="romchornyi-ready-for-human"></a>
#### Ready for human (4)
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7165 fix(platform-wallet): date a shielded payment received after the first scan by when a sync saw it](https://github.com/dashpay/platform/pull/7165) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#6549 feat(platform-wallet): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/6549) — 1 unresolved (1 bot) · 2 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: A successful tip can be sent twice after the process stops before recipient settlement**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="romchornyi-draft"></a>
#### Draft (3)
- [dashpay/platform#5540 fix(platform-wallet): store externally supplied identity keys without a derivation breadcrumb](https://github.com/dashpay/platform/pull/5540) — 3 unresolved (3 bot) · 60 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`b25b2543\`; see the replies below." — 60 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5549 fix(platform-wallet-storage): restore DashPay contact address pools on SQLite load](https://github.com/dashpay/platform/pull/5549) — 3 unresolved (3 bot) · 59 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "✅ **Withdrawn** at \`2bee2705\`; see the replies below." — 59 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-stale"></a>
#### Stale (4)
- [dashpay/platform#5930 feat(platform-wallet): record the payment intent of external asset locks](https://github.com/dashpay/platform/pull/5930) — 12 unresolved (12 bot) · 33 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-recipients-store · areas: rs-platform-wallet, rs-platform-wallet-ffi
  - Top thread: "✅ **Resolved** at \`a2ed9e10\`; see the replies below." — 33 days old
- [dashpay/platform#6273 feat(kotlin-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6273) — 10 unresolved (10 bot) · 26 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: kotlin-sdk, sdk-parity
  - Top thread: "🔴 Blocking: The Android wallet database cannot open after upgrading from the published 5.1 dev SDKs**" — 26 days old
- [dashpay/platform#6272 feat(swift-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6272) — 6 unresolved (6 bot) · 26 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: swift-sdk, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`c154235e\`; see the replies below." — 26 days old
- [dashpay/platform#6736 feat(platform-wallet)!: type the shielded tip's missing name, missing address and changed recipient](https://github.com/dashpay/platform/pull/6736) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · 📝 draft · 🐢 targets feat/plan-bound-shielded-tip · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
  - Top thread: "🟡 Suggestion: A typed-name recipient moving to another identity is documented and exposed as only an address change**" — 3 days old

<a id="romchornyi-clean"></a>
#### Clean (4)
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7165 fix(platform-wallet): date a shielded payment received after the first scan by when a sync saw it](https://github.com/dashpay/platform/pull/7165) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi-ready-for-review"></a>
#### Ready for Review (14)
- [dashpay/platform#5934 fix(platform-wallet): wipe host shielded rows inside Clear and keep identity accounts through it](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — by @Claudius-Maginificent · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6911 refactor(platform-wallet): give each wallet registration one owner for its state](https://github.com/dashpay/platform/pull/6911) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — by @llbartekll · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7287 fix(platform-wallet): list a contested name an identity joined as a contest, not as owned](https://github.com/dashpay/platform/pull/7287) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7288 fix(platform-wallet): scan watched token pools in every shielded sync pass](https://github.com/dashpay/platform/pull/7288) — by @QuantumExplorer · areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7289 fix(platform-wallet): store the fee of transactions the wallet funded](https://github.com/dashpay/platform/pull/7289) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7290 fix(platform-wallet)!: plain wallet error texts, and syncProfiles counts identities with a profile](https://github.com/dashpay/platform/pull/7290) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7291 fix(platform-wallet): read a paid private contact request back from its payment's block](https://github.com/dashpay/platform/pull/7291) — by @QuantumExplorer · areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7292 fix(platform-wallet): return a proved public contact request instead of paying for a private one](https://github.com/dashpay/platform/pull/7292) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="thepastaclaw"></a>
### @thepastaclaw
<a id="thepastaclaw-open"></a>
#### Open (1)
- [dashpay/platform#5581 feat(platform): add proof-backed asset lock outpoint query](https://github.com/dashpay/platform/pull/5581) — 2 unresolved (2 CodeRabbit) · 15 days stale · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, swift-sdk, rust-sdk, rust-dapi, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 15 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="thepastaclaw-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#5581 feat(platform): add proof-backed asset lock outpoint query](https://github.com/dashpay/platform/pull/5581) — 2 unresolved (2 CodeRabbit) · 15 days stale · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, swift-sdk, rust-sdk, rust-dapi, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 15 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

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
#### Ready for Review (4)
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — by @shumkov · areas: dashmate, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 137287597994e27cbc938ec13aeaf27a2acfaffb
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7280 ci: skip Swift schema freeze guard when absent on target base](https://github.com/dashpay/platform/pull/7280) — by @shumkov · areas: github · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="xdustinface"></a>
### @xdustinface
<a id="xdustinface-open"></a>
#### Open (13)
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
- [dashpay/rust-dashcore#1642 feat(dashcore-rpc)!: choose the wallet type in \`create_wallet\`](https://github.com/dashpay/rust-dashcore/pull/1642) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 6d35bdaba540895f230edca9afc67b95c6d1accc
- [dashpay/rust-dashcore#1643 fix(rpc-json)!: read the masternode address Core 24 hides](https://github.com/dashpay/rust-dashcore/pull/1643) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1644 test: run the dashd tests on Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1644) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1686 fix(dashcore-rpc): let masternodes sign the first ChainLock](https://github.com/dashpay/rust-dashcore/pull/1686) — 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c9928603b78702b8336028c35b1ca18abda28952

<a id="xdustinface-needs-action"></a>
#### Needs action (1)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="xdustinface-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="xdustinface-ci-failing"></a>
#### CI Failing (1)
- [dashpay/rust-dashcore#1686 fix(dashcore-rpc): let masternodes sign the first ChainLock](https://github.com/dashpay/rust-dashcore/pull/1686) — 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c9928603b78702b8336028c35b1ca18abda28952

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
- [dashpay/rust-dashcore#1670 fix(rpc-json)!: read Core 24 wallet RPC results](https://github.com/dashpay/rust-dashcore/pull/1670) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="xdustinface-stale"></a>
#### Stale (1)
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet-manager

<a id="xdustinface-clean"></a>
#### Clean (1)
- [dashpay/rust-dashcore#1642 feat(dashcore-rpc)!: choose the wallet type in \`create_wallet\`](https://github.com/dashpay/rust-dashcore/pull/1642) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 6d35bdaba540895f230edca9afc67b95c6d1accc

<a id="xdustinface-ready-for-review"></a>
#### Ready for Review (4)
- [dashpay/rust-dashcore#1558 fix(dash-spv)!: report quorum lookups the masternode lists do not cover](https://github.com/dashpay/rust-dashcore/pull/1558) — by @ZocoLini · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — by @ZocoLini · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — by @ZocoLini · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1647 fix(dash-spv)!: handle invalid peer data inside the sync managers](https://github.com/dashpay/rust-dashcore/pull/1647) — by @ZocoLini · areas: dash-spv · Policy: ready-for-human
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

<a id="shumkov"></a>
### @shumkov
<a id="shumkov-open"></a>
#### Open (14)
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
- [dashpay/platform#7260 feat(drive-abci)!: keep the kind of masternode payouts in protocol version 16](https://github.com/dashpay/platform/pull/7260) — areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c242db289301be28767303ed07ab1044cb4ae94c
- [dashpay/platform#7265 feat(drive-abci)!: reconcile masternode payout keys with Core when protocol version 16 activates](https://github.com/dashpay/platform/pull/7265) — 🐢 targets mn-p2sh-pr1-core · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 691afa9b761c9c996dea8a270353391802f96fa8
- [dashpay/platform#7268 fix(drive-abci)!: re-enable the operator key of a masternode that returns to an earlier operator](https://github.com/dashpay/platform/pull/7268) — 🐢 targets mn-p2sh-pr2-backfill · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 71e1297b1346d1862bb7c56b68aa4234dd64c381
- [dashpay/platform#7280 ci: skip Swift schema freeze guard when absent on target base](https://github.com/dashpay/platform/pull/7280) — areas: github · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/grovedb#1105 feat(storage): add nested transaction undo scopes](https://github.com/dashpay/grovedb/pull/1105) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="shumkov-draft"></a>
#### Draft (3)
- [dashpay/platform#7211 feat!: activate segregated witness and Tenderdash consensus v3 in PV16](https://github.com/dashpay/platform/pull/7211) — ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-stale"></a>
#### Stale (7)
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#6943 fix(dashmate): fall back to GitHub when the apt index or pool is unusable](https://github.com/dashpay/platform/pull/6943) — 🐢 targets feat/dashmate/auto-update · areas: dashmate · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5f844bcf99df8e04b17c8d8838a2759df0f2cd42
- [dashpay/platform#6948 feat(dashmate): verify dashmate upgrades through a DPkg::Pre-Install-Pkgs apt hook](https://github.com/dashpay/platform/pull/6948) — 🐢 targets dm52-apt-fallback · areas: dashmate, github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 5e49808af7ad8cfbd795077cf53a6340fd2666aa
- [dashpay/platform#7265 feat(drive-abci)!: reconcile masternode payout keys with Core when protocol version 16 activates](https://github.com/dashpay/platform/pull/7265) — 🐢 targets mn-p2sh-pr1-core · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 691afa9b761c9c996dea8a270353391802f96fa8
- [dashpay/platform#7268 fix(drive-abci)!: re-enable the operator key of a masternode that returns to an earlier operator](https://github.com/dashpay/platform/pull/7268) — 🐢 targets mn-p2sh-pr2-backfill · areas: rs-drive-abci, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 71e1297b1346d1862bb7c56b68aa4234dd64c381
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback

<a id="shumkov-clean"></a>
#### Clean (4)
- [dashpay/grovedb#1105 feat(storage): add nested transaction undo scopes](https://github.com/dashpay/grovedb/pull/1105) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — areas: dashmate, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 137287597994e27cbc938ec13aeaf27a2acfaffb
- [dashpay/platform#7260 feat(drive-abci)!: keep the kind of masternode payouts in protocol version 16](https://github.com/dashpay/platform/pull/7260) — areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c242db289301be28767303ed07ab1044cb4ae94c
- [dashpay/platform#7280 ci: skip Swift schema freeze guard when absent on target base](https://github.com/dashpay/platform/pull/7280) — areas: github · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="shumkov-ready-for-review"></a>
#### Ready for Review (23)
- [dashpay/platform#5934 fix(platform-wallet): wipe host shielded rows inside Clear and keep identity accounts through it](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6466 fix(wasm-sdk): allow transferring a document to its owner to clear its price](https://github.com/dashpay/platform/pull/6466) — by @thephez · areas: rs-drive-abci, js-wasm-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — by @romchornyi · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6995 feat(platform): subscribe to credits received by identities](https://github.com/dashpay/platform/pull/6995) — by @romchornyi · areas: rs-platform-wallet, rust-sdk, rust-dapi, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7124 feat(platform-wallet): tell an invitee when the invitation is too small](https://github.com/dashpay/platform/pull/7124) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7137 fix(platform-wallet): reserve the archive fee of P2PQKH witnesses in automatic identity registration](https://github.com/dashpay/platform/pull/7137) — by @PastaPastaPasta · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7140 fix(platform-wallet): keep what the network asks for where a transfer's fee is taken](https://github.com/dashpay/platform/pull/7140) — by @llbartekll · areas: rs-platform-wallet, github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7141 feat(swift-sdk): send to and fund post-quantum Platform addresses in SwiftExampleApp](https://github.com/dashpay/platform/pull/7141) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7142 feat(swift-sdk): shield from the wallet's own P2PQKH addresses](https://github.com/dashpay/platform/pull/7142) — by @llbartekll · areas: rs-drive-abci, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#7277 fix(react-native-example-app): keep secret fields masked on iOS](https://github.com/dashpay/platform/pull/7277) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 903863f01ce28719e251f45f4a20ce5a5bd083cb
- [dashpay/platform#7279 fix(sdk): price the hash of the signed bytes in the document create estimate](https://github.com/dashpay/platform/pull/7279) — by @QuantumExplorer · areas: rs-drive, js-wasm-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7283 fix(react-native-example-app): expose text testIDs as accessibility identifiers on iOS](https://github.com/dashpay/platform/pull/7283) — by @QuantumExplorer · areas: fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7285 fix(sdk): read a token's last perpetual claim without loading its contract first](https://github.com/dashpay/platform/pull/7285) — by @QuantumExplorer · areas: rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7287 fix(platform-wallet): list a contested name an identity joined as a contest, not as owned](https://github.com/dashpay/platform/pull/7287) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7288 fix(platform-wallet): scan watched token pools in every shielded sync pass](https://github.com/dashpay/platform/pull/7288) — by @QuantumExplorer · areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7289 fix(platform-wallet): store the fee of transactions the wallet funded](https://github.com/dashpay/platform/pull/7289) — by @QuantumExplorer · areas: rs-platform-wallet, wallet-storage, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7290 fix(platform-wallet)!: plain wallet error texts, and syncProfiles counts identities with a profile](https://github.com/dashpay/platform/pull/7290) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7291 fix(platform-wallet): read a paid private contact request back from its payment's block](https://github.com/dashpay/platform/pull/7291) — by @QuantumExplorer · areas: rs-platform-wallet, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#7292 fix(platform-wallet): return a proved public contact request instead of paying for a private one](https://github.com/dashpay/platform/pull/7292) — by @QuantumExplorer · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1651 ci(docker)!: publish releases from an approved image promotion](https://github.com/dashpay/tenderdash/pull/1651) — by @Claudius-Maginificent · areas: github, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — by @Claudius-Maginificent · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1710 feat(store)!: prune sidecars outside the retention window](https://github.com/dashpay/tenderdash/pull/1710) — by @Claudius-Maginificent · areas: fallback · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/tenderdash#1740 ci: run unit tests and Go checks on self-hosted runners when configured](https://github.com/dashpay/tenderdash/pull/1740) — by @ktechmidas · areas: github, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 64b3b92b2e51263b5da466b01b1abea5bb73785d

<a id="bfoss765"></a>
### @bfoss765
<a id="bfoss765-open"></a>
#### Open (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 112 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 112 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 112 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 112 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="bfoss765-draft"></a>
#### Draft (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 112 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 112 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 112 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 112 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="thephez"></a>
### @thephez
<a id="thephez-open"></a>
#### Open (1)
- [dashpay/platform#6466 fix(wasm-sdk): allow transferring a document to its owner to clear its price](https://github.com/dashpay/platform/pull/6466) — areas: rs-drive-abci, js-wasm-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="thephez-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/platform#6466 fix(wasm-sdk): allow transferring a document to its owner to clear its price](https://github.com/dashpay/platform/pull/6466) — areas: rs-drive-abci, js-wasm-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="thephez-clean"></a>
#### Clean (1)
- [dashpay/platform#6466 fix(wasm-sdk): allow transferring a document to its owner to clear its price](https://github.com/dashpay/platform/pull/6466) — areas: rs-drive-abci, js-wasm-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

## Methodology
Generated nightly by [pr-hygiene](https://github.com/dashpay/stale_prs_are_bad). A thread counts as "unresolved" when it is open, not outdated, has a comment from someone other than the PR author, and the most recent comment is from a reviewer. **Dirty** = at least one such thread. **Unresolved Comments** = at least one such thread. **Changes Requested** = no unresolved threads but a reviewer's most recent review is CHANGES_REQUESTED (still blocking until someone re-approves or dismisses). **Deferred** = carries a configured deferred label (e.g. `postponed`) — visible but not counted toward unresolved-comment counts. **Stale** = targets a non-default branch OR hasn't been touched in the configured threshold (default 120 days, but clean PRs are never reclassified as stale). **Draft** = the PR is still marked draft on GitHub. **CI failing** = no unresolved comments, no changes-requested, but the latest commit's status check is failing. **Clean** = open, not draft, not deferred, not stale, no unresolved comments, no changes-requested, CI green. **Needs action** further requires changes-requested, merge conflict, or that the reviewer commented more recently than the author last pushed. **Ready for human** counts a person's own PRs that the shared review engine marks `ready-for-human` or `ready-to-merge`; each PR bullet shows the engine's state as `Policy:` with its blockers. **Ready for Review** counts clean PRs (authored by someone else) where this person owes a review: the union of the shared policy's routing (owners and reviewers of every area the changed files fall into, or the repository fallback for files no area claims) and GitHub's explicit review requests. The author is never routed to their own PR, and anyone who has already submitted any review is excluded — their job is done. `⚠ ownership unresolved` marks areas whose roster the policy still lists as open. Configurable via [`https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml`](https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml)—edit defaults there; ownership lives in `policies/`.
