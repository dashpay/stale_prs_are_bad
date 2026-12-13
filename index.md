---
---
# PR Hygiene Report
*Last updated: 2026-12-13 00:24 UTC · commit 0abfcb7*

## Summary
- Open PRs: **229** (21 clean · 5 CI failing · 9 changes requested · 33 unresolved comments · 7 deferred · 51 draft · 103 stale)
- PRs needing author action: **41**
- Total unresolved comments: **278**
- dashpay/platform: **136** open (17 clean · 2 CI failing · 4 changes requested · 13 unresolved comments · 6 deferred · 25 draft · 69 stale) · engine: 48 draft · 13 ready-for-human · 2 ready-to-merge · 16 waiting-author · 1 waiting-bots · 1 waiting-build · 13 waiting-self-review · 42 no verdict
- dashpay/rust-dashcore: **35** open (2 clean · 2 CI failing · 4 changes requested · 5 unresolved comments · 0 deferred · 18 draft · 4 stale) · engine: 18 draft · 2 ready-for-human · 11 waiting-author · 4 no verdict
- dashpay/tenderdash: **30** open (2 clean · 1 CI failing · 1 changes requested · 6 unresolved comments · 0 deferred · 3 draft · 17 stale) · engine: 19 draft · 3 ready-for-human · 4 waiting-author · 1 waiting-build · 2 waiting-self-review · 1 no verdict
- dashpay/grovedb: **8** open (0 clean · 0 CI failing · 0 changes requested · 1 unresolved comments · 0 deferred · 2 draft · 5 stale) · engine: 2 draft · 1 waiting-self-review · 5 no verdict
- dashpay/dash-evo-tool: **20** open (0 clean · 0 CI failing · 0 changes requested · 8 unresolved comments · 1 deferred · 3 draft · 8 stale) · engine: 4 draft · 3 ready-for-human · 7 waiting-author · 6 no verdict

## Scoreboard
_Sort: unresolved-comments desc → needs-action desc → ready-for-review desc. Click any number to jump to the specific PRs it covers._

| Author | Open | Clean | CI failing | Unresolved Comments | Changes Requested | Deferred | Draft | Stale | Needs action | Ready for human | Total Unresolved Comments | Ready for Review | Δ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [@Claudius-Maginificent](#claudius-maginificent) | [61](#claudius-maginificent-open) | [1](#claudius-maginificent-clean) | — | [17](#claudius-maginificent-unresolved-comments) | [1](#claudius-maginificent-changes-requested) | [5](#claudius-maginificent-deferred) | [6](#claudius-maginificent-draft) | [31](#claudius-maginificent-stale) | [17](#claudius-maginificent-needs-action) | [7](#claudius-maginificent-ready-for-human) | [86](#claudius-maginificent-unresolved-comments) | — | ↑ 8 |
| [@lklimek](#lklimek) | [29](#lklimek-open) | [3](#lklimek-clean) | [1](#lklimek-ci-failing) | [5](#lklimek-unresolved-comments) | — | [2](#lklimek-deferred) | [5](#lklimek-draft) | [13](#lklimek-stale) | [5](#lklimek-needs-action) | [2](#lklimek-ready-for-human) | [28](#lklimek-unresolved-comments) | [5](#lklimek-ready-for-review) | ↓ 2 |
| [@ZocoLini](#zocolini) | [10](#zocolini-open) | [1](#zocolini-clean) | [1](#zocolini-ci-failing) | [3](#zocolini-unresolved-comments) | [4](#zocolini-changes-requested) | — | [1](#zocolini-draft) | — | [8](#zocolini-needs-action) | [1](#zocolini-ready-for-human) | [4](#zocolini-unresolved-comments) | [15](#zocolini-ready-for-review) | ↑ 3 |
| [@QuantumExplorer](#quantumexplorer) | [24](#quantumexplorer-open) | [3](#quantumexplorer-clean) | — | [2](#quantumexplorer-unresolved-comments) | — | — | [1](#quantumexplorer-draft) | [18](#quantumexplorer-stale) | [2](#quantumexplorer-needs-action) | — | [57](#quantumexplorer-unresolved-comments) | [8](#quantumexplorer-ready-for-review) | ↓ 6 |
| [@shumkov](#shumkov) | [17](#shumkov-open) | [1](#shumkov-clean) | — | [1](#shumkov-unresolved-comments) | — | — | [4](#shumkov-draft) | [11](#shumkov-stale) | [1](#shumkov-needs-action) | — | [1](#shumkov-unresolved-comments) | [13](#shumkov-ready-for-review) | ↓ 1 |
| [@romchornyi](#romchornyi) | [13](#romchornyi-open) | — | [1](#romchornyi-ci-failing) | [1](#romchornyi-unresolved-comments) | — | — | [5](#romchornyi-draft) | [6](#romchornyi-stale) | [1](#romchornyi-needs-action) | — | [55](#romchornyi-unresolved-comments) | [11](#romchornyi-ready-for-review) | ↓ 1 |
| [@HashEngineering](#hashengineering) | [8](#hashengineering-open) | [2](#hashengineering-clean) | — | [1](#hashengineering-unresolved-comments) | — | — | [3](#hashengineering-draft) | [2](#hashengineering-stale) | [1](#hashengineering-needs-action) | [2](#hashengineering-ready-for-human) | [8](#hashengineering-unresolved-comments) | [11](#hashengineering-ready-for-review) | ↓ 3 |
| [@xdustinface](#xdustinface) | [14](#xdustinface-open) | — | — | [1](#xdustinface-unresolved-comments) | — | — | [11](#xdustinface-draft) | [2](#xdustinface-stale) | [1](#xdustinface-needs-action) | — | [1](#xdustinface-unresolved-comments) | [1](#xdustinface-ready-for-review) | ↓ 2 |
| [@PastaPastaPasta](#pastapastapasta) | [34](#pastapastapasta-open) | [6](#pastapastapasta-clean) | [1](#pastapastapasta-ci-failing) | [1](#pastapastapasta-unresolved-comments) | — | — | [13](#pastapastapasta-draft) | [13](#pastapastapasta-stale) | [1](#pastapastapasta-needs-action) | [6](#pastapastapasta-ready-for-human) | [27](#pastapastapasta-unresolved-comments) | — | — |
| [@thepastaclaw](#thepastaclaw) | [1](#thepastaclaw-open) | — | — | [1](#thepastaclaw-unresolved-comments) | — | — | — | — | — | — | [2](#thepastaclaw-unresolved-comments) | — | ↓ 1 |
| [@llbartekll](#llbartekll) | [7](#llbartekll-open) | [4](#llbartekll-clean) | [1](#llbartekll-ci-failing) | — | [2](#llbartekll-changes-requested) | — | — | — | [2](#llbartekll-needs-action) | [5](#llbartekll-ready-for-human) | — | [10](#llbartekll-ready-for-review) | ↑ 2 |
| [@ktechmidas](#ktechmidas) | [5](#ktechmidas-open) | — | — | — | [1](#ktechmidas-changes-requested) | — | — | [4](#ktechmidas-stale) | [1](#ktechmidas-needs-action) | — | [2](#ktechmidas-unresolved-comments) | [1](#ktechmidas-ready-for-review) | — |
| [@DCG-Claude](#dcg-claude) | [3](#dcg-claude-open) | — | — | — | [1](#dcg-claude-changes-requested) | — | — | [2](#dcg-claude-stale) | [1](#dcg-claude-needs-action) | — | — | — | — |
| [@bfoss765](#bfoss765) | [2](#bfoss765-open) | — | — | — | — | — | [2](#bfoss765-draft) | — | — | — | [7](#bfoss765-unresolved-comments) | — | — |
| [@thephez](#thephez) | [1](#thephez-open) | — | — | — | — | — | — | [1](#thephez-stale) | — | — | — | — | — |

## Per-author detail

<a id="claudius-maginificent"></a>
### @Claudius-Maginificent
<a id="claudius-maginificent-open"></a>
#### Open (61)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 22 days stale · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 22 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6797 fix(platform): check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 13 unresolved (3 CodeRabbit, 10 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6346 fix(sdk): reject duplicate identity top-ups and retry chain-lock height lag](https://github.com/dashpay/platform/pull/6346) — 6 unresolved (6 bot) · 9 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A malformed consensus-error header disappears from the recorded response**" — 9 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6295 fix(platform-wallet)!: discover identities whose master key is ECDSA_HASH160](https://github.com/dashpay/platform/pull/6295) — 6 unresolved (6 bot) · 8 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Top thread: "🟡 Suggestion: A timeout while confirming an identity is reported as invalid identity data**" — 8 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 24 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 24 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 3 unresolved (1 CodeRabbit, 2 bot) · 9 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 9 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 2 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 2 days old
- [dashpay/platform#6826 fix(platform-wallet): refuse to overwrite a contactInfo document the wallet cannot fully read](https://github.com/dashpay/platform/pull/6826) — 4 unresolved (4 bot) · 2 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-contact-info-keep-accepted-accounts · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Exhaustive wallet-error handlers can stop compiling on SDK upgrade**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1338 fix(wallet): keep legacy secret rewrites out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1338) — 4 unresolved (4 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The tests do not check imported-key Unlock when Clear starts first**" — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1703 fix(consensus): verify peer votes before writing them to the WAL](https://github.com/dashpay/tenderdash/pull/1703) — 4 unresolved (4 bot) · 2 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Redelivering an evidence-only vote keeps growing the WAL**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 CodeRabbit) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1701 fix(p2p): bound MConnection socket writes by the pong timeout](https://github.com/dashpay/tenderdash/pull/1701) — 3 unresolved (3 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The pong-deadline test can pass without writing a pong**" — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 24 days stale · ✋ changes requested · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 24 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 19 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 19 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 2 unresolved (1 CodeRabbit, 1 bot) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — 2 unresolved (2 bot) · 0 days stale · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The new platform-node scanner labels unread values as NULL in unreachable error branches**" — 0 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 2 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 4 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6682 fix(platform-wallet): pass over a key that cannot sign in a pool purchase](https://github.com/dashpay/platform/pull/6682) — 1 unresolved (1 bot) · 4 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🔴 Blocking: The shielded token-pool test file conflicts with current v5.2-dev**" — 4 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1326 fix(tokens): name and show the step that needs a correction](https://github.com/dashpay/dash-evo-tool/pull/1326) — 1 unresolved (1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`81144b53\`; see the replies below." — 4 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 1 unresolved (1 bot) · 2 days stale · 🔴 CI failing · areas: rs-platform-wallet, rust-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A tracked node can show its original P2SH address after rewards move to a split payout**" — 2 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 1 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5787 fix(platform-wallet): classify asset locks funding foreign credits as outgoing](https://github.com/dashpay/platform/pull/5787) — 1 unresolved (1 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, wallet-storage · Policy: waiting-author
  - Top thread: "🔴 Blocking: V026 relabels recovered self-funded asset locks as outgoing despite saved ownership evidence**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1702 fix(consensus): identify blocks by their complete BlockID, not the header hash](https://github.com/dashpay/tenderdash/pull/1702) — 1 unresolved (1 bot) · 1 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The light proxy allocates and hashes block bodies too large for the signed part count**" — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/dash-evo-tool#1272 fix(wallet): make Clear Database find what to delete from durable records](https://github.com/dashpay/dash-evo-tool/pull/1272) — 📝 draft · ⏸ deferred · ⚠ routing unavailable: no changed-file evidence · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1331 fix(tokens): offer Create in the creator footer](https://github.com/dashpay/dash-evo-tool/pull/1331) — 🐢 targets fix/token-creator-draft-problems · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev e6456e49](https://github.com/dashpay/dash-evo-tool/pull/1339) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 🐢 targets fix/token-creator-create-footer · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1344 fix(wallet): keep secret writes out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1344) — 📝 draft · 🐢 targets fix/clear-database-legacy-secret-rewrite · areas: fallback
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
- [dashpay/platform#6030 chore: update rust-dashcore for masternode lookup and lists](https://github.com/dashpay/platform/pull/6030) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · 🐢 targets feat/mn-withdrawal-key-source · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6031 feat(platform-wallet): find a wallet's owner or voting key by its hash](https://github.com/dashpay/platform/pull/6031) — 📝 draft · 🐢 targets chore/mn-dashcore-k1-s1 · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6032 refactor(platform-wallet): read the current masternode list from dash-spv](https://github.com/dashpay/platform/pull/6032) — 📝 draft · 🐢 targets feat/mn-provider-key-lookup · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6798 fix(platform-wallet): let the host's last shielded sync request win over a tree rebuild](https://github.com/dashpay/platform/pull/6798) — 📝 draft · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback
- [dashpay/platform#6799 fix(platform-wallet): keep saving notes and spends when the shielded tree is inconsistent](https://github.com/dashpay/platform/pull/6799) — 📝 draft · 🐢 targets fix/platform-wallet-rebuild-host-intents · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/tenderdash#1651 ci(docker): build release images before publication and promote by digest](https://github.com/dashpay/tenderdash/pull/1651) — ✋ changes requested · 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1704 feat(mempool)!: hold, check and gossip transactions with their witnesses](https://github.com/dashpay/tenderdash/pull/1704) — 🔴 CI failing · 📝 draft · 🐢 targets feat/witness-sidecar-store · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1705 feat(abci)!: pass witnesses through PrepareProposal and ProcessProposal](https://github.com/dashpay/tenderdash/pull/1705) — 📝 draft · 🐢 targets feat/mempool-witness · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1706 feat(consensus)!: require the sidecar before voting on or applying a block](https://github.com/dashpay/tenderdash/pull/1706) — 📝 draft · 🐢 targets feat/abci-witnesses · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1707 feat(consensus)!: gossip witness parts](https://github.com/dashpay/tenderdash/pull/1707) — 🔴 CI failing · 📝 draft · 🐢 targets feat/consensus-require-sidecar · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1708 feat(blocksync)!: sync and validate sidecars from peers that hold them](https://github.com/dashpay/tenderdash/pull/1708) — 🔴 CI failing · 📝 draft · 🐢 targets feat/consensus-gossip-witness · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1709 feat(consensus)!: replay stored blocks with their sidecars at start-up](https://github.com/dashpay/tenderdash/pull/1709) — 📝 draft · 🐢 targets feat/blocksync-sidecars · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1710 feat(store)!: prune sidecars outside the retention window](https://github.com/dashpay/tenderdash/pull/1710) — 📝 draft · 🐢 targets feat/consensus-replay-sidecars · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1711 feat(rpc): serve witnesses and witness bases](https://github.com/dashpay/tenderdash/pull/1711) — 📝 draft · 🐢 targets feat/store-prune-sidecars · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1715 feat(consensus)!: enable CONSENSUS_VERSION_3](https://github.com/dashpay/tenderdash/pull/1715) — 📝 draft · 🐢 targets feat/rpc-witnesses · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1716 feat(blocksync): omit witnesses below an operator's trust anchor](https://github.com/dashpay/tenderdash/pull/1716) — 📝 draft · 🐢 targets feat/consensus-enable-version-3 · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-needs-action"></a>
#### Needs action (17)
- [dashpay/platform#6797 fix(platform): check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 13 unresolved (3 CodeRabbit, 10 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 24 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 24 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 3 unresolved (1 CodeRabbit, 2 bot) · 9 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 9 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1338 fix(wallet): keep legacy secret rewrites out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1338) — 4 unresolved (4 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The tests do not check imported-key Unlock when Clear starts first**" — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1703 fix(consensus): verify peer votes before writing them to the WAL](https://github.com/dashpay/tenderdash/pull/1703) — 4 unresolved (4 bot) · 2 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Redelivering an evidence-only vote keeps growing the WAL**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 CodeRabbit) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1701 fix(p2p): bound MConnection socket writes by the pong timeout](https://github.com/dashpay/tenderdash/pull/1701) — 3 unresolved (3 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The pong-deadline test can pass without writing a pong**" — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 2 unresolved (1 CodeRabbit, 1 bot) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — 2 unresolved (2 bot) · 0 days stale · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The new platform-node scanner labels unread values as NULL in unreachable error branches**" — 0 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 2 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 4 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1326 fix(tokens): name and show the step that needs a correction](https://github.com/dashpay/dash-evo-tool/pull/1326) — 1 unresolved (1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`81144b53\`; see the replies below." — 4 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 1 unresolved (1 bot) · 2 days stale · 🔴 CI failing · areas: rs-platform-wallet, rust-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A tracked node can show its original P2SH address after rewards move to a split payout**" — 2 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 1 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5787 fix(platform-wallet): classify asset locks funding foreign credits as outgoing](https://github.com/dashpay/platform/pull/5787) — 1 unresolved (1 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, wallet-storage · Policy: waiting-author
  - Top thread: "🔴 Blocking: V026 relabels recovered self-funded asset locks as outgoing despite saved ownership evidence**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1651 ci(docker): build release images before publication and promote by digest](https://github.com/dashpay/tenderdash/pull/1651) — ✋ changes requested · 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="claudius-maginificent-ready-for-human"></a>
#### Ready for human (7)
- [dashpay/dash-evo-tool#1338 fix(wallet): keep legacy secret rewrites out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1338) — 4 unresolved (4 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The tests do not check imported-key Unlock when Clear starts first**" — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1701 fix(p2p): bound MConnection socket writes by the pong timeout](https://github.com/dashpay/tenderdash/pull/1701) — 3 unresolved (3 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The pong-deadline test can pass without writing a pong**" — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — 2 unresolved (2 bot) · 0 days stale · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The new platform-node scanner labels unread values as NULL in unreachable error branches**" — 0 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1702 fix(consensus): identify blocks by their complete BlockID, not the header hash](https://github.com/dashpay/tenderdash/pull/1702) — 1 unresolved (1 bot) · 1 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The light proxy allocates and hashes block bodies too large for the signed part count**" — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/dash-evo-tool#1331 fix(tokens): offer Create in the creator footer](https://github.com/dashpay/dash-evo-tool/pull/1331) — 🐢 targets fix/token-creator-draft-problems · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 🐢 targets fix/token-creator-create-footer · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-unresolved-comments"></a>
#### Unresolved Comments (17)
- [dashpay/platform#6797 fix(platform): check identity creation keys in the layers that own them](https://github.com/dashpay/platform/pull/6797) — 13 unresolved (3 CodeRabbit, 10 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 3 unresolved (3 bot) · 24 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`931c1157\`; see the replies below." — 24 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 3 unresolved (1 CodeRabbit, 2 bot) · 9 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 9 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1338 fix(wallet): keep legacy secret rewrites out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1338) — 4 unresolved (4 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The tests do not check imported-key Unlock when Clear starts first**" — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/tenderdash#1703 fix(consensus): verify peer votes before writing them to the WAL](https://github.com/dashpay/tenderdash/pull/1703) — 4 unresolved (4 bot) · 2 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Redelivering an evidence-only vote keeps growing the WAL**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 3 unresolved (3 CodeRabbit) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1701 fix(p2p): bound MConnection socket writes by the pong timeout](https://github.com/dashpay/tenderdash/pull/1701) — 3 unresolved (3 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The pong-deadline test can pass without writing a pong**" — 2 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 2 unresolved (1 CodeRabbit, 1 bot) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — 2 unresolved (2 bot) · 0 days stale · areas: rs-platform-wallet, wallet-storage · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The new platform-node scanner labels unread values as NULL in unreachable error branches**" — 0 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1640 feat(dash-spv): let tests install an InstantSend quorum cycle](https://github.com/dashpay/rust-dashcore/pull/1640) — 2 unresolved (2 CodeRabbit) · 2 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1323 fix(wallet): quote Core asset locks from the Platform wallet](https://github.com/dashpay/dash-evo-tool/pull/1323) — 1 unresolved (1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Withdrawn** at \`00a7eeb2\`; see the replies below." — 4 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1326 fix(tokens): name and show the step that needs a correction](https://github.com/dashpay/dash-evo-tool/pull/1326) — 1 unresolved (1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking) at \`81144b53\`; see the replies below." — 4 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6818 fix(platform-wallet): keep stored acceptedAccounts when replacing a contactInfo document](https://github.com/dashpay/platform/pull/6818) — 1 unresolved (1 bot) · 3 days stale · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Top thread: "🔴 Blocking: Oversized carried accounts leave edited contact metadata persisted only locally**" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 1 unresolved (1 bot) · 2 days stale · 🔴 CI failing · areas: rs-platform-wallet, rust-sdk · Policy: waiting-author
  - Top thread: "🔴 Blocking: A tracked node can show its original P2SH address after rewards move to a split payout**" — 2 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1333 fix(wallet): send Platform address transfers and withdrawals through platform-wallet](https://github.com/dashpay/dash-evo-tool/pull/1333) — 1 unresolved (1 CodeRabbit) · 1 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5787 fix(platform-wallet): classify asset locks funding foreign credits as outgoing](https://github.com/dashpay/platform/pull/5787) — 1 unresolved (1 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, wallet-storage · Policy: waiting-author
  - Top thread: "🔴 Blocking: V026 relabels recovered self-funded asset locks as outgoing despite saved ownership evidence**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1702 fix(consensus): identify blocks by their complete BlockID, not the header hash](https://github.com/dashpay/tenderdash/pull/1702) — 1 unresolved (1 bot) · 1 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The light proxy allocates and hashes block bodies too large for the signed part count**" — 1 days old
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/tenderdash#1651 ci(docker): build release images before publication and promote by digest](https://github.com/dashpay/tenderdash/pull/1651) — ✋ changes requested · 🔴 CI failing · areas: github, fallback · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="claudius-maginificent-deferred"></a>
#### Deferred (5)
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

<a id="claudius-maginificent-draft"></a>
#### Draft (6)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 22 days stale · ✋ changes requested · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 22 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6346 fix(sdk): reject duplicate identity top-ups and retry chain-lock height lag](https://github.com/dashpay/platform/pull/6346) — 6 unresolved (6 bot) · 9 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A malformed consensus-error header disappears from the recorded response**" — 9 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6295 fix(platform-wallet)!: discover identities whose master key is ECDSA_HASH160](https://github.com/dashpay/platform/pull/6295) — 6 unresolved (6 bot) · 8 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Top thread: "🟡 Suggestion: A timeout while confirming an identity is reported as invalid identity data**" — 8 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6682 fix(platform-wallet): pass over a key that cannot sign in a pool purchase](https://github.com/dashpay/platform/pull/6682) — 1 unresolved (1 bot) · 4 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🔴 Blocking: The shielded token-pool test file conflicts with current v5.2-dev**" — 4 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1339 chore(deps)!: bump dashpay/platform to v5.2-dev e6456e49](https://github.com/dashpay/dash-evo-tool/pull/1339) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-stale"></a>
#### Stale (31)
- [dashpay/dash-evo-tool#1334 fix(wallet): close the remaining asset-lock recovery gaps](https://github.com/dashpay/dash-evo-tool/pull/1334) — 6 unresolved (6 bot) · 2 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-asset-lock-quotes · areas: fallback
  - Top thread: "🟡 Suggestion: Manual Fund passes a raw credit key to the SDK even though the signer can use its path**" — 2 days old
- [dashpay/platform#6826 fix(platform-wallet): refuse to overwrite a contactInfo document the wallet cannot fully read](https://github.com/dashpay/platform/pull/6826) — 4 unresolved (4 bot) · 2 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/platform-wallet-contact-info-keep-accepted-accounts · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Exhaustive wallet-error handlers can stop compiling on SDK upgrade**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 1 unresolved (1 bot) · 24 days stale · ✋ changes requested · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 24 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 19 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 19 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/dash-evo-tool#1331 fix(tokens): offer Create in the creator footer](https://github.com/dashpay/dash-evo-tool/pull/1331) — 🐢 targets fix/token-creator-draft-problems · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1337 fix(dashpay): ask for the wallet password once per contact-details save](https://github.com/dashpay/dash-evo-tool/pull/1337) — 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1341 fix(tokens): focus the failing input when going to a draft problem](https://github.com/dashpay/dash-evo-tool/pull/1341) — 🐢 targets fix/token-creator-create-footer · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1344 fix(wallet): keep secret writes out of Clear Database](https://github.com/dashpay/dash-evo-tool/pull/1344) — 📝 draft · 🐢 targets fix/clear-database-legacy-secret-rewrite · areas: fallback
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
- [dashpay/platform#6030 chore: update rust-dashcore for masternode lookup and lists](https://github.com/dashpay/platform/pull/6030) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · 🐢 targets feat/mn-withdrawal-key-source · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6031 feat(platform-wallet): find a wallet's owner or voting key by its hash](https://github.com/dashpay/platform/pull/6031) — 📝 draft · 🐢 targets chore/mn-dashcore-k1-s1 · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6032 refactor(platform-wallet): read the current masternode list from dash-spv](https://github.com/dashpay/platform/pull/6032) — 📝 draft · 🐢 targets feat/mn-provider-key-lookup · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6798 fix(platform-wallet): let the host's last shielded sync request win over a tree rebuild](https://github.com/dashpay/platform/pull/6798) — 📝 draft · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback
- [dashpay/platform#6799 fix(platform-wallet): keep saving notes and spends when the shielded tree is inconsistent](https://github.com/dashpay/platform/pull/6799) — 📝 draft · 🐢 targets fix/platform-wallet-rebuild-host-intents · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/tenderdash#1704 feat(mempool)!: hold, check and gossip transactions with their witnesses](https://github.com/dashpay/tenderdash/pull/1704) — 🔴 CI failing · 📝 draft · 🐢 targets feat/witness-sidecar-store · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1705 feat(abci)!: pass witnesses through PrepareProposal and ProcessProposal](https://github.com/dashpay/tenderdash/pull/1705) — 📝 draft · 🐢 targets feat/mempool-witness · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1706 feat(consensus)!: require the sidecar before voting on or applying a block](https://github.com/dashpay/tenderdash/pull/1706) — 📝 draft · 🐢 targets feat/abci-witnesses · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1707 feat(consensus)!: gossip witness parts](https://github.com/dashpay/tenderdash/pull/1707) — 🔴 CI failing · 📝 draft · 🐢 targets feat/consensus-require-sidecar · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1708 feat(blocksync)!: sync and validate sidecars from peers that hold them](https://github.com/dashpay/tenderdash/pull/1708) — 🔴 CI failing · 📝 draft · 🐢 targets feat/consensus-gossip-witness · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1709 feat(consensus)!: replay stored blocks with their sidecars at start-up](https://github.com/dashpay/tenderdash/pull/1709) — 📝 draft · 🐢 targets feat/blocksync-sidecars · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1710 feat(store)!: prune sidecars outside the retention window](https://github.com/dashpay/tenderdash/pull/1710) — 📝 draft · 🐢 targets feat/consensus-replay-sidecars · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1711 feat(rpc): serve witnesses and witness bases](https://github.com/dashpay/tenderdash/pull/1711) — 📝 draft · 🐢 targets feat/store-prune-sidecars · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1715 feat(consensus)!: enable CONSENSUS_VERSION_3](https://github.com/dashpay/tenderdash/pull/1715) — 📝 draft · 🐢 targets feat/rpc-witnesses · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1716 feat(blocksync): omit witnesses below an operator's trust anchor](https://github.com/dashpay/tenderdash/pull/1716) — 📝 draft · 🐢 targets feat/consensus-enable-version-3 · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-clean"></a>
#### Clean (1)
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="lklimek"></a>
### @lklimek
<a id="lklimek-open"></a>
#### Open (29)
- [dashpay/platform#6469 fix(platform-wallet): count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 3 unresolved (3 bot) · 9 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The raw task tracker lets new read paths bypass shutdown admission**" — 9 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 847bb611c36049cf3afb280d32cd2629ca8e9ce7
- [dashpay/tenderdash#1671 fix(p2p): bound total receive-path buffer memory with a shared byte budget](https://github.com/dashpay/tenderdash/pull/1671) — 3 unresolved (3 bot) · 5 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A budget larger than a valid block response can still prevent it from being received**" — 5 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1663 ci: route test parts by a per-slot runner list with hosted fallback](https://github.com/dashpay/tenderdash/pull/1663) — 2 unresolved (2 bot) · 14 days stale · 🔴 CI failing · 📝 draft · areas: github · Policy: draft
  - Top thread: "🟡 Suggestion: The deferred multi-runner allocation remains an untracked TODO**" — 14 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 9 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 9 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1696 refactor(state)!: remove the application version from node state](https://github.com/dashpay/tenderdash/pull/1696) — 4 unresolved (4 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/consensus-params-v3-activation · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: The node version test never exercises a restart with different advertised and active versions**" — 1 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1697 feat(types)!: add the witness envelope, the sidecar and their wire schema](https://github.com/dashpay/tenderdash/pull/1697) — 4 unresolved (4 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/remove-node-state-app-version · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: The witness commitment helper rejects headers before version 3 instead of ignoring them**" — 1 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 3 unresolved (3 bot) · 1 days stale · 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The update acceptance criteria retain scalars that a supplied group resets**" — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 412447e523b609b6942b266d4b6d81e664323063
- [dashpay/tenderdash#1694 feat(types)!: commit the complete HashedParamsV2 snapshot at consensus version 3](https://github.com/dashpay/tenderdash/pull/1694) — 2 unresolved (2 bot) · 1 days stale · 📝 draft · 🐢 targets feat/consensus-params-v3-validate · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: The shared vectors never distinguish proposal and vote timeout deltas**" — 1 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1695 feat(state)!: require a complete update to activate consensus version 3](https://github.com/dashpay/tenderdash/pull/1695) — 2 unresolved (2 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/consensus-params-v3-hash · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: The restart matrix misses recovery after the app has committed the activating block**" — 1 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Cancellation rejects a finality proof on a Built or Broadcast lock before the resume can use it**" — 3 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed e9cff2ae8b7d6dd5bf227022bcd822e46d78dab1
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — 1 unresolved (1 bot) · 2 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A malformed identity row can make the report say zero identities were skipped**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/tenderdash#1692 feat(types)!: validate and merge consensus parameters for version 3](https://github.com/dashpay/tenderdash/pull/1692) — 1 unresolved (1 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Application replay stops after a quorum-hash change that keeps the same validators**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5220 fix(platform-wallet)!: replay recorded transaction history on load for every persister](https://github.com/dashpay/platform/pull/5220) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity, fallback
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6481 fix(platform-wallet): report a note beyond the rebuilt tree as retryable while a scan is pending](https://github.com/dashpay/platform/pull/6481) — 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#6482 test(platform-wallet): cover restored spend write-back through the bind path](https://github.com/dashpay/platform/pull/6482) — 📝 draft · 🐢 targets fix/shielded-retryable-witness-after-rebuild · areas: rs-platform-wallet
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8aff6a073e0afc01cbc25324d6152e30b453b33d
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — areas: dpp, rs-platform-wallet, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · 🐢 targets refactor/dpp-security-level-strongest · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6676 ci: scan the commits a pull request adds for secrets with gitleaks](https://github.com/dashpay/platform/pull/6676) — 📝 draft · ⏸ deferred · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6907 fix(platform-wallet): keep credit-key ownership in its own evidence table](https://github.com/dashpay/platform/pull/6907) — 📝 draft · 🐢 targets fix/asset-lock-credit-direction · areas: rs-platform-wallet, wallet-storage
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1465 feat(key-wallet): find a provider key by its hash](https://github.com/dashpay/rust-dashcore/pull/1465) — 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1466 feat(dash-spv): read the masternode list only while it is current](https://github.com/dashpay/rust-dashcore/pull/1466) — 📝 draft · 🐢 targets feat/provider-key-lookup-by-hash · areas: dash-spv
- [dashpay/tenderdash#1655 chore(e2e): remove the unused ci network](https://github.com/dashpay/tenderdash/pull/1655) — 🔴 CI failing · areas: fallback · Policy: waiting-build
  - Blocker: The build must pass before this can merge
- [dashpay/tenderdash#1672 fix(p2p): bound inbound channel queue memory by bytes](https://github.com/dashpay/tenderdash/pull/1672) — 📝 draft · 🐢 targets fix/p2p-recv-byte-budget · areas: fallback
- [dashpay/tenderdash#1690 chore(p2p): remove the simple-priority queue and default to priority](https://github.com/dashpay/tenderdash/pull/1690) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1698 feat(store): store witness sidecars and a witness status beside blocks](https://github.com/dashpay/tenderdash/pull/1698) — 📝 draft · 🐢 targets feat/witness-envelope-schema · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-needs-action"></a>
#### Needs action (5)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 9 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 9 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 3 unresolved (3 bot) · 1 days stale · 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The update acceptance criteria retain scalars that a supplied group resets**" — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 412447e523b609b6942b266d4b6d81e664323063
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Cancellation rejects a finality proof on a Built or Broadcast lock before the resume can use it**" — 3 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed e9cff2ae8b7d6dd5bf227022bcd822e46d78dab1
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — 1 unresolved (1 bot) · 2 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A malformed identity row can make the report say zero identities were skipped**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/tenderdash#1692 feat(types)!: validate and merge consensus parameters for version 3](https://github.com/dashpay/tenderdash/pull/1692) — 1 unresolved (1 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Application replay stops after a quorum-hash change that keeps the same validators**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="lklimek-ready-for-human"></a>
#### Ready for human (2)
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — areas: dpp, rs-platform-wallet, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="lklimek-unresolved-comments"></a>
#### Unresolved Comments (5)
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 2 unresolved (2 bot) · 9 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: The new balance check can block an affordable retry after the preorder was paid**" — 9 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1593 docs(spec): Tenderdash side of the full parameter commitment and app version removal](https://github.com/dashpay/tenderdash/pull/1593) — 3 unresolved (3 bot) · 1 days stale · 🔴 CI failing · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The update acceptance criteria retain scalars that a supplied group resets**" — 1 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 412447e523b609b6942b266d4b6d81e664323063
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Cancellation rejects a finality proof on a Built or Broadcast lock before the resume can use it**" — 3 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed e9cff2ae8b7d6dd5bf227022bcd822e46d78dab1
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — 1 unresolved (1 bot) · 2 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A malformed identity row can make the report say zero identities were skipped**" — 2 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/tenderdash#1692 feat(types)!: validate and merge consensus parameters for version 3](https://github.com/dashpay/tenderdash/pull/1692) — 1 unresolved (1 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Application replay stops after a quorum-hash change that keeps the same validators**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="lklimek-ci-failing"></a>
#### CI Failing (1)
- [dashpay/tenderdash#1655 chore(e2e): remove the unused ci network](https://github.com/dashpay/tenderdash/pull/1655) — 🔴 CI failing · areas: fallback · Policy: waiting-build
  - Blocker: The build must pass before this can merge

<a id="lklimek-deferred"></a>
#### Deferred (2)
- [dashpay/platform#5220 fix(platform-wallet)!: replay recorded transaction history on load for every persister](https://github.com/dashpay/platform/pull/5220) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, sdk-parity, fallback
- [dashpay/platform#6676 ci: scan the commits a pull request adds for secrets with gitleaks](https://github.com/dashpay/platform/pull/6676) — 📝 draft · ⏸ deferred · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-draft"></a>
#### Draft (5)
- [dashpay/tenderdash#1671 fix(p2p): bound total receive-path buffer memory with a shared byte budget](https://github.com/dashpay/tenderdash/pull/1671) — 3 unresolved (3 bot) · 5 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A budget larger than a valid block response can still prevent it from being received**" — 5 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1663 ci: route test parts by a per-slot runner list with hosted fallback](https://github.com/dashpay/tenderdash/pull/1663) — 2 unresolved (2 bot) · 14 days stale · 🔴 CI failing · 📝 draft · areas: github · Policy: draft
  - Top thread: "🟡 Suggestion: The deferred multi-runner allocation remains an untracked TODO**" — 14 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1465 feat(key-wallet): find a provider key by its hash](https://github.com/dashpay/rust-dashcore/pull/1465) — 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1690 chore(p2p): remove the simple-priority queue and default to priority](https://github.com/dashpay/tenderdash/pull/1690) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-stale"></a>
#### Stale (13)
- [dashpay/platform#6469 fix(platform-wallet): count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 3 unresolved (3 bot) · 9 days stale · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The raw task tracker lets new read paths bypass shutdown admission**" — 9 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 847bb611c36049cf3afb280d32cd2629ca8e9ce7
- [dashpay/tenderdash#1696 refactor(state)!: remove the application version from node state](https://github.com/dashpay/tenderdash/pull/1696) — 4 unresolved (4 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/consensus-params-v3-activation · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: The node version test never exercises a restart with different advertised and active versions**" — 1 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1697 feat(types)!: add the witness envelope, the sidecar and their wire schema](https://github.com/dashpay/tenderdash/pull/1697) — 4 unresolved (4 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/remove-node-state-app-version · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: The witness commitment helper rejects headers before version 3 instead of ignoring them**" — 1 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1694 feat(types)!: commit the complete HashedParamsV2 snapshot at consensus version 3](https://github.com/dashpay/tenderdash/pull/1694) — 2 unresolved (2 bot) · 1 days stale · 📝 draft · 🐢 targets feat/consensus-params-v3-validate · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: The shared vectors never distinguish proposal and vote timeout deltas**" — 1 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1695 feat(state)!: require a complete update to activate consensus version 3](https://github.com/dashpay/tenderdash/pull/1695) — 2 unresolved (2 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/consensus-params-v3-hash · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: The restart matrix misses recovery after the app has committed the activating block**" — 1 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6481 fix(platform-wallet): report a note beyond the rebuilt tree as retryable while a scan is pending](https://github.com/dashpay/platform/pull/6481) — 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#6482 test(platform-wallet): cover restored spend write-back through the bind path](https://github.com/dashpay/platform/pull/6482) — 📝 draft · 🐢 targets fix/shielded-retryable-witness-after-rebuild · areas: rs-platform-wallet
- [dashpay/platform#6674 feat(platform-wallet): state each operation's signing rule once as a public SigningRequirement](https://github.com/dashpay/platform/pull/6674) — ⚠ merge conflict · 📝 draft · 🐢 targets refactor/dpp-security-level-strongest · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6907 fix(platform-wallet): keep credit-key ownership in its own evidence table](https://github.com/dashpay/platform/pull/6907) — 📝 draft · 🐢 targets fix/asset-lock-credit-direction · areas: rs-platform-wallet, wallet-storage
- [dashpay/rust-dashcore#1466 feat(dash-spv): read the masternode list only while it is current](https://github.com/dashpay/rust-dashcore/pull/1466) — 📝 draft · 🐢 targets feat/provider-key-lookup-by-hash · areas: dash-spv
- [dashpay/tenderdash#1672 fix(p2p): bound inbound channel queue memory by bytes](https://github.com/dashpay/tenderdash/pull/1672) — 📝 draft · 🐢 targets fix/p2p-recv-byte-budget · areas: fallback
- [dashpay/tenderdash#1698 feat(store): store witness sidecars and a witness status beside blocks](https://github.com/dashpay/tenderdash/pull/1698) — 📝 draft · 🐢 targets feat/witness-envelope-schema · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-clean"></a>
#### Clean (3)
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8aff6a073e0afc01cbc25324d6152e30b453b33d
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — areas: dpp, rs-platform-wallet, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="lklimek-ready-for-review"></a>
#### Ready for Review (5)
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6571 fix(platform-wallet)!: pay 144 duffs/byte on credit withdrawals by default](https://github.com/dashpay/platform/pull/6571) — by @HashEngineering · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6768 feat(platform-wallet): support an optional BIP-39 passphrase for mnemonic wallets](https://github.com/dashpay/platform/pull/6768) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6845 feat(platform)!: add a private key exchange system contract at protocol version 16](https://github.com/dashpay/platform/pull/6845) — by @QuantumExplorer · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, js-wasm-sdk, system-contracts, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e530e6c859d8e4a80e87ef6388cee8d13ef28267
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — by @Claudius-Maginificent · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="zocolini"></a>
### @ZocoLini
<a id="zocolini-open"></a>
#### Open (10)
- [dashpay/rust-dashcore#1645 fix(dash-spv): keep mempool announcements made during spam](https://github.com/dashpay/rust-dashcore/pull/1645) — 2 unresolved (2 CodeRabbit) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — 1 unresolved (1 CodeRabbit) · 3 days stale · ⚠ merge conflict · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 1 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1199 feat(key-wallet)!: only final coins fund a build](https://github.com/dashpay/rust-dashcore/pull/1199) — ✋ changes requested · areas: dash-spv, key-wallet, key-wallet-manager · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/rust-dashcore#1398 fix(dash-spv): detect forks with a full block locator](https://github.com/dashpay/rust-dashcore/pull/1398) — ⚠ merge conflict · ✋ changes requested · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1490 ci: test only the crates a pull request changes](https://github.com/dashpay/rust-dashcore/pull/1490) — ✋ changes requested · areas: github, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
  - Blocker: Proceeded without coderabbitai: no review within the configured window
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Needs a human); fix or answer its threads, or post \`/manki review\`
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1558 fix(dash-spv)!: report quorum lookups the masternode lists do not cover](https://github.com/dashpay/rust-dashcore/pull/1558) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — ⚠ merge conflict · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1647 fix(dash-spv)!: handle invalid peer data inside the sync managers](https://github.com/dashpay/rust-dashcore/pull/1647) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="zocolini-needs-action"></a>
#### Needs action (8)
- [dashpay/rust-dashcore#1645 fix(dash-spv): keep mempool announcements made during spam](https://github.com/dashpay/rust-dashcore/pull/1645) — 2 unresolved (2 CodeRabbit) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — 1 unresolved (1 CodeRabbit) · 3 days stale · ⚠ merge conflict · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 1 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`
- [dashpay/rust-dashcore#1199 feat(key-wallet)!: only final coins fund a build](https://github.com/dashpay/rust-dashcore/pull/1199) — ✋ changes requested · areas: dash-spv, key-wallet, key-wallet-manager · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/rust-dashcore#1398 fix(dash-spv): detect forks with a full block locator](https://github.com/dashpay/rust-dashcore/pull/1398) — ⚠ merge conflict · ✋ changes requested · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1490 ci: test only the crates a pull request changes](https://github.com/dashpay/rust-dashcore/pull/1490) — ✋ changes requested · areas: github, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
  - Blocker: Proceeded without coderabbitai: no review within the configured window
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Needs a human); fix or answer its threads, or post \`/manki review\`
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — ⚠ merge conflict · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="zocolini-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/rust-dashcore#1398 fix(dash-spv): detect forks with a full block locator](https://github.com/dashpay/rust-dashcore/pull/1398) — ⚠ merge conflict · ✋ changes requested · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="zocolini-unresolved-comments"></a>
#### Unresolved Comments (3)
- [dashpay/rust-dashcore#1645 fix(dash-spv): keep mempool announcements made during spam](https://github.com/dashpay/rust-dashcore/pull/1645) — 2 unresolved (2 CodeRabbit) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
- [dashpay/rust-dashcore#1575 fix(dash-spv)!: resync on corrupt storage at startup and in lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — 1 unresolved (1 CodeRabbit) · 3 days stale · ⚠ merge conflict · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1639 feat(dash-spv): expose the InstantLock validator to clients](https://github.com/dashpay/rust-dashcore/pull/1639) — 1 unresolved (1 CodeRabbit) · 1 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Approval held: warnings wait for a fix or an accepted answer); if it waits for a person, post \`/skip-bots\`

<a id="zocolini-changes-requested"></a>
#### Changes Requested (4)
- [dashpay/rust-dashcore#1199 feat(key-wallet)!: only final coins fund a build](https://github.com/dashpay/rust-dashcore/pull/1199) — ✋ changes requested · areas: dash-spv, key-wallet, key-wallet-manager · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
- [dashpay/rust-dashcore#1398 fix(dash-spv): detect forks with a full block locator](https://github.com/dashpay/rust-dashcore/pull/1398) — ⚠ merge conflict · ✋ changes requested · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1490 ci: test only the crates a pull request changes](https://github.com/dashpay/rust-dashcore/pull/1490) — ✋ changes requested · areas: github, fallback · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection
  - Blocker: Proceeded without coderabbitai: no review within the configured window
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Needs a human); fix or answer its threads, or post \`/manki review\`
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="zocolini-ci-failing"></a>
#### CI Failing (1)
- [dashpay/rust-dashcore#1647 fix(dash-spv)!: handle invalid peer data inside the sync managers](https://github.com/dashpay/rust-dashcore/pull/1647) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="zocolini-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1558 fix(dash-spv)!: report quorum lookups the masternode lists do not cover](https://github.com/dashpay/rust-dashcore/pull/1558) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="zocolini-clean"></a>
#### Clean (1)
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — ⚠ merge conflict · areas: dash-spv, fallback · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Approval held: some changed files were not read); if it waits for a person, post \`/skip-bots\`
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="zocolini-ready-for-review"></a>
#### Ready for Review (15)
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6571 fix(platform-wallet)!: pay 144 duffs/byte on credit withdrawals by default](https://github.com/dashpay/platform/pull/6571) — by @HashEngineering · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — by @lklimek · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — by @lklimek · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8aff6a073e0afc01cbc25324d6152e30b453b33d
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — by @lklimek · areas: dpp, rs-platform-wallet, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6750 feat(platform-wallet): allow pooled drain asset lock proofs without change](https://github.com/dashpay/platform/pull/6750) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6768 feat(platform-wallet): support an optional BIP-39 passphrase for mnemonic wallets](https://github.com/dashpay/platform/pull/6768) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6814 fix(platform-wallet)!: use the wallet's P2PQKH addresses only from protocol version 16](https://github.com/dashpay/platform/pull/6814) — by @llbartekll · areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6845 feat(platform)!: add a private key exchange system contract at protocol version 16](https://github.com/dashpay/platform/pull/6845) — by @QuantumExplorer · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, js-wasm-sdk, system-contracts, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e530e6c859d8e4a80e87ef6388cee8d13ef28267
- [dashpay/platform#6846 fix(platform-wallet): keep disabled keys, token balance networks and catch-up errors across a restart](https://github.com/dashpay/platform/pull/6846) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6850 test(platform-wallet): share the persister test doubles and guard against new copies](https://github.com/dashpay/platform/pull/6850) — by @llbartekll · areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6853 fix(platform-wallet): report a failed withdrawal planning read as not sent](https://github.com/dashpay/platform/pull/6853) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6891 refactor(platform-wallet): share wallet sessions and unify sync and spend lifecycles](https://github.com/dashpay/platform/pull/6891) — by @PastaPastaPasta · areas: rs-platform-wallet, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1519 fix(key-wallet): credit again a swept loser's coins only it spent](https://github.com/dashpay/rust-dashcore/pull/1519) — by @PastaPastaPasta · areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="quantumexplorer"></a>
### @QuantumExplorer
<a id="quantumexplorer-open"></a>
#### Open (24)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 11 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 39 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 39 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 39 days stale · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 39 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 39 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 39 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 7 days stale · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 7 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 14 days stale · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 14 days old
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 36 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 36 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 6 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 6 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 6 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 6 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 6 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 6 days old
- [dashpay/grovedb#1104 docs(book): sync the quantum cryptography chapter's translations](https://github.com/dashpay/grovedb/pull/1104) — 1 unresolved (1 bot) · 2 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Scanning in storage order can still miss a late payment if its unseen tag was dropped**" — 2 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed ed2deee783ac639d991fb077787de8d9c98ae430
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4730 feat(platform)!: delta-based data contract update transition for protocol version 15](https://github.com/dashpay/platform/pull/4730) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6807 feat(platform)!: a DashPay contact request names a key exchange (PV16)](https://github.com/dashpay/platform/pull/6807) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · 🐢 targets feat/key-exchange-system-contract · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
- [dashpay/platform#6809 feat(sdk): private key exchanges between two identities](https://github.com/dashpay/platform/pull/6809) — 📝 draft · 🐢 targets feat/key-exchange-system-contract · areas: rust-sdk, fallback
- [dashpay/platform#6840 feat(platform-wallet): private key exchanges](https://github.com/dashpay/platform/pull/6840) — ✋ changes requested · 📝 draft · 🐢 targets feat/dashpay-hybrid-contact-request-client · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk, rust-sdk-ffi
- [dashpay/platform#6844 feat(platform-wallet): give an identity the key a key exchange is written to](https://github.com/dashpay/platform/pull/6844) — 📝 draft · 🐢 targets feat/dashpay-hybrid-contact-request-wallet · areas: rs-platform-wallet, rs-platform-wallet-ffi
- [dashpay/platform#6845 feat(platform)!: add a private key exchange system contract at protocol version 16](https://github.com/dashpay/platform/pull/6845) — areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, js-wasm-sdk, system-contracts, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e530e6c859d8e4a80e87ef6388cee8d13ef28267
- [dashpay/platform#6885 test(dpp): verify protocol 15 accepts 1,025 private document stores during schema validation](https://github.com/dashpay/platform/pull/6885) — areas: dpp · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c522abfb40ec0cd4a2554b2f1b71afe4fe8c3a1f
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-needs-action"></a>
#### Needs action (2)
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 36 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 36 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/grovedb#1104 docs(book): sync the quantum cryptography chapter's translations](https://github.com/dashpay/grovedb/pull/1104) — 1 unresolved (1 bot) · 2 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Scanning in storage order can still miss a late payment if its unseen tag was dropped**" — 2 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed ed2deee783ac639d991fb077787de8d9c98ae430
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="quantumexplorer-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 36 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 36 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/grovedb#1104 docs(book): sync the quantum cryptography chapter's translations](https://github.com/dashpay/grovedb/pull/1104) — 1 unresolved (1 bot) · 2 days stale · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Scanning in storage order can still miss a late payment if its unseen tag was dropped**" — 2 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed ed2deee783ac639d991fb077787de8d9c98ae430
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="quantumexplorer-draft"></a>
#### Draft (1)
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="quantumexplorer-stale"></a>
#### Stale (18)
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 11 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 39 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 39 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 39 days stale · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 39 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 39 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 39 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 7 days stale · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 7 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 14 days stale · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 14 days old
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 6 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 6 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 6 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 6 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 6 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 6 days old
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4730 feat(platform)!: delta-based data contract update transition for protocol version 15](https://github.com/dashpay/platform/pull/4730) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6807 feat(platform)!: a DashPay contact request names a key exchange (PV16)](https://github.com/dashpay/platform/pull/6807) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · 🐢 targets feat/key-exchange-system-contract · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
- [dashpay/platform#6809 feat(sdk): private key exchanges between two identities](https://github.com/dashpay/platform/pull/6809) — 📝 draft · 🐢 targets feat/key-exchange-system-contract · areas: rust-sdk, fallback
- [dashpay/platform#6840 feat(platform-wallet): private key exchanges](https://github.com/dashpay/platform/pull/6840) — ✋ changes requested · 📝 draft · 🐢 targets feat/dashpay-hybrid-contact-request-client · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk, rust-sdk-ffi
- [dashpay/platform#6844 feat(platform-wallet): give an identity the key a key exchange is written to](https://github.com/dashpay/platform/pull/6844) — 📝 draft · 🐢 targets feat/dashpay-hybrid-contact-request-wallet · areas: rs-platform-wallet, rs-platform-wallet-ffi

<a id="quantumexplorer-clean"></a>
#### Clean (3)
- [dashpay/platform#6845 feat(platform)!: add a private key exchange system contract at protocol version 16](https://github.com/dashpay/platform/pull/6845) — areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, js-wasm-sdk, system-contracts, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e530e6c859d8e4a80e87ef6388cee8d13ef28267
- [dashpay/platform#6885 test(dpp): verify protocol 15 accepts 1,025 private document stores during schema validation](https://github.com/dashpay/platform/pull/6885) — areas: dpp · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c522abfb40ec0cd4a2554b2f1b71afe4fe8c3a1f
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-ready-for-review"></a>
#### Ready for Review (8)
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — by @lklimek · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — by @lklimek · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8aff6a073e0afc01cbc25324d6152e30b453b33d
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — by @lklimek · areas: dpp, rs-platform-wallet, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6814 fix(platform-wallet)!: use the wallet's P2PQKH addresses only from protocol version 16](https://github.com/dashpay/platform/pull/6814) — by @llbartekll · areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6850 test(platform-wallet): share the persister test doubles and guard against new copies](https://github.com/dashpay/platform/pull/6850) — by @llbartekll · areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6857 fix(drive-abci): build a batch at the next block's height in check tx](https://github.com/dashpay/platform/pull/6857) — by @shumkov · areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 60d6072fb6cf40002987270026bc2163f5d03cd5
- [dashpay/platform#6891 refactor(platform-wallet): share wallet sessions and unify sync and spend lifecycles](https://github.com/dashpay/platform/pull/6891) — by @PastaPastaPasta · areas: rs-platform-wallet, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6905 feat(kotlin-sdk): sign one operation with keys it is adding](https://github.com/dashpay/platform/pull/6905) — by @HashEngineering · areas: kotlin-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="shumkov"></a>
### @shumkov
<a id="shumkov-open"></a>
#### Open (17)
- [dashpay/platform#6788 feat(platform)!: register document permissions at protocol version 16](https://github.com/dashpay/platform/pull/6788) — 1 unresolved (1 bot) · 1 days stale · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A fresh wallet fully validates the same contract twice when the network is at the candidate version**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#5763 docs: e2e test architecture and legacy JS retirement plans (draft, not for merge)](https://github.com/dashpay/platform/pull/5763) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — 📝 draft · areas: dashmate, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#6795 feat(platform)!: hand the actor to rules and references at protocol version 16](https://github.com/dashpay/platform/pull/6795) — 🐢 targets feat/document-permissions-in-pv16 · areas: rs-drive-abci, dpp, rust-sdk, rust-sdk-ffi, fallback
- [dashpay/platform#6800 feat(platform)!: decide document permissions and write a grantee's change in the owner's name](https://github.com/dashpay/platform/pull/6800) — 🐢 targets feat/document-permissions-actor · areas: rs-drive, rs-drive-abci, dpp, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback
- [dashpay/platform#6810 feat(platform)!: enforce document permissions on create, replace, delete and erase at protocol version 16](https://github.com/dashpay/platform/pull/6810) — 🐢 targets feat/document-permissions-decision · areas: rs-drive, rs-drive-abci, dpp, fallback
- [dashpay/platform#6821 feat(platform)!: enforce document permissions on transfer, price update and purchase at protocol version 16](https://github.com/dashpay/platform/pull/6821) — 🐢 targets feat/document-permissions-enforcement · areas: rs-drive, rs-drive-abci, dpp, fallback
- [dashpay/platform#6830 feat(platform)!: record who wrote a revision as $editorId on document types with permissions](https://github.com/dashpay/platform/pull/6830) — 🐢 targets feat/document-permissions-asset-actions · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, fallback
- [dashpay/platform#6834 feat(sdk): read and sign document permissions from the SDKs, and their book chapter](https://github.com/dashpay/platform/pull/6834) — 🐢 targets feat/document-permissions-editor-id · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, fallback
- [dashpay/platform#6857 fix(drive-abci): build a batch at the next block's height in check tx](https://github.com/dashpay/platform/pull/6857) — areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 60d6072fb6cf40002987270026bc2163f5d03cd5
- [dashpay/platform#6896 fix(drive-abci): bill the elements an inList list collects](https://github.com/dashpay/platform/pull/6896) — 🐢 targets feat/document-permissions-enforcement · areas: rs-drive-abci, dpp, fallback
- [dashpay/platform#6897 chore: merge v5.2-dev into v5.3-dev](https://github.com/dashpay/platform/pull/6897) — 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed add072b9236efac7e316bc17a48d1c9e18a2dfca
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#6788 feat(platform)!: register document permissions at protocol version 16](https://github.com/dashpay/platform/pull/6788) — 1 unresolved (1 bot) · 1 days stale · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A fresh wallet fully validates the same contract twice when the network is at the candidate version**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="shumkov-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#6788 feat(platform)!: register document permissions at protocol version 16](https://github.com/dashpay/platform/pull/6788) — 1 unresolved (1 bot) · 1 days stale · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A fresh wallet fully validates the same contract twice when the network is at the candidate version**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="shumkov-draft"></a>
#### Draft (4)
- [dashpay/platform#5763 docs: e2e test architecture and legacy JS retirement plans (draft, not for merge)](https://github.com/dashpay/platform/pull/5763) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — 📝 draft · areas: dashmate, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1630 feat(rpc-json)!: read the block size limit Dash Core reports](https://github.com/dashpay/rust-dashcore/pull/1630) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1631 feat(dashcore)!: decode coinbase payload version 5](https://github.com/dashpay/rust-dashcore/pull/1631) — 📝 draft · areas: dash-spv, key-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-stale"></a>
#### Stale (11)
- [dashpay/platform#6679 feat!: support registered masternode multipart payouts in protocol version 16](https://github.com/dashpay/platform/pull/6679) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6771 feat(dashmate): add Core post-quantum key adapter, BLS24 DKG support, and seed redaction](https://github.com/dashpay/platform/pull/6771) — 🐢 targets feat/core-v25-pqai · areas: dashmate
- [dashpay/platform#6795 feat(platform)!: hand the actor to rules and references at protocol version 16](https://github.com/dashpay/platform/pull/6795) — 🐢 targets feat/document-permissions-in-pv16 · areas: rs-drive-abci, dpp, rust-sdk, rust-sdk-ffi, fallback
- [dashpay/platform#6800 feat(platform)!: decide document permissions and write a grantee's change in the owner's name](https://github.com/dashpay/platform/pull/6800) — 🐢 targets feat/document-permissions-actor · areas: rs-drive, rs-drive-abci, dpp, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback
- [dashpay/platform#6810 feat(platform)!: enforce document permissions on create, replace, delete and erase at protocol version 16](https://github.com/dashpay/platform/pull/6810) — 🐢 targets feat/document-permissions-decision · areas: rs-drive, rs-drive-abci, dpp, fallback
- [dashpay/platform#6821 feat(platform)!: enforce document permissions on transfer, price update and purchase at protocol version 16](https://github.com/dashpay/platform/pull/6821) — 🐢 targets feat/document-permissions-enforcement · areas: rs-drive, rs-drive-abci, dpp, fallback
- [dashpay/platform#6830 feat(platform)!: record who wrote a revision as $editorId on document types with permissions](https://github.com/dashpay/platform/pull/6830) — 🐢 targets feat/document-permissions-asset-actions · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, rust-sdk-ffi, fallback
- [dashpay/platform#6834 feat(sdk): read and sign document permissions from the SDKs, and their book chapter](https://github.com/dashpay/platform/pull/6834) — 🐢 targets feat/document-permissions-editor-id · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, fallback
- [dashpay/platform#6896 fix(drive-abci): bill the elements an inList list collects](https://github.com/dashpay/platform/pull/6896) — 🐢 targets feat/document-permissions-enforcement · areas: rs-drive-abci, dpp, fallback
- [dashpay/platform#6897 chore: merge v5.2-dev into v5.3-dev](https://github.com/dashpay/platform/pull/6897) — 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, js-wasm-sdk, rust-dapi, system-contracts, kotlin-sdk, sdk-parity, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed add072b9236efac7e316bc17a48d1c9e18a2dfca
- [dashpay/rust-dashcore#1629 fix(key-wallet): recognize provider transactions with trailing payload bytes](https://github.com/dashpay/rust-dashcore/pull/1629) — 📝 draft · 🐢 targets feat/core-v25-pqai · areas: key-wallet, fallback

<a id="shumkov-clean"></a>
#### Clean (1)
- [dashpay/platform#6857 fix(drive-abci): build a batch at the next block's height in check tx](https://github.com/dashpay/platform/pull/6857) — areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 60d6072fb6cf40002987270026bc2163f5d03cd5

<a id="shumkov-ready-for-review"></a>
#### Ready for Review (13)
- [dashpay/platform#6571 fix(platform-wallet)!: pay 144 duffs/byte on credit withdrawals by default](https://github.com/dashpay/platform/pull/6571) — by @HashEngineering · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — by @lklimek · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — by @lklimek · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8aff6a073e0afc01cbc25324d6152e30b453b33d
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — by @lklimek · areas: dpp, rs-platform-wallet, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6768 feat(platform-wallet): support an optional BIP-39 passphrase for mnemonic wallets](https://github.com/dashpay/platform/pull/6768) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6814 fix(platform-wallet)!: use the wallet's P2PQKH addresses only from protocol version 16](https://github.com/dashpay/platform/pull/6814) — by @llbartekll · areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6845 feat(platform)!: add a private key exchange system contract at protocol version 16](https://github.com/dashpay/platform/pull/6845) — by @QuantumExplorer · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, js-wasm-sdk, system-contracts, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e530e6c859d8e4a80e87ef6388cee8d13ef28267
- [dashpay/platform#6850 test(platform-wallet): share the persister test doubles and guard against new copies](https://github.com/dashpay/platform/pull/6850) — by @llbartekll · areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6885 test(dpp): verify protocol 15 accepts 1,025 private document stores during schema validation](https://github.com/dashpay/platform/pull/6885) — by @QuantumExplorer · areas: dpp · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed c522abfb40ec0cd4a2554b2f1b71afe4fe8c3a1f
- [dashpay/platform#6891 refactor(platform-wallet): share wallet sessions and unify sync and spend lifecycles](https://github.com/dashpay/platform/pull/6891) — by @PastaPastaPasta · areas: rs-platform-wallet, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6905 feat(kotlin-sdk): sign one operation with keys it is adding](https://github.com/dashpay/platform/pull/6905) — by @HashEngineering · areas: kotlin-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — by @Claudius-Maginificent · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi"></a>
### @romchornyi
<a id="romchornyi-open"></a>
#### Open (13)
- [dashpay/platform#5930 feat(platform-wallet): record the payment intent of external asset locks](https://github.com/dashpay/platform/pull/5930) — 12 unresolved (12 bot) · 24 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-recipients-store · areas: rs-platform-wallet, rs-platform-wallet-ffi
  - Top thread: "✅ **Resolved** at \`a2ed9e10\`; see the replies below." — 24 days old
- [dashpay/platform#6273 feat(kotlin-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6273) — 10 unresolved (10 bot) · 17 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: kotlin-sdk, sdk-parity
  - Top thread: "🔴 Blocking: The Android wallet database cannot open after upgrading from the published 5.1 dev SDKs**" — 17 days old
- [dashpay/platform#6139 feat(swift-sdk): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/6139) — 9 unresolved (9 bot) · 19 days stale · 📝 draft · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: swift-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`a242c339\`; see the replies below." — 19 days old
- [dashpay/platform#6272 feat(swift-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6272) — 6 unresolved (6 bot) · 17 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: swift-sdk, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`c154235e\`; see the replies below." — 17 days old
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — 7 unresolved (7 bot) · 8 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage
  - Top thread: "✅ **Resolved** at \`6bda1ff0\`; see the replies below." — 8 days old
- [dashpay/platform#5258 feat(platform-wallet): probe the network about sends with an unknown broadcast outcome](https://github.com/dashpay/platform/pull/5258) — 3 unresolved (3 human) · 58 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: draft
  - Top thread: "\[P2\] Carry the originating wallet generation in probe events" — 58 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5540 fix(platform-wallet): store externally supplied identity keys without a derivation breadcrumb](https://github.com/dashpay/platform/pull/5540) — 3 unresolved (3 bot) · 51 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`b25b2543\`; see the replies below." — 51 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5549 fix(platform-wallet-storage): restore DashPay contact address pools on SQLite load](https://github.com/dashpay/platform/pull/5549) — 3 unresolved (3 bot) · 50 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "✅ **Withdrawn** at \`2bee2705\`; see the replies below." — 50 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6909 fix(swift-sdk): report why an identity key's breadcrumb did not sign](https://github.com/dashpay/platform/pull/6909) — 2 unresolved (2 bot) · 0 days stale · 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Existing exhaustive switches over KeychainSigner.Error can stop compiling after the SDK update**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 06a9ff607151d9d10106deb860a7e7ae181bbfc6
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6549 feat(platform-wallet): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/6549) — 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6736 feat(platform-wallet)!: type the shielded tip's missing name, missing address and changed recipient](https://github.com/dashpay/platform/pull/6736) — 📝 draft · 🐢 targets feat/plan-bound-shielded-tip · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0056efdb3364f370416b63bcd5c04fd1811a040e

<a id="romchornyi-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#6909 fix(swift-sdk): report why an identity key's breadcrumb did not sign](https://github.com/dashpay/platform/pull/6909) — 2 unresolved (2 bot) · 0 days stale · 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Existing exhaustive switches over KeychainSigner.Error can stop compiling after the SDK update**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 06a9ff607151d9d10106deb860a7e7ae181bbfc6

<a id="romchornyi-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#6909 fix(swift-sdk): report why an identity key's breadcrumb did not sign](https://github.com/dashpay/platform/pull/6909) — 2 unresolved (2 bot) · 0 days stale · 🔴 CI failing · areas: swift-sdk · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Existing exhaustive switches over KeychainSigner.Error can stop compiling after the SDK update**" — 0 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 06a9ff607151d9d10106deb860a7e7ae181bbfc6

<a id="romchornyi-ci-failing"></a>
#### CI Failing (1)
- [dashpay/platform#6848 fix(platform-wallet)!: refresh contact profiles once a minute](https://github.com/dashpay/platform/pull/6848) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 0056efdb3364f370416b63bcd5c04fd1811a040e

<a id="romchornyi-draft"></a>
#### Draft (5)
- [dashpay/platform#5258 feat(platform-wallet): probe the network about sends with an unknown broadcast outcome](https://github.com/dashpay/platform/pull/5258) — 3 unresolved (3 human) · 58 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: draft
  - Top thread: "\[P2\] Carry the originating wallet generation in probe events" — 58 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5540 fix(platform-wallet): store externally supplied identity keys without a derivation breadcrumb](https://github.com/dashpay/platform/pull/5540) — 3 unresolved (3 bot) · 51 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`b25b2543\`; see the replies below." — 51 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5549 fix(platform-wallet-storage): restore DashPay contact address pools on SQLite load](https://github.com/dashpay/platform/pull/5549) — 3 unresolved (3 bot) · 50 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "✅ **Withdrawn** at \`2bee2705\`; see the replies below." — 50 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6549 feat(platform-wallet): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/6549) — 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-stale"></a>
#### Stale (6)
- [dashpay/platform#5930 feat(platform-wallet): record the payment intent of external asset locks](https://github.com/dashpay/platform/pull/5930) — 12 unresolved (12 bot) · 24 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-recipients-store · areas: rs-platform-wallet, rs-platform-wallet-ffi
  - Top thread: "✅ **Resolved** at \`a2ed9e10\`; see the replies below." — 24 days old
- [dashpay/platform#6273 feat(kotlin-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6273) — 10 unresolved (10 bot) · 17 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: kotlin-sdk, sdk-parity
  - Top thread: "🔴 Blocking: The Android wallet database cannot open after upgrading from the published 5.1 dev SDKs**" — 17 days old
- [dashpay/platform#6139 feat(swift-sdk): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/6139) — 9 unresolved (9 bot) · 19 days stale · 📝 draft · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: swift-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`a242c339\`; see the replies below." — 19 days old
- [dashpay/platform#6272 feat(swift-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6272) — 6 unresolved (6 bot) · 17 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: swift-sdk, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`c154235e\`; see the replies below." — 17 days old
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — 7 unresolved (7 bot) · 8 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage
  - Top thread: "✅ **Resolved** at \`6bda1ff0\`; see the replies below." — 8 days old
- [dashpay/platform#6736 feat(platform-wallet)!: type the shielded tip's missing name, missing address and changed recipient](https://github.com/dashpay/platform/pull/6736) — 📝 draft · 🐢 targets feat/plan-bound-shielded-tip · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk

<a id="romchornyi-ready-for-review"></a>
#### Ready for Review (11)
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — by @lklimek · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8aff6a073e0afc01cbc25324d6152e30b453b33d
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — by @lklimek · areas: dpp, rs-platform-wallet, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6750 feat(platform-wallet): allow pooled drain asset lock proofs without change](https://github.com/dashpay/platform/pull/6750) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6768 feat(platform-wallet): support an optional BIP-39 passphrase for mnemonic wallets](https://github.com/dashpay/platform/pull/6768) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6814 fix(platform-wallet)!: use the wallet's P2PQKH addresses only from protocol version 16](https://github.com/dashpay/platform/pull/6814) — by @llbartekll · areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6845 feat(platform)!: add a private key exchange system contract at protocol version 16](https://github.com/dashpay/platform/pull/6845) — by @QuantumExplorer · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, js-wasm-sdk, system-contracts, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e530e6c859d8e4a80e87ef6388cee8d13ef28267
- [dashpay/platform#6846 fix(platform-wallet): keep disabled keys, token balance networks and catch-up errors across a restart](https://github.com/dashpay/platform/pull/6846) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6850 test(platform-wallet): share the persister test doubles and guard against new copies](https://github.com/dashpay/platform/pull/6850) — by @llbartekll · areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6891 refactor(platform-wallet): share wallet sessions and unify sync and spend lifecycles](https://github.com/dashpay/platform/pull/6891) — by @PastaPastaPasta · areas: rs-platform-wallet, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6905 feat(kotlin-sdk): sign one operation with keys it is adding](https://github.com/dashpay/platform/pull/6905) — by @HashEngineering · areas: kotlin-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="hashengineering"></a>
### @HashEngineering
<a id="hashengineering-open"></a>
#### Open (8)
- [dashpay/platform#5933 feat(kotlin-sdk): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5933) — 4 unresolved (4 bot) · 12 days stale · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`f744b388\`; see the replies below." — 12 days old
- [dashpay/platform#5931 feat(platform-wallet): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5931) — 2 unresolved (2 bot) · 9 days stale · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Top thread: "✅ **Resolved** at \`36a4dbae\`; see the replies below." — 9 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#5479 feat(platform-wallet-storage): persist DashPay backfill coverage and outbound-account markers](https://github.com/dashpay/platform/pull/5479) — 2 unresolved (2 bot) · 8 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Top thread: "🟡 Suggestion: The schema guide promises a label refresh that healthy restored contacts skip**" — 8 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6571 fix(platform-wallet)!: pay 144 duffs/byte on credit withdrawals by default](https://github.com/dashpay/platform/pull/6571) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback
- [dashpay/platform#6905 feat(kotlin-sdk): sign one operation with keys it is adding](https://github.com/dashpay/platform/pull/6905) — areas: kotlin-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#6906 feat(kotlin-sdk): delete an indexOnly document by its values](https://github.com/dashpay/platform/pull/6906) — 📝 draft · areas: kotlin-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6910 feat(kotlin-sdk): read the current epoch with proofs](https://github.com/dashpay/platform/pull/6910) — ⚠ merge conflict · 📝 draft · areas: kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="hashengineering-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#5931 feat(platform-wallet): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5931) — 2 unresolved (2 bot) · 9 days stale · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Top thread: "✅ **Resolved** at \`36a4dbae\`; see the replies below." — 9 days old
  - Blocker: Human approval or objection resolution is required

<a id="hashengineering-ready-for-human"></a>
#### Ready for human (2)
- [dashpay/platform#5931 feat(platform-wallet): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5931) — 2 unresolved (2 bot) · 9 days stale · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Top thread: "✅ **Resolved** at \`36a4dbae\`; see the replies below." — 9 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6571 fix(platform-wallet)!: pay 144 duffs/byte on credit withdrawals by default](https://github.com/dashpay/platform/pull/6571) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="hashengineering-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#5931 feat(platform-wallet): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5931) — 2 unresolved (2 bot) · 9 days stale · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Top thread: "✅ **Resolved** at \`36a4dbae\`; see the replies below." — 9 days old
  - Blocker: Human approval or objection resolution is required

<a id="hashengineering-draft"></a>
#### Draft (3)
- [dashpay/platform#5479 feat(platform-wallet-storage): persist DashPay backfill coverage and outbound-account markers](https://github.com/dashpay/platform/pull/5479) — 2 unresolved (2 bot) · 8 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Top thread: "🟡 Suggestion: The schema guide promises a label refresh that healthy restored contacts skip**" — 8 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6906 feat(kotlin-sdk): delete an indexOnly document by its values](https://github.com/dashpay/platform/pull/6906) — 📝 draft · areas: kotlin-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6910 feat(kotlin-sdk): read the current epoch with proofs](https://github.com/dashpay/platform/pull/6910) — ⚠ merge conflict · 📝 draft · areas: kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="hashengineering-stale"></a>
#### Stale (2)
- [dashpay/platform#5933 feat(kotlin-sdk): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5933) — 4 unresolved (4 bot) · 12 days stale · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: rs-platform-wallet-ffi, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`f744b388\`; see the replies below." — 12 days old
- [dashpay/platform#6881 fix(kotlin-sdk): start SPV and retry the wallet load in KotlinExampleApp](https://github.com/dashpay/platform/pull/6881) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · 🐢 targets fix/wallet-load-history-replay · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback

<a id="hashengineering-clean"></a>
#### Clean (2)
- [dashpay/platform#6571 fix(platform-wallet)!: pay 144 duffs/byte on credit withdrawals by default](https://github.com/dashpay/platform/pull/6571) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6905 feat(kotlin-sdk): sign one operation with keys it is adding](https://github.com/dashpay/platform/pull/6905) — areas: kotlin-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="hashengineering-ready-for-review"></a>
#### Ready for Review (11)
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6658 fix: report a refused managed mint as not sent and rank BLS credit keys after wallet key types](https://github.com/dashpay/platform/pull/6658) — by @lklimek · areas: dpp, rs-platform-wallet, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6750 feat(platform-wallet): allow pooled drain asset lock proofs without change](https://github.com/dashpay/platform/pull/6750) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6768 feat(platform-wallet): support an optional BIP-39 passphrase for mnemonic wallets](https://github.com/dashpay/platform/pull/6768) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6814 fix(platform-wallet)!: use the wallet's P2PQKH addresses only from protocol version 16](https://github.com/dashpay/platform/pull/6814) — by @llbartekll · areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6845 feat(platform)!: add a private key exchange system contract at protocol version 16](https://github.com/dashpay/platform/pull/6845) — by @QuantumExplorer · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, js-wasm-sdk, system-contracts, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e530e6c859d8e4a80e87ef6388cee8d13ef28267
- [dashpay/platform#6846 fix(platform-wallet): keep disabled keys, token balance networks and catch-up errors across a restart](https://github.com/dashpay/platform/pull/6846) — by @llbartekll · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6850 test(platform-wallet): share the persister test doubles and guard against new copies](https://github.com/dashpay/platform/pull/6850) — by @llbartekll · areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6853 fix(platform-wallet): report a failed withdrawal planning read as not sent](https://github.com/dashpay/platform/pull/6853) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6891 refactor(platform-wallet): share wallet sessions and unify sync and spend lifecycles](https://github.com/dashpay/platform/pull/6891) — by @PastaPastaPasta · areas: rs-platform-wallet, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="xdustinface"></a>
### @xdustinface
<a id="xdustinface-open"></a>
#### Open (14)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — 1 unresolved (1 CodeRabbit) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Automatic review paused); post \`/manki review\` to resume it
- [dashpay/rust-dashcore#1375 fix(dash-spv): rank a stalled peer last when routing](https://github.com/dashpay/rust-dashcore/pull/1375) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1586 fix(dash-spv): keep parked InstantSend locks on disconnect](https://github.com/dashpay/rust-dashcore/pull/1586) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1587 fix(dash-spv): reclaim expired entries in the ban table](https://github.com/dashpay/rust-dashcore/pull/1587) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1588 fix(dash-spv)!: stop header segments at their target](https://github.com/dashpay/rust-dashcore/pull/1588) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1594 fix(dash-spv)!: request InstantSend locks through the broker](https://github.com/dashpay/rust-dashcore/pull/1594) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1596 fix(key-wallet-manager): register accounts made by \`create_account\`](https://github.com/dashpay/rust-dashcore/pull/1596) — 📝 draft · areas: key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1600 fix(key-wallet)!: refuse caller outputs on an asset lock](https://github.com/dashpay/rust-dashcore/pull/1600) — ⚠ merge conflict · 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1602 fix(dash-spv)!: match new scripts against recent committed filters](https://github.com/dashpay/rust-dashcore/pull/1602) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet-manager
- [dashpay/rust-dashcore#1638 test: use the compacted regtest fixtures](https://github.com/dashpay/rust-dashcore/pull/1638) — 🔴 CI failing · 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1642 feat(dashcore-rpc)!: choose the wallet type in \`create_wallet\`](https://github.com/dashpay/rust-dashcore/pull/1642) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1643 fix(rpc-json)!: parse the RPC output of Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1643) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1644 test: run the dashd tests on Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1644) — 📝 draft · 🐢 targets test/compacted-regtest-fixtures · areas: github, fallback

<a id="xdustinface-needs-action"></a>
#### Needs action (1)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — 1 unresolved (1 CodeRabbit) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Automatic review paused); post \`/manki review\` to resume it

<a id="xdustinface-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — 1 unresolved (1 CodeRabbit) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: manki-review did not approve this head (Automatic review paused); post \`/manki review\` to resume it

<a id="xdustinface-draft"></a>
#### Draft (11)
- [dashpay/rust-dashcore#1375 fix(dash-spv): rank a stalled peer last when routing](https://github.com/dashpay/rust-dashcore/pull/1375) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1586 fix(dash-spv): keep parked InstantSend locks on disconnect](https://github.com/dashpay/rust-dashcore/pull/1586) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1587 fix(dash-spv): reclaim expired entries in the ban table](https://github.com/dashpay/rust-dashcore/pull/1587) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1588 fix(dash-spv)!: stop header segments at their target](https://github.com/dashpay/rust-dashcore/pull/1588) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1594 fix(dash-spv)!: request InstantSend locks through the broker](https://github.com/dashpay/rust-dashcore/pull/1594) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1596 fix(key-wallet-manager): register accounts made by \`create_account\`](https://github.com/dashpay/rust-dashcore/pull/1596) — 📝 draft · areas: key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1600 fix(key-wallet)!: refuse caller outputs on an asset lock](https://github.com/dashpay/rust-dashcore/pull/1600) — ⚠ merge conflict · 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1602 fix(dash-spv)!: match new scripts against recent committed filters](https://github.com/dashpay/rust-dashcore/pull/1602) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1638 test: use the compacted regtest fixtures](https://github.com/dashpay/rust-dashcore/pull/1638) — 🔴 CI failing · 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1642 feat(dashcore-rpc)!: choose the wallet type in \`create_wallet\`](https://github.com/dashpay/rust-dashcore/pull/1642) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1643 fix(rpc-json)!: parse the RPC output of Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1643) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="xdustinface-stale"></a>
#### Stale (2)
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet-manager
- [dashpay/rust-dashcore#1644 test: run the dashd tests on Dash Core 24](https://github.com/dashpay/rust-dashcore/pull/1644) — 📝 draft · 🐢 targets test/compacted-regtest-fixtures · areas: github, fallback

<a id="xdustinface-ready-for-review"></a>
#### Ready for Review (1)
- [dashpay/rust-dashcore#1519 fix(key-wallet): credit again a swept loser's coins only it spent](https://github.com/dashpay/rust-dashcore/pull/1519) — by @PastaPastaPasta · areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="pastapastapasta"></a>
### @PastaPastaPasta
<a id="pastapastapasta-open"></a>
#### Open (34)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state (protocol v15)](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 68 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 68 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6370 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/6370) — 10 unresolved (10 bot) · 15 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive-abci, fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/platform/issues/6374) at \`d3ed…" — 15 days old
- [dashpay/platform#5786 feat(sdk): tri-state quorum lookups, bounded funding retries and a DPNS contest policy in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5786) — 3 unresolved (3 bot) · 36 days stale · ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-platform-wallet, rust-sdk, js-wasm-sdk, fallback · Policy: draft
  - Top thread: "✅ **Resolved** at \`e46d43eb\`; see the replies below." — 36 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — 1 unresolved (1 bot) · 67 days stale · 📝 draft · areas: github, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Correct the claim that PV13 reaches the V0 proof decoder**" — 67 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6886 fix(platform-wallet): keep shielded receipts separate from sends in the same scan](https://github.com/dashpay/platform/pull/6886) — 3 unresolved (3 bot) · 1 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A failed history correction is not retried when the wallet binds again**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 14 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 14 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 14 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 14 days old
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
- [dashpay/platform#5784 fix(platform-wallet): export AssetLockBuildAmount](https://github.com/dashpay/platform/pull/5784) — 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5802 fix(platform-wallet-storage): don't look for or count non-funds used addresses as unresolved](https://github.com/dashpay/platform/pull/5802) — ⚠ merge conflict · 📝 draft · areas: wallet-storage, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6042 feat(platform-wallet-ffi): prefetch shielded spend anchors when a send screen opens](https://github.com/dashpay/platform/pull/6042) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6259 fix(platform-wallet-storage): restore only InstantSend locks stored as verified](https://github.com/dashpay/platform/pull/6259) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6264 fix(platform-wallet-storage): keep a DashPay contact payable after it rotates its payment xpub](https://github.com/dashpay/platform/pull/6264) — 📝 draft · 🐢 targets fix/storage-verified-instant-locks · areas: wallet-storage
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6269 fix(platform-wallet): forward the dismissal and sweep calls](https://github.com/dashpay/platform/pull/6269) — ⚠ merge conflict · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, rust-dapi, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6293 feat(platform-wallet-storage): persist the wallet's dismissed transactions](https://github.com/dashpay/platform/pull/6293) — 📝 draft · 🐢 targets fix/storage-verified-instant-locks · areas: rs-platform-wallet, wallet-storage
- [dashpay/platform#6302 fix(platform-wallet): store key-wallet's dismissals and restore them on load](https://github.com/dashpay/platform/pull/6302) — 📝 draft · 🐢 targets integration/dashwallet-desktop-6 · areas: rs-platform-wallet, wallet-storage
- [dashpay/platform#6750 feat(platform-wallet): allow pooled drain asset lock proofs without change](https://github.com/dashpay/platform/pull/6750) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6853 fix(platform-wallet): report a failed withdrawal planning read as not sent](https://github.com/dashpay/platform/pull/6853) — areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6891 refactor(platform-wallet): share wallet sessions and unify sync and spend lifecycles](https://github.com/dashpay/platform/pull/6891) — areas: rs-platform-wallet, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6911 refactor(platform-wallet): give each wallet registration one owner for its state](https://github.com/dashpay/platform/pull/6911) — 📝 draft · 🐢 targets refactor/platform-wallet-rebuild · areas: rs-platform-wallet
- [dashpay/rust-dashcore#1512 feat(dash-spv): opt-in mempool relay while filters still sync](https://github.com/dashpay/rust-dashcore/pull/1512) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1516 fix(dash-spv): look at the mempool again when the wallets change](https://github.com/dashpay/rust-dashcore/pull/1516) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1519 fix(key-wallet): credit again a swept loser's coins only it spent](https://github.com/dashpay/rust-dashcore/pull/1519) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="pastapastapasta-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#6886 fix(platform-wallet): keep shielded receipts separate from sends in the same scan](https://github.com/dashpay/platform/pull/6886) — 3 unresolved (3 bot) · 1 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A failed history correction is not retried when the wallet binds again**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="pastapastapasta-ready-for-human"></a>
#### Ready for human (6)
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6750 feat(platform-wallet): allow pooled drain asset lock proofs without change](https://github.com/dashpay/platform/pull/6750) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6853 fix(platform-wallet): report a failed withdrawal planning read as not sent](https://github.com/dashpay/platform/pull/6853) — areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6891 refactor(platform-wallet): share wallet sessions and unify sync and spend lifecycles](https://github.com/dashpay/platform/pull/6891) — areas: rs-platform-wallet, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1519 fix(key-wallet): credit again a swept loser's coins only it spent](https://github.com/dashpay/rust-dashcore/pull/1519) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="pastapastapasta-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#6886 fix(platform-wallet): keep shielded receipts separate from sends in the same scan](https://github.com/dashpay/platform/pull/6886) — 3 unresolved (3 bot) · 1 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A failed history correction is not retried when the wallet binds again**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="pastapastapasta-ci-failing"></a>
#### CI Failing (1)
- [dashpay/rust-dashcore#1512 feat(dash-spv): opt-in mempool relay while filters still sync](https://github.com/dashpay/rust-dashcore/pull/1512) — 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Blocker: manki-review did not approve this head (Changes requested); fix or answer its threads, or post \`/manki review\`
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="pastapastapasta-draft"></a>
#### Draft (13)
- [dashpay/platform#5786 feat(sdk): tri-state quorum lookups, bounded funding retries and a DPNS contest policy in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5786) — 3 unresolved (3 bot) · 36 days stale · ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-platform-wallet, rust-sdk, js-wasm-sdk, fallback · Policy: draft
  - Top thread: "✅ **Resolved** at \`e46d43eb\`; see the replies below." — 36 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — 1 unresolved (1 bot) · 67 days stale · 📝 draft · areas: github, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Correct the claim that PV13 reaches the V0 proof decoder**" — 67 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5475 feat(sdk): forward DashPay profiles, invitations and masternode voting in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5475) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5610 perf(sdk): verify each block's signature once instead of on every proved response](https://github.com/dashpay/platform/pull/5610) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5784 fix(platform-wallet): export AssetLockBuildAmount](https://github.com/dashpay/platform/pull/5784) — 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5802 fix(platform-wallet-storage): don't look for or count non-funds used addresses as unresolved](https://github.com/dashpay/platform/pull/5802) — ⚠ merge conflict · 📝 draft · areas: wallet-storage, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6042 feat(platform-wallet-ffi): prefetch shielded spend anchors when a send screen opens](https://github.com/dashpay/platform/pull/6042) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6259 fix(platform-wallet-storage): restore only InstantSend locks stored as verified](https://github.com/dashpay/platform/pull/6259) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6269 fix(platform-wallet): forward the dismissal and sweep calls](https://github.com/dashpay/platform/pull/6269) — ⚠ merge conflict · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1516 fix(dash-spv): look at the mempool again when the wallets change](https://github.com/dashpay/rust-dashcore/pull/1516) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-stale"></a>
#### Stale (13)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state (protocol v15)](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 68 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 68 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6370 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/6370) — 10 unresolved (10 bot) · 15 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive-abci, fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/platform/issues/6374) at \`d3ed…" — 15 days old
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 14 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 14 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 14 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 14 days old
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6264 fix(platform-wallet-storage): keep a DashPay contact payable after it rotates its payment xpub](https://github.com/dashpay/platform/pull/6264) — 📝 draft · 🐢 targets fix/storage-verified-instant-locks · areas: wallet-storage
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, rust-dapi, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6293 feat(platform-wallet-storage): persist the wallet's dismissed transactions](https://github.com/dashpay/platform/pull/6293) — 📝 draft · 🐢 targets fix/storage-verified-instant-locks · areas: rs-platform-wallet, wallet-storage
- [dashpay/platform#6302 fix(platform-wallet): store key-wallet's dismissals and restore them on load](https://github.com/dashpay/platform/pull/6302) — 📝 draft · 🐢 targets integration/dashwallet-desktop-6 · areas: rs-platform-wallet, wallet-storage
- [dashpay/platform#6911 refactor(platform-wallet): give each wallet registration one owner for its state](https://github.com/dashpay/platform/pull/6911) — 📝 draft · 🐢 targets refactor/platform-wallet-rebuild · areas: rs-platform-wallet

<a id="pastapastapasta-clean"></a>
#### Clean (6)
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6750 feat(platform-wallet): allow pooled drain asset lock proofs without change](https://github.com/dashpay/platform/pull/6750) — areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6853 fix(platform-wallet): report a failed withdrawal planning read as not sent](https://github.com/dashpay/platform/pull/6853) — areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6891 refactor(platform-wallet): share wallet sessions and unify sync and spend lifecycles](https://github.com/dashpay/platform/pull/6891) — areas: rs-platform-wallet, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1519 fix(key-wallet): credit again a swept loser's coins only it spent](https://github.com/dashpay/rust-dashcore/pull/1519) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="thepastaclaw"></a>
### @thepastaclaw
<a id="thepastaclaw-open"></a>
#### Open (1)
- [dashpay/platform#5581 feat(platform): add proof-backed asset lock outpoint query](https://github.com/dashpay/platform/pull/5581) — 2 unresolved (2 CodeRabbit) · 6 days stale · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, swift-sdk, rust-sdk, rust-dapi, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 6 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="thepastaclaw-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#5581 feat(platform): add proof-backed asset lock outpoint query](https://github.com/dashpay/platform/pull/5581) — 2 unresolved (2 CodeRabbit) · 6 days stale · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, swift-sdk, rust-sdk, rust-dapi, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 6 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="llbartekll"></a>
### @llbartekll
<a id="llbartekll-open"></a>
#### Open (7)
- [dashpay/platform#6768 feat(platform-wallet): support an optional BIP-39 passphrase for mnemonic wallets](https://github.com/dashpay/platform/pull/6768) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6814 fix(platform-wallet)!: use the wallet's P2PQKH addresses only from protocol version 16](https://github.com/dashpay/platform/pull/6814) — areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6846 fix(platform-wallet): keep disabled keys, token balance networks and catch-up errors across a restart](https://github.com/dashpay/platform/pull/6846) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6850 test(platform-wallet): share the persister test doubles and guard against new copies](https://github.com/dashpay/platform/pull/6850) — areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6851 fix(platform-wallet): record the identity a registration asset lock already created](https://github.com/dashpay/platform/pull/6851) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6862 feat(platform-wallet): top up an identity from automatically selected addresses](https://github.com/dashpay/platform/pull/6862) — 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#6893 feat(platform-wallet): burn a token from its shielded pool](https://github.com/dashpay/platform/pull/6893) — ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="llbartekll-needs-action"></a>
#### Needs action (2)
- [dashpay/platform#6851 fix(platform-wallet): record the identity a registration asset lock already created](https://github.com/dashpay/platform/pull/6851) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6893 feat(platform-wallet): burn a token from its shielded pool](https://github.com/dashpay/platform/pull/6893) — ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="llbartekll-ready-for-human"></a>
#### Ready for human (5)
- [dashpay/platform#6768 feat(platform-wallet): support an optional BIP-39 passphrase for mnemonic wallets](https://github.com/dashpay/platform/pull/6768) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6814 fix(platform-wallet)!: use the wallet's P2PQKH addresses only from protocol version 16](https://github.com/dashpay/platform/pull/6814) — areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6846 fix(platform-wallet): keep disabled keys, token balance networks and catch-up errors across a restart](https://github.com/dashpay/platform/pull/6846) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6850 test(platform-wallet): share the persister test doubles and guard against new copies](https://github.com/dashpay/platform/pull/6850) — areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6851 fix(platform-wallet): record the identity a registration asset lock already created](https://github.com/dashpay/platform/pull/6851) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-changes-requested"></a>
#### Changes Requested (2)
- [dashpay/platform#6851 fix(platform-wallet): record the identity a registration asset lock already created](https://github.com/dashpay/platform/pull/6851) — ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6893 feat(platform-wallet): burn a token from its shielded pool](https://github.com/dashpay/platform/pull/6893) — ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="llbartekll-ci-failing"></a>
#### CI Failing (1)
- [dashpay/platform#6862 feat(platform-wallet): top up an identity from automatically selected addresses](https://github.com/dashpay/platform/pull/6862) — 🔴 CI failing · areas: rs-platform-wallet · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="llbartekll-clean"></a>
#### Clean (4)
- [dashpay/platform#6768 feat(platform-wallet): support an optional BIP-39 passphrase for mnemonic wallets](https://github.com/dashpay/platform/pull/6768) — areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk-ffi · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6814 fix(platform-wallet)!: use the wallet's P2PQKH addresses only from protocol version 16](https://github.com/dashpay/platform/pull/6814) — areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6846 fix(platform-wallet): keep disabled keys, token balance networks and catch-up errors across a restart](https://github.com/dashpay/platform/pull/6846) — areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6850 test(platform-wallet): share the persister test doubles and guard against new copies](https://github.com/dashpay/platform/pull/6850) — areas: rs-platform-wallet, fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="llbartekll-ready-for-review"></a>
#### Ready for Review (10)
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — by @PastaPastaPasta · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6571 fix(platform-wallet)!: pay 144 duffs/byte on credit withdrawals by default](https://github.com/dashpay/platform/pull/6571) — by @HashEngineering · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6670 refactor(dpp): define the key types Platform verifies identity signatures by once, in dpp](https://github.com/dashpay/platform/pull/6670) — by @lklimek · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8aff6a073e0afc01cbc25324d6152e30b453b33d
- [dashpay/platform#6673 refactor(dpp): combine document security levels with one SecurityLevel::strongest](https://github.com/dashpay/platform/pull/6673) — by @lklimek · areas: dpp, rs-platform-wallet, rust-sdk · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6750 feat(platform-wallet): allow pooled drain asset lock proofs without change](https://github.com/dashpay/platform/pull/6750) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6845 feat(platform)!: add a private key exchange system contract at protocol version 16](https://github.com/dashpay/platform/pull/6845) — by @QuantumExplorer · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, js-wasm-sdk, system-contracts, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e530e6c859d8e4a80e87ef6388cee8d13ef28267
- [dashpay/platform#6853 fix(platform-wallet): report a failed withdrawal planning read as not sent](https://github.com/dashpay/platform/pull/6853) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6855 fix(platform-wallet): sign an automatic withdrawal with the planner's nonces](https://github.com/dashpay/platform/pull/6855) — by @PastaPastaPasta · areas: rs-platform-wallet · Policy: ready-to-merge
  - Blocker: All policy requirements are satisfied
- [dashpay/platform#6891 refactor(platform-wallet): share wallet sessions and unify sync and spend lifecycles](https://github.com/dashpay/platform/pull/6891) — by @PastaPastaPasta · areas: rs-platform-wallet, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6905 feat(kotlin-sdk): sign one operation with keys it is adding](https://github.com/dashpay/platform/pull/6905) — by @HashEngineering · areas: kotlin-sdk, sdk-parity · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="ktechmidas"></a>
### @ktechmidas
<a id="ktechmidas-open"></a>
#### Open (5)
- [dashpay/platform#5188 ci: tolerate optional S3 cache export outages on chore/bump-rust-dashcore-secp-033](https://github.com/dashpay/platform/pull/5188) — 1 unresolved (1 bot) · 75 days stale · 🐢 targets chore/bump-rust-dashcore-secp-033 · areas: github
  - Top thread: "🟡 Suggestion: New regression tests are not executed by any CI workflow on this branch**" — 75 days old
- [dashpay/platform#5198 ci: bound default Binaryen optimizer threads in NPM builds](https://github.com/dashpay/platform/pull/5198) — 1 unresolved (1 human) · 5 days stale · 🐢 targets v6.0-dev · areas: github · Policy: waiting-self-review
  - Top thread: "Is the release gonna be way slower? It's a really super slow and we're looking for opportunities to speed this up." — 5 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23b41b477bc038965b686b4a75412b1c21fc6d98
- [dashpay/platform#5186 ci: tolerate optional S3 cache export outages on v5.0-dev](https://github.com/dashpay/platform/pull/5186) — 🔴 CI failing · 🐢 targets v6.0-dev · areas: github · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 843052c2dce26a80065c15b1219bbc8211264161
- [dashpay/platform#5205 fix(release): install verified cargo-binstall binary directly](https://github.com/dashpay/platform/pull/5205) — 🐢 targets v6.0-dev · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8a8ac2c788b5338416e18045001d9115ba3ac80a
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

<a id="ktechmidas-stale"></a>
#### Stale (4)
- [dashpay/platform#5188 ci: tolerate optional S3 cache export outages on chore/bump-rust-dashcore-secp-033](https://github.com/dashpay/platform/pull/5188) — 1 unresolved (1 bot) · 75 days stale · 🐢 targets chore/bump-rust-dashcore-secp-033 · areas: github
  - Top thread: "🟡 Suggestion: New regression tests are not executed by any CI workflow on this branch**" — 75 days old
- [dashpay/platform#5198 ci: bound default Binaryen optimizer threads in NPM builds](https://github.com/dashpay/platform/pull/5198) — 1 unresolved (1 human) · 5 days stale · 🐢 targets v6.0-dev · areas: github · Policy: waiting-self-review
  - Top thread: "Is the release gonna be way slower? It's a really super slow and we're looking for opportunities to speed this up." — 5 days old
  - Blocker: Author must tick the Self-review box or post /self-reviewed 23b41b477bc038965b686b4a75412b1c21fc6d98
- [dashpay/platform#5186 ci: tolerate optional S3 cache export outages on v5.0-dev](https://github.com/dashpay/platform/pull/5186) — 🔴 CI failing · 🐢 targets v6.0-dev · areas: github · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 843052c2dce26a80065c15b1219bbc8211264161
- [dashpay/platform#5205 fix(release): install verified cargo-binstall binary directly](https://github.com/dashpay/platform/pull/5205) — 🐢 targets v6.0-dev · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed 8a8ac2c788b5338416e18045001d9115ba3ac80a

<a id="ktechmidas-ready-for-review"></a>
#### Ready for Review (1)
- [dashpay/platform#6845 feat(platform)!: add a private key exchange system contract at protocol version 16](https://github.com/dashpay/platform/pull/6845) — by @QuantumExplorer · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, js-wasm-sdk, system-contracts, github, claude, fallback · Policy: waiting-self-review
  - Blocker: Author must tick the Self-review box or post /self-reviewed e530e6c859d8e4a80e87ef6388cee8d13ef28267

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

<a id="bfoss765"></a>
### @bfoss765
<a id="bfoss765-open"></a>
#### Open (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 103 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 103 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 103 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 103 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="bfoss765-draft"></a>
#### Draft (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 103 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 103 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 103 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 103 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="thephez"></a>
### @thephez
<a id="thephez-open"></a>
#### Open (1)
- [dashpay/platform#6466 fix(wasm-sdk): allow transferring a document to its owner to clear its price](https://github.com/dashpay/platform/pull/6466) — 🔴 CI failing · 🐢 targets v5.1-dev · areas: rs-drive-abci, js-wasm-sdk · Policy: waiting-build
  - Blocker: The build must pass before a human is asked

<a id="thephez-stale"></a>
#### Stale (1)
- [dashpay/platform#6466 fix(wasm-sdk): allow transferring a document to its owner to clear its price](https://github.com/dashpay/platform/pull/6466) — 🔴 CI failing · 🐢 targets v5.1-dev · areas: rs-drive-abci, js-wasm-sdk · Policy: waiting-build
  - Blocker: The build must pass before a human is asked

## Methodology
Generated nightly by [pr-hygiene](https://github.com/dashpay/stale_prs_are_bad). A thread counts as "unresolved" when it is open, not outdated, has a comment from someone other than the PR author, and the most recent comment is from a reviewer. **Dirty** = at least one such thread. **Unresolved Comments** = at least one such thread. **Changes Requested** = no unresolved threads but a reviewer's most recent review is CHANGES_REQUESTED (still blocking until someone re-approves or dismisses). **Deferred** = carries a configured deferred label (e.g. `postponed`) — visible but not counted toward unresolved-comment counts. **Stale** = targets a non-default branch OR hasn't been touched in the configured threshold (default 120 days, but clean PRs are never reclassified as stale). **Draft** = the PR is still marked draft on GitHub. **CI failing** = no unresolved comments, no changes-requested, but the latest commit's status check is failing. **Clean** = open, not draft, not deferred, not stale, no unresolved comments, no changes-requested, CI green. **Needs action** further requires changes-requested, merge conflict, or that the reviewer commented more recently than the author last pushed. **Ready for human** counts a person's own PRs that the shared review engine marks `ready-for-human` or `ready-to-merge`; each PR bullet shows the engine's state as `Policy:` with its blockers. **Ready for Review** counts clean PRs (authored by someone else) where this person owes a review: the union of the shared policy's routing (owners and reviewers of every area the changed files fall into, or the repository fallback for files no area claims) and GitHub's explicit review requests. The author is never routed to their own PR, and anyone who has already submitted any review is excluded — their job is done. `⚠ ownership unresolved` marks areas whose roster the policy still lists as open. Configurable via [`https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml`](https://github.com/dashpay/stale_prs_are_bad/blob/master/.pr-hygiene.yml)—edit defaults there; ownership lives in `policies/`.
