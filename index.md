---
---
# PR Hygiene Report
*Last updated: 2026-12-07 06:22 UTC · commit 99e71e5*

## Summary
- Open PRs: **222** (22 clean · 7 CI failing · 11 changes requested · 31 unresolved comments · 6 deferred · 65 draft · 80 stale)
- PRs needing author action: **43**
- Total unresolved comments: **323**
- dashpay/platform: **133** open (12 clean · 6 CI failing · 5 changes requested · 15 unresolved comments · 5 deferred · 32 draft · 58 stale) · engine: 60 draft · 4 ready-for-human · 16 waiting-author · 3 waiting-bots · 3 waiting-build · 21 waiting-self-review · 26 no verdict
- dashpay/rust-dashcore: **48** open (9 clean · 1 CI failing · 6 changes requested · 4 unresolved comments · 0 deferred · 24 draft · 4 stale) · engine: 24 draft · 5 ready-for-human · 2 too-many-open-prs · 4 waiting-author · 9 waiting-self-review · 4 no verdict
- dashpay/tenderdash: **15** open (1 clean · 0 CI failing · 0 changes requested · 3 unresolved comments · 0 deferred · 6 draft · 5 stale) · engine: 10 draft · 2 waiting-author · 2 waiting-self-review · 1 no verdict
- dashpay/grovedb: **7** open (0 clean · 0 CI failing · 0 changes requested · 0 unresolved comments · 0 deferred · 2 draft · 5 stale) · engine: 2 draft · 5 no verdict
- dashpay/dash-evo-tool: **19** open (0 clean · 0 CI failing · 0 changes requested · 9 unresolved comments · 1 deferred · 1 draft · 8 stale) · engine: 4 draft · 1 ready-for-human · 7 waiting-author · 1 waiting-self-review · 6 no verdict

## Scoreboard
_Sort: unresolved-comments desc → needs-action desc → ready-for-review desc. Click any number to jump to the specific PRs it covers._

| Author | Open | Clean | CI failing | Unresolved Comments | Changes Requested | Deferred | Draft | Stale | Needs action | Ready for human | Total Unresolved Comments | Ready for Review | Δ |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| [@Claudius-Maginificent](#claudius-maginificent) | [46](#claudius-maginificent-open) | — | — | [9](#claudius-maginificent-unresolved-comments) | [1](#claudius-maginificent-changes-requested) | [5](#claudius-maginificent-deferred) | [8](#claudius-maginificent-draft) | [23](#claudius-maginificent-stale) | [10](#claudius-maginificent-needs-action) | [2](#claudius-maginificent-ready-for-human) | [91](#claudius-maginificent-unresolved-comments) | — | ↑ 6 |
| [@lklimek](#lklimek) | [24](#lklimek-open) | — | — | [5](#lklimek-unresolved-comments) | [2](#lklimek-changes-requested) | [1](#lklimek-deferred) | [7](#lklimek-draft) | [9](#lklimek-stale) | [7](#lklimek-needs-action) | — | [40](#lklimek-unresolved-comments) | [3](#lklimek-ready-for-review) | ↑ 2 |
| [@QuantumExplorer](#quantumexplorer) | [39](#quantumexplorer-open) | [12](#quantumexplorer-clean) | [4](#quantumexplorer-ci-failing) | [4](#quantumexplorer-unresolved-comments) | [2](#quantumexplorer-changes-requested) | — | — | [17](#quantumexplorer-stale) | [6](#quantumexplorer-needs-action) | — | [65](#quantumexplorer-unresolved-comments) | [7](#quantumexplorer-ready-for-review) | — |
| [@HashEngineering](#hashengineering) | [5](#hashengineering-open) | — | — | [4](#hashengineering-unresolved-comments) | — | — | — | [1](#hashengineering-stale) | [4](#hashengineering-needs-action) | [1](#hashengineering-ready-for-human) | [18](#hashengineering-unresolved-comments) | [2](#hashengineering-ready-for-review) | ↑ 1 |
| [@ZocoLini](#zocolini) | [11](#zocolini-open) | [3](#zocolini-clean) | — | [2](#zocolini-unresolved-comments) | [3](#zocolini-changes-requested) | — | [3](#zocolini-draft) | — | [5](#zocolini-needs-action) | [1](#zocolini-ready-for-human) | [6](#zocolini-unresolved-comments) | [5](#zocolini-ready-for-review) | ↑ 1 |
| [@xdustinface](#xdustinface) | [19](#xdustinface-open) | [2](#xdustinface-clean) | — | [2](#xdustinface-unresolved-comments) | [1](#xdustinface-changes-requested) | — | [11](#xdustinface-draft) | [3](#xdustinface-stale) | [3](#xdustinface-needs-action) | [1](#xdustinface-ready-for-human) | [3](#xdustinface-unresolved-comments) | [7](#xdustinface-ready-for-review) | ↑ 2 |
| [@shumkov](#shumkov) | [7](#shumkov-open) | [2](#shumkov-clean) | — | [1](#shumkov-unresolved-comments) | [1](#shumkov-changes-requested) | — | [2](#shumkov-draft) | [1](#shumkov-stale) | [3](#shumkov-needs-action) | — | [8](#shumkov-unresolved-comments) | [11](#shumkov-ready-for-review) | ↑ 1 |
| [@romchornyi](#romchornyi) | [18](#romchornyi-open) | [2](#romchornyi-clean) | [1](#romchornyi-ci-failing) | [1](#romchornyi-unresolved-comments) | — | — | [7](#romchornyi-draft) | [7](#romchornyi-stale) | [2](#romchornyi-needs-action) | [3](#romchornyi-ready-for-human) | [53](#romchornyi-unresolved-comments) | [2](#romchornyi-ready-for-review) | ↑ 2 |
| [@ktechmidas](#ktechmidas) | [6](#ktechmidas-open) | — | — | [1](#ktechmidas-unresolved-comments) | [1](#ktechmidas-changes-requested) | — | — | [4](#ktechmidas-stale) | [1](#ktechmidas-needs-action) | — | [2](#ktechmidas-unresolved-comments) | [3](#ktechmidas-ready-for-review) | ↓ 1 |
| [@thepastaclaw](#thepastaclaw) | [1](#thepastaclaw-open) | — | — | [1](#thepastaclaw-unresolved-comments) | — | — | — | — | [1](#thepastaclaw-needs-action) | — | [5](#thepastaclaw-unresolved-comments) | — | — |
| [@PastaPastaPasta](#pastapastapasta) | [39](#pastapastapasta-open) | [1](#pastapastapasta-clean) | — | [1](#pastapastapasta-unresolved-comments) | — | — | [25](#pastapastapasta-draft) | [12](#pastapastapasta-stale) | — | [2](#pastapastapasta-ready-for-human) | [25](#pastapastapasta-unresolved-comments) | — | — |
| [@DCG-Claude](#dcg-claude) | [3](#dcg-claude-open) | — | [1](#dcg-claude-ci-failing) | — | — | — | — | [2](#dcg-claude-stale) | [1](#dcg-claude-needs-action) | — | — | — | ↑ 1 |
| [@llbartekll](#llbartekll) | [1](#llbartekll-open) | — | [1](#llbartekll-ci-failing) | — | — | — | — | — | — | — | — | [2](#llbartekll-ready-for-review) | ↓ 1 |
| [@bfoss765](#bfoss765) | [2](#bfoss765-open) | — | — | — | — | — | [2](#bfoss765-draft) | — | — | — | [7](#bfoss765-unresolved-comments) | — | ↓ 2 |
| [@thephez](#thephez) | [1](#thephez-open) | — | — | — | — | — | — | [1](#thephez-stale) | — | — | — | — | — |

## Per-author detail

<a id="claudius-maginificent"></a>
### @Claudius-Maginificent
<a id="claudius-maginificent-open"></a>
#### Open (46)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 16 days stale · ✋ changes requested · 📝 draft · 🐢 targets feat/app-design-system · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 16 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 10 unresolved (10 bot) · 18 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Use the semibold button font for both layout and rendering**" — 18 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1651 ci(docker): build release images before publication and promote by digest](https://github.com/dashpay/tenderdash/pull/1651) — 5 unresolved (5 bot) · 11 days stale · ✋ changes requested · 📝 draft · areas: github, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: SHA or branch staging can succeed even when its image cannot be promoted**" — 11 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 8 unresolved (2 CodeRabbit, 6 bot) · 3 days stale · ⚠ merge conflict · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1179 fix(tokens): retain the creator when opening a registered contract](https://github.com/dashpay/dash-evo-tool/pull/1179) — 4 unresolved (4 bot) · 16 days stale · ✋ changes requested · 📝 draft · 🐢 targets fix/token-json-export · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Assert that the preview displays fetched contract details**" — 16 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6346 fix(sdk): reject duplicate identity top-ups and retry chain-lock height lag](https://github.com/dashpay/platform/pull/6346) — 6 unresolved (6 bot) · 4 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A malformed consensus-error header disappears from the recorded response**" — 4 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1216 feat(identity): Tokens tab in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1216) — 4 unresolved (4 bot) · 8 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/token-balance-refresh · areas: fallback
  - Top thread: "🔴 Blocking: An identity added during another screen's refresh is marked fresh without being read**" — 8 days old
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — 4 unresolved (4 bot) · 6 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Top thread: "🟡 Suggestion: The insert helper documents path parity that native key-wallet generation does not provide**" — 6 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 2 unresolved (2 human) · 4 days stale · ⚠ merge conflict · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "Major: code 67 freezes the note ledger for every wallet until the host rebuilds**" — 4 days old
  - Blocker: Author response is required after the latest human objection
- [dashpay/dash-evo-tool#1108 feat(documents): recognise indexOnly document types and delete their entries by values](https://github.com/dashpay/dash-evo-tool/pull/1108) — 2 unresolved (2 bot) · 44 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`7add508e\`; see the replies below." — 44 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1641 fix(rpc): release upstream subscriptions orphaned by a resubscribe](https://github.com/dashpay/tenderdash/pull/1641) — 3 unresolved (3 bot) · 11 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The replacement-first test can see the resend arrive first**" — 11 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6295 fix(platform-wallet)!: discover identities whose master key is ECDSA_HASH160](https://github.com/dashpay/platform/pull/6295) — 6 unresolved (6 bot) · 2 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Top thread: "🟡 Suggestion: A timeout while confirming an identity is reported as invalid identity data**" — 2 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 5 unresolved (5 bot) · 2 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🟡 Suggestion: The lookup tests cannot detect a reversed owner identity lookup**" — 2 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 2 unresolved (2 bot) · 18 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 18 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5645 fix(platform-wallet)!: check identity creation keys and funding in the Rust core](https://github.com/dashpay/platform/pull/5645) — 3 unresolved (1 human, 2 bot) · 5 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk · Policy: waiting-author
  - Top thread: "Major: requiring AUTHENTICATION keys at CRITICAL and HIGH refuses the custom key sets Dash Evo Tool's Advanced mode buil…" — 5 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1642 fix(rpc): keep the event loop running during an error-triggered resubscribe](https://github.com/dashpay/tenderdash/pull/1642) — 2 unresolved (2 bot) · 11 days stale · 📝 draft · 🐢 targets fix/ws-resubscribe-orphan · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: The error-and-drop test passes even if event delivery never resumes after reconnect**" — 11 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1215 feat(tokens): refresh token balances on request](https://github.com/dashpay/dash-evo-tool/pull/1215) — 3 unresolved (2 CodeRabbit, 1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — 2 unresolved (2 bot) · 8 days stale · 📝 draft · 🐢 targets feat/identity-hub-tokens-tab · areas: fallback
  - Top thread: "🟡 Suggestion: An out-of-range claim timestamp renders as \`Claimed on .\`**" — 8 days old
- [dashpay/platform#5647 feat: expose the Rust identity key layout to FFI, Swift and Kotlin hosts](https://github.com/dashpay/platform/pull/5647) — 1 unresolved (1 bot) · 14 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "🟡 Suggestion: Kotlin reports a failed protocol-version lookup as non-retryable**" — 14 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 13 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 13 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1279 fix(masternodes): refresh contests on arrival](https://github.com/dashpay/dash-evo-tool/pull/1279) — 2 unresolved (2 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: A brief Votes visit can consume a deferred Nodes refresh during cooldown**" — 2 days old
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#5588 feat(platform-wallet)!: expose protocol-14-aware signing-key selection](https://github.com/dashpay/platform/pull/5588) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: Minting at an unknown token position reports that the mint may have been sent**" — 3 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/dash-evo-tool#1219 fix(tokens): re-importing a dismissed token restores its tracking](https://github.com/dashpay/dash-evo-tool/pull/1219) — 📝 draft · 🐢 targets feat/identity-hub-tokens-tab · areas: fallback
- [dashpay/dash-evo-tool#1272 fix(wallet): make Clear Database find what to delete from durable records](https://github.com/dashpay/dash-evo-tool/pull/1272) — 📝 draft · ⏸ deferred · ⚠ routing unavailable: no changed-file evidence · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1314 fix(tokens): preserve exact amounts and explain unreachable voting thresholds](https://github.com/dashpay/dash-evo-tool/pull/1314) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#3549 test(platform-wallet): e2e framework + full test suite — triage pins, Found-*/PA-* guards, fail-closed persist, Stage-2 merge](https://github.com/dashpay/platform/pull/3549) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5384 fix(platform-wallet)!: persist chain truncations so a stored wallet follows a reorg](https://github.com/dashpay/platform/pull/5384) — ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5417 fix(platform-wallet): own per-wallet transaction accounting in Rust for SwiftData](https://github.com/dashpay/platform/pull/5417) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5546 fix(platform-wallet): support HASH160 DashPay contact signing keys](https://github.com/dashpay/platform/pull/5546) — ⚠ merge conflict · 📝 draft · 🐢 targets feat/platform-wallet-public-signing-key-selection · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5644 fix!: follow DIP-11 key rules when disabling keys and reading contact requests](https://github.com/dashpay/platform/pull/5644) — 📝 draft · ⏸ deferred · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 📝 draft · 🐢 targets fix/platform-wallet-contact-info-hash160 · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5707 fix(sdk): recover the nonce cache when unconfirmed nonces leave the accepted window](https://github.com/dashpay/platform/pull/5707) — ✋ changes requested · 🔴 CI failing · areas: rust-sdk, fallback · Policy: waiting-author
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5782 fix(wallet-storage): restore Platform and Core from one wallet snapshot](https://github.com/dashpay/platform/pull/5782) — 📝 draft · 🐢 targets fix/persist-drain-conflict-outcomes · areas: wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5783 fix(wallet-storage): reconcile historical AssetUnlock identities](https://github.com/dashpay/platform/pull/5783) — 📝 draft · 🐢 targets fix/funding-issuance-floor-across-reload · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5787 fix(platform-wallet): classify asset locks funding foreign credits as outgoing](https://github.com/dashpay/platform/pull/5787) — 📝 draft · 🐢 targets fix/sqlite-platform-address-snapshot · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5961 fix(platform-wallet): don't pick a limited key to sign a data contract create or update](https://github.com/dashpay/platform/pull/5961) — ⚠ merge conflict · 📝 draft · 🐢 targets refactor/document-create-bounds-in-dpp · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: draft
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
- [dashpay/tenderdash#1662 fix(consensus): treat malformed ProcessProposal responses as terminal, not as call failures](https://github.com/dashpay/tenderdash/pull/1662) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-needs-action"></a>
#### Needs action (10)
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 10 unresolved (10 bot) · 18 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Use the semibold button font for both layout and rendering**" — 18 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 8 unresolved (2 CodeRabbit, 6 bot) · 3 days stale · ⚠ merge conflict · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 2 unresolved (2 human) · 4 days stale · ⚠ merge conflict · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "Major: code 67 freezes the note ledger for every wallet until the host rebuilds**" — 4 days old
  - Blocker: Author response is required after the latest human objection
- [dashpay/dash-evo-tool#1108 feat(documents): recognise indexOnly document types and delete their entries by values](https://github.com/dashpay/dash-evo-tool/pull/1108) — 2 unresolved (2 bot) · 44 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`7add508e\`; see the replies below." — 44 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1641 fix(rpc): release upstream subscriptions orphaned by a resubscribe](https://github.com/dashpay/tenderdash/pull/1641) — 3 unresolved (3 bot) · 11 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The replacement-first test can see the resend arrive first**" — 11 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5645 fix(platform-wallet)!: check identity creation keys and funding in the Rust core](https://github.com/dashpay/platform/pull/5645) — 3 unresolved (1 human, 2 bot) · 5 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk · Policy: waiting-author
  - Top thread: "Major: requiring AUTHENTICATION keys at CRITICAL and HIGH refuses the custom key sets Dash Evo Tool's Advanced mode buil…" — 5 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1215 feat(tokens): refresh token balances on request](https://github.com/dashpay/dash-evo-tool/pull/1215) — 3 unresolved (2 CodeRabbit, 1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1279 fix(masternodes): refresh contests on arrival](https://github.com/dashpay/dash-evo-tool/pull/1279) — 2 unresolved (2 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: A brief Votes visit can consume a deferred Nodes refresh during cooldown**" — 2 days old
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#5588 feat(platform-wallet)!: expose protocol-14-aware signing-key selection](https://github.com/dashpay/platform/pull/5588) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: Minting at an unknown token position reports that the mint may have been sent**" — 3 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#5707 fix(sdk): recover the nonce cache when unconfirmed nonces leave the accepted window](https://github.com/dashpay/platform/pull/5707) — ✋ changes requested · 🔴 CI failing · areas: rust-sdk, fallback · Policy: waiting-author
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="claudius-maginificent-ready-for-human"></a>
#### Ready for human (2)
- [dashpay/dash-evo-tool#1279 fix(masternodes): refresh contests on arrival](https://github.com/dashpay/dash-evo-tool/pull/1279) — 2 unresolved (2 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: A brief Votes visit can consume a deferred Nodes refresh during cooldown**" — 2 days old
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#5588 feat(platform-wallet)!: expose protocol-14-aware signing-key selection](https://github.com/dashpay/platform/pull/5588) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: Minting at an unknown token position reports that the mint may have been sent**" — 3 days old
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-unresolved-comments"></a>
#### Unresolved Comments (9)
- [dashpay/dash-evo-tool#1177 feat(ui): align app-wide styles with the token proposal](https://github.com/dashpay/dash-evo-tool/pull/1177) — 10 unresolved (10 bot) · 18 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🔴 Blocking: Use the semibold button font for both layout and rendering**" — 18 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1197 fix(send): offer a private-balance Max the network accepts](https://github.com/dashpay/dash-evo-tool/pull/1197) — 8 unresolved (2 CodeRabbit, 6 bot) · 3 days stale · ⚠ merge conflict · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5565 feat(platform-wallet)!: detect inconsistent shielded commitment trees and add explicit rebuild](https://github.com/dashpay/platform/pull/5565) — 2 unresolved (2 human) · 4 days stale · ⚠ merge conflict · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "Major: code 67 freezes the note ledger for every wallet until the host rebuilds**" — 4 days old
  - Blocker: Author response is required after the latest human objection
- [dashpay/dash-evo-tool#1108 feat(documents): recognise indexOnly document types and delete their entries by values](https://github.com/dashpay/dash-evo-tool/pull/1108) — 2 unresolved (2 bot) · 44 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`7add508e\`; see the replies below." — 44 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1641 fix(rpc): release upstream subscriptions orphaned by a resubscribe](https://github.com/dashpay/tenderdash/pull/1641) — 3 unresolved (3 bot) · 11 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The replacement-first test can see the resend arrive first**" — 11 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5645 fix(platform-wallet)!: check identity creation keys and funding in the Rust core](https://github.com/dashpay/platform/pull/5645) — 3 unresolved (1 human, 2 bot) · 5 days stale · ⚠ merge conflict · 🔴 CI failing · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk · Policy: waiting-author
  - Top thread: "Major: requiring AUTHENTICATION keys at CRITICAL and HIGH refuses the custom key sets Dash Evo Tool's Advanced mode buil…" — 5 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1215 feat(tokens): refresh token balances on request](https://github.com/dashpay/dash-evo-tool/pull/1215) — 3 unresolved (2 CodeRabbit, 1 bot) · 4 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 4 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1279 fix(masternodes): refresh contests on arrival](https://github.com/dashpay/dash-evo-tool/pull/1279) — 2 unresolved (2 bot) · 2 days stale · areas: fallback · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: A brief Votes visit can consume a deferred Nodes refresh during cooldown**" — 2 days old
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#5588 feat(platform-wallet)!: expose protocol-14-aware signing-key selection](https://github.com/dashpay/platform/pull/5588) — 1 unresolved (1 bot) · 3 days stale · ⚠ merge conflict · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: Minting at an unknown token position reports that the mint may have been sent**" — 3 days old
  - Blocker: Human approval or objection resolution is required

<a id="claudius-maginificent-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#5707 fix(sdk): recover the nonce cache when unconfirmed nonces leave the accepted window](https://github.com/dashpay/platform/pull/5707) — ✋ changes requested · 🔴 CI failing · areas: rust-sdk, fallback · Policy: waiting-author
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
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5417 fix(platform-wallet): own per-wallet transaction accounting in Rust for SwiftData](https://github.com/dashpay/platform/pull/5417) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5644 fix!: follow DIP-11 key rules when disabling keys and reading contact requests](https://github.com/dashpay/platform/pull/5644) — 📝 draft · ⏸ deferred · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, rust-sdk, rust-sdk-ffi, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-draft"></a>
#### Draft (8)
- [dashpay/tenderdash#1651 ci(docker): build release images before publication and promote by digest](https://github.com/dashpay/tenderdash/pull/1651) — 5 unresolved (5 bot) · 11 days stale · ✋ changes requested · 📝 draft · areas: github, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: SHA or branch staging can succeed even when its image cannot be promoted**" — 11 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6346 fix(sdk): reject duplicate identity top-ups and retry chain-lock height lag](https://github.com/dashpay/platform/pull/6346) — 6 unresolved (6 bot) · 4 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: A malformed consensus-error header disappears from the recorded response**" — 4 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6037 refactor(platform-wallet): one owner for platform-node pool entries](https://github.com/dashpay/platform/pull/6037) — 4 unresolved (4 bot) · 6 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Top thread: "🟡 Suggestion: The insert helper documents path parity that native key-wallet generation does not provide**" — 6 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6295 fix(platform-wallet)!: discover identities whose master key is ECDSA_HASH160](https://github.com/dashpay/platform/pull/6295) — 6 unresolved (6 bot) · 2 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Top thread: "🟡 Suggestion: A timeout while confirming an identity is reported as invalid identity data**" — 2 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6026 feat(platform-wallet): fetch the key references of any masternode](https://github.com/dashpay/platform/pull/6026) — 5 unresolved (5 bot) · 2 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Top thread: "🟡 Suggestion: The lookup tests cannot detect a reversed owner identity lookup**" — 2 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1314 fix(tokens): preserve exact amounts and explain unreachable voting thresholds](https://github.com/dashpay/dash-evo-tool/pull/1314) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1662 fix(consensus): treat malformed ProcessProposal responses as terminal, not as call failures](https://github.com/dashpay/tenderdash/pull/1662) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1673 docs(spec): draft segregated witness for transactions](https://github.com/dashpay/tenderdash/pull/1673) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="claudius-maginificent-stale"></a>
#### Stale (23)
- [dashpay/dash-evo-tool#1178 fix(tokens): keep JSON export responsive when the file chooser stalls](https://github.com/dashpay/dash-evo-tool/pull/1178) — 15 unresolved (7 CodeRabbit, 8 bot) · 16 days stale · ✋ changes requested · 📝 draft · 🐢 targets feat/app-design-system · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Exercise a publication failure after staging succeeds**" — 16 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1179 fix(tokens): retain the creator when opening a registered contract](https://github.com/dashpay/dash-evo-tool/pull/1179) — 4 unresolved (4 bot) · 16 days stale · ✋ changes requested · 📝 draft · 🐢 targets fix/token-json-export · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Assert that the preview displays fetched contract details**" — 16 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1216 feat(identity): Tokens tab in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1216) — 4 unresolved (4 bot) · 8 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/token-balance-refresh · areas: fallback
  - Top thread: "🔴 Blocking: An identity added during another screen's refresh is marked fresh without being read**" — 8 days old
- [dashpay/platform#5981 refactor(platform-wallet-storage): drop the unreachable rehydration gap-refill guard](https://github.com/dashpay/platform/pull/5981) — 2 unresolved (2 bot) · 18 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets refactor/platform-node-pool-single-owner · areas: wallet-storage · Policy: draft
  - Top thread: "🔴 Blocking: Preserve script-based ownership after a failed refill**" — 18 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1642 fix(rpc): keep the event loop running during an error-triggered resubscribe](https://github.com/dashpay/tenderdash/pull/1642) — 2 unresolved (2 bot) · 11 days stale · 📝 draft · 🐢 targets fix/ws-resubscribe-orphan · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: The error-and-drop test passes even if event delivery never resumes after reconnect**" — 11 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1217 feat(identity): token detail page in the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1217) — 2 unresolved (2 bot) · 8 days stale · 📝 draft · 🐢 targets feat/identity-hub-tokens-tab · areas: fallback
  - Top thread: "🟡 Suggestion: An out-of-range claim timestamp renders as \`Claimed on .\`**" — 8 days old
- [dashpay/platform#5647 feat: expose the Rust identity key layout to FFI, Swift and Kotlin hosts](https://github.com/dashpay/platform/pull/5647) — 1 unresolved (1 bot) · 14 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "🟡 Suggestion: Kotlin reports a failed protocol-version lookup as non-retryable**" — 14 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5661 feat: decide which identity keys may be disabled in the wallet, not in the mobile apps](https://github.com/dashpay/platform/pull/5661) — 1 unresolved (1 bot) · 13 days stale · 📝 draft · 🐢 targets fix/platform-wallet-dip11-key-rules · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "🟡 Suggestion: The last-TRANSFER test passes even if submission checks the pre-refresh key set**" — 13 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1192 feat(identity): claim token rewards from the identity hub](https://github.com/dashpay/dash-evo-tool/pull/1192) — 📝 draft · 🐢 targets feat/identity-hub-tokens · areas: fallback
- [dashpay/dash-evo-tool#1195 fix(dashpay): recover contact requests this device could not record](https://github.com/dashpay/dash-evo-tool/pull/1195) — 📝 draft · 🐢 targets fix/dashpay-contact-info-keys · areas: fallback
- [dashpay/dash-evo-tool#1218 feat(identity): tokens card on the identity Home tab](https://github.com/dashpay/dash-evo-tool/pull/1218) — 📝 draft · 🐢 targets feat/identity-hub-token-details · areas: fallback
- [dashpay/dash-evo-tool#1219 fix(tokens): re-importing a dismissed token restores its tracking](https://github.com/dashpay/dash-evo-tool/pull/1219) — 📝 draft · 🐢 targets feat/identity-hub-tokens-tab · areas: fallback
- [dashpay/platform#5546 fix(platform-wallet): support HASH160 DashPay contact signing keys](https://github.com/dashpay/platform/pull/5546) — ⚠ merge conflict · 📝 draft · 🐢 targets feat/platform-wallet-public-signing-key-selection · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5660 refactor(dpp): own the contract-bounds verdict for a document create](https://github.com/dashpay/platform/pull/5660) — 📝 draft · 🐢 targets fix/platform-wallet-contact-info-hash160 · areas: rs-drive-abci, dpp, rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5782 fix(wallet-storage): restore Platform and Core from one wallet snapshot](https://github.com/dashpay/platform/pull/5782) — 📝 draft · 🐢 targets fix/persist-drain-conflict-outcomes · areas: wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5783 fix(wallet-storage): reconcile historical AssetUnlock identities](https://github.com/dashpay/platform/pull/5783) — 📝 draft · 🐢 targets fix/funding-issuance-floor-across-reload · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5787 fix(platform-wallet): classify asset locks funding foreign credits as outgoing](https://github.com/dashpay/platform/pull/5787) — 📝 draft · 🐢 targets fix/sqlite-platform-address-snapshot · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5961 fix(platform-wallet): don't pick a limited key to sign a data contract create or update](https://github.com/dashpay/platform/pull/5961) — ⚠ merge conflict · 📝 draft · 🐢 targets refactor/document-create-bounds-in-dpp · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, fallback · Policy: draft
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

<a id="lklimek"></a>
### @lklimek
<a id="lklimek-open"></a>
#### Open (24)
- [dashpay/platform#6479 fix(wallet-storage): restore wallets after contact key rotation and validate BIP44 reservations](https://github.com/dashpay/platform/pull/6479) — 8 unresolved (8 bot) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: wallet-storage · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Withheld-output diagnostics name only one contact when stale pools share a script**" — 4 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5528 fix(platform-wallet): retain asset-lock recovery metadata through funding conflicts](https://github.com/dashpay/platform/pull/5528) — 3 unresolved (3 bot) · 46 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Retain diagnostics for malformed FFI operation snapshots**" — 46 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1308 fix: keep token registration and identity search feedback current](https://github.com/dashpay/dash-evo-tool/pull/1308) — 8 unresolved (2 CodeRabbit, 6 bot) · 3 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/tenderdash#1593 feat(consensus)!: specify full consensus parameter commitment and remove app version parameter](https://github.com/dashpay/tenderdash/pull/1593) — 4 unresolved (4 bot) · 11 days stale · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Dashmate shows the startup protocol version after an in-place upgrade**" — 11 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 4 unresolved (4 bot) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`a422fe6c\`; see the replies below." — 4 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — 3 unresolved (1 CodeRabbit, 2 bot) · 4 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 4 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6469 fix(platform-wallet): count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 3 unresolved (3 bot) · 4 days stale · 🔴 CI failing · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-build
  - Top thread: "🟡 Suggestion: The raw task tracker lets new read paths bypass shutdown admission**" — 4 days old
  - Blocker: The build must pass before a human is asked
- [dashpay/tenderdash#1663 ci: route test parts by a per-slot runner list with hosted fallback](https://github.com/dashpay/tenderdash/pull/1663) — 2 unresolved (2 bot) · 8 days stale · 📝 draft · areas: github · Policy: draft
  - Top thread: "🟡 Suggestion: The deferred multi-runner allocation remains an untracked TODO**" — 8 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6481 fix(platform-wallet): report a note beyond the rebuilt tree as retryable while a scan is pending](https://github.com/dashpay/platform/pull/6481) — 3 unresolved (3 bot) · 2 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet
  - Top thread: "🟡 Suggestion: The FFI reference says a retained note outside the rebuilt tree cannot return code 88**" — 2 days old
- [dashpay/tenderdash#1655 chore(e2e): remove the unused ci network](https://github.com/dashpay/tenderdash/pull/1655) — 1 unresolved (1 bot) · 10 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets fix/consensus-single-validator-proposer · areas: fallback · Policy: draft
  - Top thread: "🔴 Blocking: The documented manual E2E command cannot find the Dash Core manifest**" — 10 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/dash-evo-tool#1306 fix(ci): derive release GUI QA scenarios from source changes](https://github.com/dashpay/dash-evo-tool/pull/1306) — 1 unresolved (1 bot) · 2 days stale · areas: github, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The downloaded QA report cannot resolve approved chunk references to source ranges**" — 2 days old
  - Blocker: Author must post /self-reviewed 5f2a47dc24b3db96b5d0756d1f0326818f3670d0
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#5220 fix(platform-wallet)!: replay recorded transaction history on load for every persister](https://github.com/dashpay/platform/pull/5220) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6102 fix(platform-wallet): keep invitation issuance floor across reloads](https://github.com/dashpay/platform/pull/6102) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets chore/storage-drop-unreachable-refill-guard · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6482 test(platform-wallet): cover restored spend write-back through the bind path](https://github.com/dashpay/platform/pull/6482) — 📝 draft · 🐢 targets fix/shielded-retryable-witness-after-rebuild · areas: rs-platform-wallet
- [dashpay/rust-dashcore#1416 feat(key-wallet): verify owner authorization of a pending spend](https://github.com/dashpay/rust-dashcore/pull/1416) — ✋ changes requested · areas: key-wallet, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 116fa9adf6397ac7d27d8713714c98250a56891e
  - Blocker: Proceeded without coderabbitai: no review within the configured window
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1465 feat(key-wallet): find a provider key by its hash](https://github.com/dashpay/rust-dashcore/pull/1465) — 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1466 feat(dash-spv): read the masternode list only while it is current](https://github.com/dashpay/rust-dashcore/pull/1466) — 📝 draft · 🐢 targets feat/provider-key-lookup-by-hash · areas: dash-spv
- [dashpay/rust-dashcore#1499 feat(dash-spv)!: add \`InstantLock\` verification API](https://github.com/dashpay/rust-dashcore/pull/1499) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1654 fix(consensus): select a proposer after rotating to a single validator](https://github.com/dashpay/tenderdash/pull/1654) — 📝 draft · 🐢 targets fix/ws-error-resubscribe-hang · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1671 fix(p2p): bound total receive-path buffer memory with a shared byte budget](https://github.com/dashpay/tenderdash/pull/1671) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1672 fix(p2p): bound inbound channel queue memory by bytes](https://github.com/dashpay/tenderdash/pull/1672) — 📝 draft · 🐢 targets fix/p2p-recv-byte-budget · areas: fallback

<a id="lklimek-needs-action"></a>
#### Needs action (7)
- [dashpay/platform#6479 fix(wallet-storage): restore wallets after contact key rotation and validate BIP44 reservations](https://github.com/dashpay/platform/pull/6479) — 8 unresolved (8 bot) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: wallet-storage · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Withheld-output diagnostics name only one contact when stale pools share a script**" — 4 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1308 fix: keep token registration and identity search feedback current](https://github.com/dashpay/dash-evo-tool/pull/1308) — 8 unresolved (2 CodeRabbit, 6 bot) · 3 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 4 unresolved (4 bot) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`a422fe6c\`; see the replies below." — 4 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — 3 unresolved (1 CodeRabbit, 2 bot) · 4 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 4 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1306 fix(ci): derive release GUI QA scenarios from source changes](https://github.com/dashpay/dash-evo-tool/pull/1306) — 1 unresolved (1 bot) · 2 days stale · areas: github, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The downloaded QA report cannot resolve approved chunk references to source ranges**" — 2 days old
  - Blocker: Author must post /self-reviewed 5f2a47dc24b3db96b5d0756d1f0326818f3670d0
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/rust-dashcore#1416 feat(key-wallet): verify owner authorization of a pending spend](https://github.com/dashpay/rust-dashcore/pull/1416) — ✋ changes requested · areas: key-wallet, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 116fa9adf6397ac7d27d8713714c98250a56891e
  - Blocker: Proceeded without coderabbitai: no review within the configured window

<a id="lklimek-unresolved-comments"></a>
#### Unresolved Comments (5)
- [dashpay/platform#6479 fix(wallet-storage): restore wallets after contact key rotation and validate BIP44 reservations](https://github.com/dashpay/platform/pull/6479) — 8 unresolved (8 bot) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: wallet-storage · Policy: waiting-author
  - Top thread: "🟡 Suggestion: Withheld-output diagnostics name only one contact when stale pools share a script**" — 4 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1308 fix: keep token registration and identity search feedback current](https://github.com/dashpay/dash-evo-tool/pull/1308) — 8 unresolved (2 CodeRabbit, 6 bot) · 3 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1254 fix(dpns): hold the balance Platform reserves before it admits a name](https://github.com/dashpay/dash-evo-tool/pull/1254) — 4 unresolved (4 bot) · 4 days stale · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`a422fe6c\`; see the replies below." — 4 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/dash-evo-tool#1307 feat(ci): exercise release GUI flows with funded Testnet fixtures](https://github.com/dashpay/dash-evo-tool/pull/1307) — 3 unresolved (1 CodeRabbit, 2 bot) · 4 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/major-16.svg" width="…" — 4 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/dash-evo-tool#1306 fix(ci): derive release GUI QA scenarios from source changes](https://github.com/dashpay/dash-evo-tool/pull/1306) — 1 unresolved (1 bot) · 2 days stale · areas: github, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The downloaded QA report cannot resolve approved chunk references to source ranges**" — 2 days old
  - Blocker: Author must post /self-reviewed 5f2a47dc24b3db96b5d0756d1f0326818f3670d0
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="lklimek-changes-requested"></a>
#### Changes Requested (2)
- [dashpay/platform#6386 feat(platform-wallet)!: cancel pending asset-lock finality waits](https://github.com/dashpay/platform/pull/6386) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
- [dashpay/rust-dashcore#1416 feat(key-wallet): verify owner authorization of a pending spend](https://github.com/dashpay/rust-dashcore/pull/1416) — ✋ changes requested · areas: key-wallet, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 116fa9adf6397ac7d27d8713714c98250a56891e
  - Blocker: Proceeded without coderabbitai: no review within the configured window

<a id="lklimek-deferred"></a>
#### Deferred (1)
- [dashpay/platform#5220 fix(platform-wallet)!: replay recorded transaction history on load for every persister](https://github.com/dashpay/platform/pull/5220) — 📝 draft · ⏸ deferred · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-draft"></a>
#### Draft (7)
- [dashpay/platform#5528 fix(platform-wallet): retain asset-lock recovery metadata through funding conflicts](https://github.com/dashpay/platform/pull/5528) — 3 unresolved (3 bot) · 46 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Retain diagnostics for malformed FFI operation snapshots**" — 46 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1593 feat(consensus)!: specify full consensus parameter commitment and remove app version parameter](https://github.com/dashpay/tenderdash/pull/1593) — 4 unresolved (4 bot) · 11 days stale · 📝 draft · areas: fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Dashmate shows the startup protocol version after an in-place upgrade**" — 11 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1663 ci: route test parts by a per-slot runner list with hosted fallback](https://github.com/dashpay/tenderdash/pull/1663) — 2 unresolved (2 bot) · 8 days stale · 📝 draft · areas: github · Policy: draft
  - Top thread: "🟡 Suggestion: The deferred multi-runner allocation remains an untracked TODO**" — 8 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1448 fix(dash-spv): keep \`QRInfo\` catch-up across cycles](https://github.com/dashpay/rust-dashcore/pull/1448) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1465 feat(key-wallet): find a provider key by its hash](https://github.com/dashpay/rust-dashcore/pull/1465) — 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1499 feat(dash-spv)!: add \`InstantLock\` verification API](https://github.com/dashpay/rust-dashcore/pull/1499) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1671 fix(p2p): bound total receive-path buffer memory with a shared byte budget](https://github.com/dashpay/tenderdash/pull/1671) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="lklimek-stale"></a>
#### Stale (9)
- [dashpay/platform#6469 fix(platform-wallet): count in-flight blocking persister reads in the shutdown report](https://github.com/dashpay/platform/pull/6469) — 3 unresolved (3 bot) · 4 days stale · 🔴 CI failing · 🐢 targets feat/platform-wallet-cancel-asset-lock-finality-wait · areas: rs-platform-wallet, rs-platform-wallet-ffi, fallback · Policy: waiting-build
  - Top thread: "🟡 Suggestion: The raw task tracker lets new read paths bypass shutdown admission**" — 4 days old
  - Blocker: The build must pass before a human is asked
- [dashpay/platform#6481 fix(platform-wallet): report a note beyond the rebuilt tree as retryable while a scan is pending](https://github.com/dashpay/platform/pull/6481) — 3 unresolved (3 bot) · 2 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets fix/shielded-tree-consistency · areas: rs-platform-wallet
  - Top thread: "🟡 Suggestion: The FFI reference says a retained note outside the rebuilt tree cannot return code 88**" — 2 days old
- [dashpay/tenderdash#1655 chore(e2e): remove the unused ci network](https://github.com/dashpay/tenderdash/pull/1655) — 1 unresolved (1 bot) · 10 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets fix/consensus-single-validator-proposer · areas: fallback · Policy: draft
  - Top thread: "🔴 Blocking: The documented manual E2E command cannot find the Dash Core manifest**" — 10 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6102 fix(platform-wallet): keep invitation issuance floor across reloads](https://github.com/dashpay/platform/pull/6102) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets chore/storage-drop-unreachable-refill-guard · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6396 fix(platform-wallet)!: reject invalid identity key bounds before funding](https://github.com/dashpay/platform/pull/6396) — ⚠ merge conflict · 📝 draft · 🐢 targets fix/platform-wallet-dip11-identity-key-layout · areas: rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6482 test(platform-wallet): cover restored spend write-back through the bind path](https://github.com/dashpay/platform/pull/6482) — 📝 draft · 🐢 targets fix/shielded-retryable-witness-after-rebuild · areas: rs-platform-wallet
- [dashpay/rust-dashcore#1466 feat(dash-spv): read the masternode list only while it is current](https://github.com/dashpay/rust-dashcore/pull/1466) — 📝 draft · 🐢 targets feat/provider-key-lookup-by-hash · areas: dash-spv
- [dashpay/tenderdash#1654 fix(consensus): select a proposer after rotating to a single validator](https://github.com/dashpay/tenderdash/pull/1654) — 📝 draft · 🐢 targets fix/ws-error-resubscribe-hang · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/tenderdash#1672 fix(p2p): bound inbound channel queue memory by bytes](https://github.com/dashpay/tenderdash/pull/1672) — 📝 draft · 🐢 targets fix/p2p-recv-byte-budget · areas: fallback

<a id="lklimek-ready-for-review"></a>
#### Ready for Review (3)
- [dashpay/platform#6611 fix(sdk): read the info of a platform address of any type from Swift and Kotlin](https://github.com/dashpay/platform/pull/6611) — by @QuantumExplorer · areas: swift-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 232f68bcd4c7e7a4ca2901e1bab20ea816825637
- [dashpay/platform#6612 feat: show where the emergency switches stand in the Swift and Kotlin example apps](https://github.com/dashpay/platform/pull/6612) — by @QuantumExplorer · areas: dpp, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed a17e782bf0f9d46583cf9f01704bdeb1c613a7bb
- [dashpay/platform#6630 fix(sdk): apply a tree scan's ancestor branch query to the leaves it was asked for](https://github.com/dashpay/platform/pull/6630) — by @QuantumExplorer · areas: rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b454269b4ae65a179f1828692eafa288cad52b35

<a id="quantumexplorer"></a>
### @QuantumExplorer
<a id="quantumexplorer-open"></a>
#### Open (39)
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 33 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 33 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 33 days stale · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 33 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 5 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 5 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 33 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 33 days old
- [dashpay/platform#6328 feat(platform)!: raise the largest withdrawal to 4000 Dash in protocol version 16](https://github.com/dashpay/platform/pull/6328) — 5 unresolved (5 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`32df41e0\`; see the replies below." — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 1 days stale · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 1 days old
  - Blocker: Author must post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 9 days stale · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 9 days old
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 31 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 31 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1597 fix(p2p): trim the simple priority queue below its limit](https://github.com/dashpay/tenderdash/pull/1597) — 1 unresolved (1 bot) · 28 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Count the larger overflow batches**" — 28 days old
  - Blocker: Author must post /self-reviewed 6fae14b2c185cf8d12d2e9856550bf30cb596207
- [dashpay/platform#6572 feat: derive and sign post-quantum identity keys by key type on iOS and Android](https://github.com/dashpay/platform/pull/6572) — 3 unresolved (3 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: One refused signature delays fallback while Android scans unrelated wallet keys**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 1 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 1 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 1 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 1 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 1 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 1 days old
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4730 feat(platform)!: delta-based data contract update transition for protocol version 15](https://github.com/dashpay/platform/pull/4730) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6575 feat(dpp)!: check protocol versions 1 to 14 in Platform's own code and drop the jsonschema crate](https://github.com/dashpay/platform/pull/6575) — areas: rs-drive-abci, dpp, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#6591 feat(platform-wallet): own post-quantum P2pqkh platform addresses](https://github.com/dashpay/platform/pull/6591) — 🔴 CI failing · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 28473fa91d2a05e0e97c4420440393733c2a0534
- [dashpay/platform#6593 feat(platform-wallet): spend from and fund P2pqkh platform addresses](https://github.com/dashpay/platform/pull/6593) — ✋ changes requested · 🔴 CI failing · 🐢 targets feat/wallet-p2pqkh-addresses · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi
- [dashpay/platform#6601 feat: show where the emergency switches stand in dashmate status](https://github.com/dashpay/platform/pull/6601) — areas: rs-drive-abci, dpp, dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed ffe4b3e20de29d2bdf447a821144ff5fa4217b83
- [dashpay/platform#6603 feat(platform-wallet): select P2pqkh inputs automatically in a transfer](https://github.com/dashpay/platform/pull/6603) — ✋ changes requested · 🐢 targets feat/wallet-p2pqkh-spend · areas: dpp, rs-platform-wallet
- [dashpay/platform#6608 feat(sdk): derive post-quantum identity keys from a mnemonic in the Evo SDK, and register and recover identities with them](https://github.com/dashpay/platform/pull/6608) — 🔴 CI failing · areas: dpp, rs-platform-wallet, rust-sdk, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 05044a72c289dba750d38cf5b6e60a4decfb782e
- [dashpay/platform#6609 fix(dpp)!: measure a byte array sent as a list of bytes as one value against the size cap (PV16)](https://github.com/dashpay/platform/pull/6609) — areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 1226a9767a8a969b4f105bb18c85e7eaee441553
- [dashpay/platform#6611 fix(sdk): read the info of a platform address of any type from Swift and Kotlin](https://github.com/dashpay/platform/pull/6611) — areas: swift-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 232f68bcd4c7e7a4ca2901e1bab20ea816825637
- [dashpay/platform#6612 feat: show where the emergency switches stand in the Swift and Kotlin example apps](https://github.com/dashpay/platform/pull/6612) — areas: dpp, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed a17e782bf0f9d46583cf9f01704bdeb1c613a7bb
- [dashpay/platform#6613 feat(sdk): derive post-quantum P2PQKH platform addresses from a mnemonic in the Evo SDK, and spend from them](https://github.com/dashpay/platform/pull/6613) — ✋ changes requested · 🐢 targets feat/wallet-p2pqkh-spend · areas: rust-sdk, js-wasm-sdk, fallback
- [dashpay/platform#6614 feat(platform)!: add ML-DSA-44 identity keys (PV16)](https://github.com/dashpay/platform/pull/6614) — 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, swift-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b61d7dcfb52e267b93cbfdf7a7bfec431db1c2cd
- [dashpay/platform#6615 fix(dpp): give each signature scheme call a stack frame of its own](https://github.com/dashpay/platform/pull/6615) — 🔴 CI failing · areas: dpp, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed bf57c7a3ab6b73f0439ff267b49d45d0865a5ad0
- [dashpay/platform#6618 fix(dpp): write a wasm-dpp data contract at the protocol version it was built at](https://github.com/dashpay/platform/pull/6618) — ✋ changes requested · areas: fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#6623 test(drive-abci): expect the key lookup hash charge in the solitude chain test](https://github.com/dashpay/platform/pull/6623) — areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b7bed6be6e4e58cd7927bea6df4134b42cff6eac
- [dashpay/platform#6625 fix(sdk): take PlatformAddressInput, PlatformAddressOutput and FeeStrategyStep instances in the address transitions](https://github.com/dashpay/platform/pull/6625) — areas: js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed badc7857ad8df7ce773aec08b17cd62823c6a4c3
- [dashpay/platform#6630 fix(sdk): apply a tree scan's ancestor branch query to the leaves it was asked for](https://github.com/dashpay/platform/pull/6630) — areas: rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b454269b4ae65a179f1828692eafa288cad52b35
- [dashpay/platform#6632 fix(sdk): stand every address balance of a sync pass on a proven base](https://github.com/dashpay/platform/pull/6632) — ✋ changes requested · areas: rust-sdk, rust-sdk-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#6633 test(dpp): make the unique-list comparison cases independent of hash order](https://github.com/dashpay/platform/pull/6633) — areas: dpp · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 3c626c1cc4d96fa625dd95199959629f9fe7ebae
- [dashpay/rust-dashcore#1619 feat(dashcore-crypto): add the composite's Platform key type number](https://github.com/dashpay/rust-dashcore/pull/1619) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 30ca89ab477fe20a6ab2bf622b5affd6aec52c3b
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed e489de9b3e651ae3cd8ba613879e9bc5e9e5795a
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-needs-action"></a>
#### Needs action (6)
- [dashpay/platform#6328 feat(platform)!: raise the largest withdrawal to 4000 Dash in protocol version 16](https://github.com/dashpay/platform/pull/6328) — 5 unresolved (5 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`32df41e0\`; see the replies below." — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 31 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 31 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1597 fix(p2p): trim the simple priority queue below its limit](https://github.com/dashpay/tenderdash/pull/1597) — 1 unresolved (1 bot) · 28 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Count the larger overflow batches**" — 28 days old
  - Blocker: Author must post /self-reviewed 6fae14b2c185cf8d12d2e9856550bf30cb596207
- [dashpay/platform#6572 feat: derive and sign post-quantum identity keys by key type on iOS and Android](https://github.com/dashpay/platform/pull/6572) — 3 unresolved (3 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: One refused signature delays fallback while Android scans unrelated wallet keys**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6618 fix(dpp): write a wasm-dpp data contract at the protocol version it was built at](https://github.com/dashpay/platform/pull/6618) — ✋ changes requested · areas: fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#6632 fix(sdk): stand every address balance of a sync pass on a proven base](https://github.com/dashpay/platform/pull/6632) — ✋ changes requested · areas: rust-sdk, rust-sdk-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="quantumexplorer-unresolved-comments"></a>
#### Unresolved Comments (4)
- [dashpay/platform#6328 feat(platform)!: raise the largest withdrawal to 4000 Dash in protocol version 16](https://github.com/dashpay/platform/pull/6328) — 5 unresolved (5 bot) · 11 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, js-wasm-sdk, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`32df41e0\`; see the replies below." — 11 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1582 feat(abci)!: add the ApplyBlockRandomness method and commit beacon fields](https://github.com/dashpay/tenderdash/pull/1582) — 1 unresolved (1 bot) · 31 days stale · areas: fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`cd6b4ec8\`; see the replies below." — 31 days old
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1597 fix(p2p): trim the simple priority queue below its limit](https://github.com/dashpay/tenderdash/pull/1597) — 1 unresolved (1 bot) · 28 days stale · ⚠ merge conflict · areas: fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Count the larger overflow batches**" — 28 days old
  - Blocker: Author must post /self-reviewed 6fae14b2c185cf8d12d2e9856550bf30cb596207
- [dashpay/platform#6572 feat: derive and sign post-quantum identity keys by key type on iOS and Android](https://github.com/dashpay/platform/pull/6572) — 3 unresolved (3 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: One refused signature delays fallback while Android scans unrelated wallet keys**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="quantumexplorer-changes-requested"></a>
#### Changes Requested (2)
- [dashpay/platform#6618 fix(dpp): write a wasm-dpp data contract at the protocol version it was built at](https://github.com/dashpay/platform/pull/6618) — ✋ changes requested · areas: fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#6632 fix(sdk): stand every address balance of a sync pass on a proven base](https://github.com/dashpay/platform/pull/6632) — ✋ changes requested · areas: rust-sdk, rust-sdk-ffi · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head

<a id="quantumexplorer-ci-failing"></a>
#### CI Failing (4)
- [dashpay/platform#6591 feat(platform-wallet): own post-quantum P2pqkh platform addresses](https://github.com/dashpay/platform/pull/6591) — 🔴 CI failing · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 28473fa91d2a05e0e97c4420440393733c2a0534
- [dashpay/platform#6608 feat(sdk): derive post-quantum identity keys from a mnemonic in the Evo SDK, and register and recover identities with them](https://github.com/dashpay/platform/pull/6608) — 🔴 CI failing · areas: dpp, rs-platform-wallet, rust-sdk, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 05044a72c289dba750d38cf5b6e60a4decfb782e
- [dashpay/platform#6614 feat(platform)!: add ML-DSA-44 identity keys (PV16)](https://github.com/dashpay/platform/pull/6614) — 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, swift-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b61d7dcfb52e267b93cbfdf7a7bfec431db1c2cd
- [dashpay/platform#6615 fix(dpp): give each signature scheme call a stack frame of its own](https://github.com/dashpay/platform/pull/6615) — 🔴 CI failing · areas: dpp, js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed bf57c7a3ab6b73f0439ff267b49d45d0865a5ad0

<a id="quantumexplorer-stale"></a>
#### Stale (17)
- [dashpay/platform#5750 feat(platform)!: random token transfer and mint amounts](https://github.com/dashpay/platform/pull/5750) — 12 unresolved (12 bot) · 33 days stale · 🔴 CI failing · 🐢 targets claude/platform-tenderdash-randomness-149e4e · areas: rs-drive, dpp, rs-platform-wallet, rust-sdk, rust-sdk-ffi, fallback
  - Top thread: "✅ **Resolved** at \`f8fcc8fd\`; see the replies below." — 33 days old
- [dashpay/platform#5749 feat(platform)!: sys.random.uniform document properties](https://github.com/dashpay/platform/pull/5749) — 12 unresolved (12 bot) · 33 days stale · 🔴 CI failing · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`0ead2b47\`; see the replies below." — 33 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/tenderdash#1583 feat(consensus)!: recover a beacon from prevotes and sign precommits over the randomness-applied app hash](https://github.com/dashpay/tenderdash/pull/1583) — 14 unresolved (6 human, 8 bot) · 5 days stale · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/abci-apply-block-randomness · areas: fallback · Policy: draft
  - Top thread: "DOC-002** · LOW — **Specs and vote_signer comment contradict consensus-version-3 behavior (ExtendVote, StateID, round-sk…" — 5 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5753 feat(drive-abci)!: apply block randomness through the ApplyBlockRandomness ABCI method](https://github.com/dashpay/platform/pull/5753) — 6 unresolved (6 bot) · 33 days stale · ✋ changes requested · 🔴 CI failing · 🐢 targets claude/random-token-amounts · areas: rs-drive, rs-drive-abci, dpp, fallback
  - Top thread: "🟡 Suggestion: Exercise the protocol upgrade with signed commits**" — 33 days old
- [dashpay/platform#5529 feat(platform)!: token marketplace listings (PV17)](https://github.com/dashpay/platform/pull/5529) — 6 unresolved (6 bot) · 1 days stale · ✋ changes requested · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, system-contracts, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The pre-PV17 escrow test counts an unreadable parent as a missing child**" — 1 days old
  - Blocker: Author must post /self-reviewed 38ccca0659a6620b09b51d3a0ca327e7454c0ae1
- [dashpay/grovedb#1088 PERF-03-F3: the largest size is measured in the fragments a write changed](https://github.com/dashpay/grovedb/pull/1088) — 2 unresolved (2 bot) · 9 days stale · 🐢 targets feat/LigninDB · areas: fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/grovedb/issues/1089) at \`8a357…" — 9 days old
- [dashpay/platform#5531 feat(platform)!: record token marketplace events in token history (PV17)](https://github.com/dashpay/platform/pull/5531) — 1 unresolved (1 bot) · 1 days stale · 🐢 targets claude/token-market-offers · areas: rs-drive, rs-drive-abci, dpp, system-contracts, fallback
  - Top thread: "🟡 Suggestion: The direct PV13-to-PV17 upgrade test skips the post-commit history write**" — 1 days old
- [dashpay/platform#5532 feat(platform)!: destroy a frozen identity's escrowed listings with its funds (PV17)](https://github.com/dashpay/platform/pull/5532) — 1 unresolved (1 bot) · 1 days stale · 🔴 CI failing · 🐢 targets claude/token-market-history · areas: rs-drive, rs-drive-abci, fallback
  - Top thread: "🟡 Suggestion: The frozen-account example shows listing escrow left behind at PV16, before listings exist**" — 1 days old
- [dashpay/platform#5751 feat(sdk): random token amounts in wasm-sdk and js-evo-sdk](https://github.com/dashpay/platform/pull/5751) — 1 unresolved (1 bot) · 1 days stale · 🐢 targets claude/random-token-amounts · areas: js-wasm-sdk
  - Top thread: "🟡 Suggestion: The JavaScript docs don’t distinguish protocol 17 from random-amount activation**" — 1 days old
- [dashpay/grovedb#1094 PERF-03-F5: a seeded hasher for the maps of a write](https://github.com/dashpay/grovedb/pull/1094) — 🐢 targets feat/LigninDB · areas: fallback
- [dashpay/grovedb#1101 GROVE-11: grove version 6 is listed, with the tests that follow the latest version and its corpus (third of three)](https://github.com/dashpay/grovedb/pull/1101) — ✋ changes requested · 🔴 CI failing · 🐢 targets feat/LigninDB · areas: github, fallback
- [dashpay/platform#4730 feat(platform)!: delta-based data contract update transition for protocol version 15](https://github.com/dashpay/platform/pull/4730) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4986 fix(drive-abci)!: pay every reward share of a masternode and credit each identity once in the epoch payout (PV15)](https://github.com/dashpay/platform/pull/4986) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive-abci, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5530 feat(platform)!: token marketplace offers (PV17)](https://github.com/dashpay/platform/pull/5530) — ✋ changes requested · 🐢 targets claude/token-market-listings · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, fallback
- [dashpay/platform#6593 feat(platform-wallet): spend from and fund P2pqkh platform addresses](https://github.com/dashpay/platform/pull/6593) — ✋ changes requested · 🔴 CI failing · 🐢 targets feat/wallet-p2pqkh-addresses · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi
- [dashpay/platform#6603 feat(platform-wallet): select P2pqkh inputs automatically in a transfer](https://github.com/dashpay/platform/pull/6603) — ✋ changes requested · 🐢 targets feat/wallet-p2pqkh-spend · areas: dpp, rs-platform-wallet
- [dashpay/platform#6613 feat(sdk): derive post-quantum P2PQKH platform addresses from a mnemonic in the Evo SDK, and spend from them](https://github.com/dashpay/platform/pull/6613) — ✋ changes requested · 🐢 targets feat/wallet-p2pqkh-spend · areas: rust-sdk, js-wasm-sdk, fallback

<a id="quantumexplorer-clean"></a>
#### Clean (12)
- [dashpay/platform#6575 feat(dpp)!: check protocol versions 1 to 14 in Platform's own code and drop the jsonschema crate](https://github.com/dashpay/platform/pull/6575) — areas: rs-drive-abci, dpp, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#6601 feat: show where the emergency switches stand in dashmate status](https://github.com/dashpay/platform/pull/6601) — areas: rs-drive-abci, dpp, dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed ffe4b3e20de29d2bdf447a821144ff5fa4217b83
- [dashpay/platform#6609 fix(dpp)!: measure a byte array sent as a list of bytes as one value against the size cap (PV16)](https://github.com/dashpay/platform/pull/6609) — areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 1226a9767a8a969b4f105bb18c85e7eaee441553
- [dashpay/platform#6611 fix(sdk): read the info of a platform address of any type from Swift and Kotlin](https://github.com/dashpay/platform/pull/6611) — areas: swift-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 232f68bcd4c7e7a4ca2901e1bab20ea816825637
- [dashpay/platform#6612 feat: show where the emergency switches stand in the Swift and Kotlin example apps](https://github.com/dashpay/platform/pull/6612) — areas: dpp, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed a17e782bf0f9d46583cf9f01704bdeb1c613a7bb
- [dashpay/platform#6623 test(drive-abci): expect the key lookup hash charge in the solitude chain test](https://github.com/dashpay/platform/pull/6623) — areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b7bed6be6e4e58cd7927bea6df4134b42cff6eac
- [dashpay/platform#6625 fix(sdk): take PlatformAddressInput, PlatformAddressOutput and FeeStrategyStep instances in the address transitions](https://github.com/dashpay/platform/pull/6625) — areas: js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed badc7857ad8df7ce773aec08b17cd62823c6a4c3
- [dashpay/platform#6630 fix(sdk): apply a tree scan's ancestor branch query to the leaves it was asked for](https://github.com/dashpay/platform/pull/6630) — areas: rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b454269b4ae65a179f1828692eafa288cad52b35
- [dashpay/platform#6633 test(dpp): make the unique-list comparison cases independent of hash order](https://github.com/dashpay/platform/pull/6633) — areas: dpp · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 3c626c1cc4d96fa625dd95199959629f9fe7ebae
- [dashpay/rust-dashcore#1619 feat(dashcore-crypto): add the composite's Platform key type number](https://github.com/dashpay/rust-dashcore/pull/1619) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 30ca89ab477fe20a6ab2bf622b5affd6aec52c3b
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed e489de9b3e651ae3cd8ba613879e9bc5e9e5795a
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="quantumexplorer-ready-for-review"></a>
#### Ready for Review (7)
- [dashpay/rust-dashcore#1199 feat(key-wallet)!: only final coins fund a build](https://github.com/dashpay/rust-dashcore/pull/1199) — by @ZocoLini · areas: dash-spv, key-wallet, key-wallet-manager · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 0ea0afe4f1b10ae25a22076034705e00ec3740ec
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1509 feat(key-wallet): add \`Signer::approve_inputs\`](https://github.com/dashpay/rust-dashcore/pull/1509) — by @PastaPastaPasta · areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: skipped by @PastaPastaPasta
- [dashpay/rust-dashcore#1582 fix(dash-spv): check every checkpoint whatever the peers report](https://github.com/dashpay/rust-dashcore/pull/1582) — by @ZocoLini · areas: dash-spv · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
- [dashpay/rust-dashcore#1583 ci: drop the hand-written CI test groups](https://github.com/dashpay/rust-dashcore/pull/1583) — by @ZocoLini · areas: github, fallback · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1591 fix(dash-spv): use the served rotation type for the previous cycle](https://github.com/dashpay/rust-dashcore/pull/1591) — by @xdustinface · areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 0b6c628abf038b8618d9f0236cecb528fc0282f5
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1601 fix(dash-spv): keep stale block passes out of a rescan](https://github.com/dashpay/rust-dashcore/pull/1601) — by @xdustinface · areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b38726c772682776f0249918c9976aca3e06f44f
- [dashpay/rust-dashcore#1611 feat(dash-spv): log whether each broadcast gets an InstantSend lock](https://github.com/dashpay/rust-dashcore/pull/1611) — by @romchornyi · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="hashengineering"></a>
### @HashEngineering
<a id="hashengineering-open"></a>
#### Open (5)
- [dashpay/platform#5933 feat(kotlin-sdk): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5933) — 5 unresolved (5 bot) · 6 days stale · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: kotlin-sdk, sdk-parity
  - Top thread: "🟡 Suggestion: An assignment error can leave the example screen offering a lock that is no longer unassigned**" — 6 days old
- [dashpay/platform#6534 feat(kotlin-sdk): add pooledSpendableBalance and pooledMaxSendable](https://github.com/dashpay/platform/pull/6534) — 6 unresolved (6 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The new JNI symbols have not been checked at runtime on this head**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6571 fix(platform-wallet)!: pay 144 duffs/byte on credit withdrawals by default](https://github.com/dashpay/platform/pull/6571) — 3 unresolved (3 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A below-minimum masternode claim returns an unknown error to Swift**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5931 feat(platform-wallet): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5931) — 2 unresolved (2 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The transient-abandonment test passes even if the builder disables every retry**" — 3 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#5479 feat(platform-wallet-storage): persist DashPay backfill coverage and outbound-account markers](https://github.com/dashpay/platform/pull/5479) — 2 unresolved (2 bot) · 2 days stale · areas: rs-platform-wallet, wallet-storage · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The schema guide promises a label refresh that healthy restored contacts skip**" — 2 days old
  - Blocker: Author must post /self-reviewed 687a91599c2ad3364b86ac12287de327b48837ae

<a id="hashengineering-needs-action"></a>
#### Needs action (4)
- [dashpay/platform#6534 feat(kotlin-sdk): add pooledSpendableBalance and pooledMaxSendable](https://github.com/dashpay/platform/pull/6534) — 6 unresolved (6 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The new JNI symbols have not been checked at runtime on this head**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6571 fix(platform-wallet)!: pay 144 duffs/byte on credit withdrawals by default](https://github.com/dashpay/platform/pull/6571) — 3 unresolved (3 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A below-minimum masternode claim returns an unknown error to Swift**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5931 feat(platform-wallet): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5931) — 2 unresolved (2 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The transient-abandonment test passes even if the builder disables every retry**" — 3 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#5479 feat(platform-wallet-storage): persist DashPay backfill coverage and outbound-account markers](https://github.com/dashpay/platform/pull/5479) — 2 unresolved (2 bot) · 2 days stale · areas: rs-platform-wallet, wallet-storage · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The schema guide promises a label refresh that healthy restored contacts skip**" — 2 days old
  - Blocker: Author must post /self-reviewed 687a91599c2ad3364b86ac12287de327b48837ae

<a id="hashengineering-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/platform#5931 feat(platform-wallet): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5931) — 2 unresolved (2 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The transient-abandonment test passes even if the builder disables every retry**" — 3 days old
  - Blocker: Human approval or objection resolution is required

<a id="hashengineering-unresolved-comments"></a>
#### Unresolved Comments (4)
- [dashpay/platform#6534 feat(kotlin-sdk): add pooledSpendableBalance and pooledMaxSendable](https://github.com/dashpay/platform/pull/6534) — 6 unresolved (6 bot) · 1 days stale · ✋ changes requested · 🔴 CI failing · areas: kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: The new JNI symbols have not been checked at runtime on this head**" — 1 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6571 fix(platform-wallet)!: pay 144 duffs/byte on credit withdrawals by default](https://github.com/dashpay/platform/pull/6571) — 3 unresolved (3 bot) · 0 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk · Policy: waiting-author
  - Top thread: "🟡 Suggestion: A below-minimum masternode claim returns an unknown error to Swift**" — 0 days old
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5931 feat(platform-wallet): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5931) — 2 unresolved (2 bot) · 3 days stale · ⚠ merge conflict · ✋ changes requested · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: ready-for-human
  - Top thread: "🟡 Suggestion: The transient-abandonment test passes even if the builder disables every retry**" — 3 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#5479 feat(platform-wallet-storage): persist DashPay backfill coverage and outbound-account markers](https://github.com/dashpay/platform/pull/5479) — 2 unresolved (2 bot) · 2 days stale · areas: rs-platform-wallet, wallet-storage · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The schema guide promises a label refresh that healthy restored contacts skip**" — 2 days old
  - Blocker: Author must post /self-reviewed 687a91599c2ad3364b86ac12287de327b48837ae

<a id="hashengineering-stale"></a>
#### Stale (1)
- [dashpay/platform#5933 feat(kotlin-sdk): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/5933) — 5 unresolved (5 bot) · 6 days stale · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: kotlin-sdk, sdk-parity
  - Top thread: "🟡 Suggestion: An assignment error can leave the example screen offering a lock that is no longer unassigned**" — 6 days old

<a id="hashengineering-ready-for-review"></a>
#### Ready for Review (2)
- [dashpay/platform#6611 fix(sdk): read the info of a platform address of any type from Swift and Kotlin](https://github.com/dashpay/platform/pull/6611) — by @QuantumExplorer · areas: swift-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 232f68bcd4c7e7a4ca2901e1bab20ea816825637
- [dashpay/platform#6612 feat: show where the emergency switches stand in the Swift and Kotlin example apps](https://github.com/dashpay/platform/pull/6612) — by @QuantumExplorer · areas: dpp, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed a17e782bf0f9d46583cf9f01704bdeb1c613a7bb

<a id="zocolini"></a>
### @ZocoLini
<a id="zocolini-open"></a>
#### Open (11)
- [dashpay/rust-dashcore#1584 fix(dash-spv): drop InstantLocks of unknown cycles](https://github.com/dashpay/rust-dashcore/pull/1584) — 4 unresolved (4 CodeRabbit) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — 2 unresolved (2 CodeRabbit) · 3 days stale · ⚠ merge conflict · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1199 feat(key-wallet)!: only final coins fund a build](https://github.com/dashpay/rust-dashcore/pull/1199) — areas: dash-spv, key-wallet, key-wallet-manager · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 0ea0afe4f1b10ae25a22076034705e00ec3740ec
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1398 fix(dash-spv): detect forks with a full block locator](https://github.com/dashpay/rust-dashcore/pull/1398) — ✋ changes requested · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1490 ci: test only the crates a pull request changes](https://github.com/dashpay/rust-dashcore/pull/1490) — ✋ changes requested · 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 127cf25242036e8c33c0f9fc91c60a1bfd6d6c36
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1544 fix(dash-spv): resync when a header store has a gap on open](https://github.com/dashpay/rust-dashcore/pull/1544) — ✋ changes requested · areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 40af7b9a031f1db7994488c72a3950080ca282f0
  - Blocker: Proceeded without coderabbitai: no review within the configured window
- [dashpay/rust-dashcore#1558 fix(dash-spv)!: report quorum lookups the masternode lists do not cover](https://github.com/dashpay/rust-dashcore/pull/1558) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1575 fix(dash-spv): resync on corruption found on startup and in header lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1582 fix(dash-spv): check every checkpoint whatever the peers report](https://github.com/dashpay/rust-dashcore/pull/1582) — areas: dash-spv · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
- [dashpay/rust-dashcore#1583 ci: drop the hand-written CI test groups](https://github.com/dashpay/rust-dashcore/pull/1583) — areas: github, fallback · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="zocolini-needs-action"></a>
#### Needs action (5)
- [dashpay/rust-dashcore#1584 fix(dash-spv): drop InstantLocks of unknown cycles](https://github.com/dashpay/rust-dashcore/pull/1584) — 4 unresolved (4 CodeRabbit) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — 2 unresolved (2 CodeRabbit) · 3 days stale · ⚠ merge conflict · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1398 fix(dash-spv): detect forks with a full block locator](https://github.com/dashpay/rust-dashcore/pull/1398) — ✋ changes requested · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 127cf25242036e8c33c0f9fc91c60a1bfd6d6c36
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1544 fix(dash-spv): resync when a header store has a gap on open](https://github.com/dashpay/rust-dashcore/pull/1544) — ✋ changes requested · areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 40af7b9a031f1db7994488c72a3950080ca282f0
  - Blocker: Proceeded without coderabbitai: no review within the configured window

<a id="zocolini-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/rust-dashcore#1398 fix(dash-spv): detect forks with a full block locator](https://github.com/dashpay/rust-dashcore/pull/1398) — ✋ changes requested · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="zocolini-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/rust-dashcore#1584 fix(dash-spv): drop InstantLocks of unknown cycles](https://github.com/dashpay/rust-dashcore/pull/1584) — 4 unresolved (4 CodeRabbit) · 3 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1578 fix(dash-spv)!: keep one verification status per quorum](https://github.com/dashpay/rust-dashcore/pull/1578) — 2 unresolved (2 CodeRabbit) · 3 days stale · ⚠ merge conflict · ✋ changes requested · areas: dash-spv, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai requested changes on this head; dismiss the review or push a fix
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="zocolini-changes-requested"></a>
#### Changes Requested (3)
- [dashpay/rust-dashcore#1398 fix(dash-spv): detect forks with a full block locator](https://github.com/dashpay/rust-dashcore/pull/1398) — ✋ changes requested · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1505 feat(dash-spv)!: carry peer info in peer events](https://github.com/dashpay/rust-dashcore/pull/1505) — ✋ changes requested · 🔴 CI failing · areas: dash-spv, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 127cf25242036e8c33c0f9fc91c60a1bfd6d6c36
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1544 fix(dash-spv): resync when a header store has a gap on open](https://github.com/dashpay/rust-dashcore/pull/1544) — ✋ changes requested · areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 40af7b9a031f1db7994488c72a3950080ca282f0
  - Blocker: Proceeded without coderabbitai: no review within the configured window

<a id="zocolini-draft"></a>
#### Draft (3)
- [dashpay/rust-dashcore#1490 ci: test only the crates a pull request changes](https://github.com/dashpay/rust-dashcore/pull/1490) — ✋ changes requested · 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1558 fix(dash-spv)!: report quorum lookups the masternode lists do not cover](https://github.com/dashpay/rust-dashcore/pull/1558) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1575 fix(dash-spv): resync on corruption found on startup and in header lookups](https://github.com/dashpay/rust-dashcore/pull/1575) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="zocolini-clean"></a>
#### Clean (3)
- [dashpay/rust-dashcore#1199 feat(key-wallet)!: only final coins fund a build](https://github.com/dashpay/rust-dashcore/pull/1199) — areas: dash-spv, key-wallet, key-wallet-manager · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 0ea0afe4f1b10ae25a22076034705e00ec3740ec
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1582 fix(dash-spv): check every checkpoint whatever the peers report](https://github.com/dashpay/rust-dashcore/pull/1582) — areas: dash-spv · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
- [dashpay/rust-dashcore#1583 ci: drop the hand-written CI test groups](https://github.com/dashpay/rust-dashcore/pull/1583) — areas: github, fallback · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="zocolini-ready-for-review"></a>
#### Ready for Review (5)
- [dashpay/rust-dashcore#1509 feat(key-wallet): add \`Signer::approve_inputs\`](https://github.com/dashpay/rust-dashcore/pull/1509) — by @PastaPastaPasta · areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: skipped by @PastaPastaPasta
- [dashpay/rust-dashcore#1601 fix(dash-spv): keep stale block passes out of a rescan](https://github.com/dashpay/rust-dashcore/pull/1601) — by @xdustinface · areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b38726c772682776f0249918c9976aca3e06f44f
- [dashpay/rust-dashcore#1611 feat(dash-spv): log whether each broadcast gets an InstantSend lock](https://github.com/dashpay/rust-dashcore/pull/1611) — by @romchornyi · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1619 feat(dashcore-crypto): add the composite's Platform key type number](https://github.com/dashpay/rust-dashcore/pull/1619) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 30ca89ab477fe20a6ab2bf622b5affd6aec52c3b
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed e489de9b3e651ae3cd8ba613879e9bc5e9e5795a
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="xdustinface"></a>
### @xdustinface
<a id="xdustinface-open"></a>
#### Open (19)
- [dashpay/rust-dashcore#1595 fix(dash-spv): wait for old filter replies after a rescan](https://github.com/dashpay/rust-dashcore/pull/1595) — 2 unresolved (2 CodeRabbit) · 2 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1374 fix(dash-spv): retry a refused request at another peer](https://github.com/dashpay/rust-dashcore/pull/1374) — 1 unresolved (1 CodeRabbit) · 3 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#541 ci: integrate Codecov test analytics via \`cargo-nextest\`](https://github.com/dashpay/rust-dashcore/pull/541) — ⚠ merge conflict · 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1375 fix(dash-spv): rank a stalled peer last when routing](https://github.com/dashpay/rust-dashcore/pull/1375) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1586 fix(dash-spv): keep parked InstantSend locks on disconnect](https://github.com/dashpay/rust-dashcore/pull/1586) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1587 fix(dash-spv): reclaim expired entries in the ban table](https://github.com/dashpay/rust-dashcore/pull/1587) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1588 fix(dash-spv)!: stop header segments at their target](https://github.com/dashpay/rust-dashcore/pull/1588) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1589 fix(key-wallet)!: reject unrelayable OP_RETURN builds](https://github.com/dashpay/rust-dashcore/pull/1589) — 🔴 CI failing · 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1590 fix(key-wallet): validate an \`AddressPool\` on decode](https://github.com/dashpay/rust-dashcore/pull/1590) — 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1591 fix(dash-spv): use the served rotation type for the previous cycle](https://github.com/dashpay/rust-dashcore/pull/1591) — areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 0b6c628abf038b8618d9f0236cecb528fc0282f5
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1592 ci: wake PR Hygiene when Manki's check finishes](https://github.com/dashpay/rust-dashcore/pull/1592) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — 📝 draft · areas: dash-spv, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1594 fix(dash-spv)!: request InstantSend locks through the broker](https://github.com/dashpay/rust-dashcore/pull/1594) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1596 fix(key-wallet-manager): register accounts made by \`create_account\`](https://github.com/dashpay/rust-dashcore/pull/1596) — 📝 draft · areas: key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1600 fix(key-wallet)!: refuse caller outputs on an asset lock](https://github.com/dashpay/rust-dashcore/pull/1600) — 📝 draft · 🐢 targets fix/reject-multi-op-return-builds · areas: key-wallet
- [dashpay/rust-dashcore#1601 fix(dash-spv): keep stale block passes out of a rescan](https://github.com/dashpay/rust-dashcore/pull/1601) — areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b38726c772682776f0249918c9976aca3e06f44f
- [dashpay/rust-dashcore#1602 fix(dash-spv)!: match new scripts against recent committed filters](https://github.com/dashpay/rust-dashcore/pull/1602) — 📝 draft · 🐢 targets fix/rescan-reset-queued-pass · areas: dash-spv, key-wallet, key-wallet-manager
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet-manager
- [dashpay/rust-dashcore#1605 fix(dashcore-rpc): stop leaking dashd test datadirs](https://github.com/dashpay/rust-dashcore/pull/1605) — ✋ changes requested · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="xdustinface-needs-action"></a>
#### Needs action (3)
- [dashpay/rust-dashcore#1595 fix(dash-spv): wait for old filter replies after a rescan](https://github.com/dashpay/rust-dashcore/pull/1595) — 2 unresolved (2 CodeRabbit) · 2 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1374 fix(dash-spv): retry a refused request at another peer](https://github.com/dashpay/rust-dashcore/pull/1374) — 1 unresolved (1 CodeRabbit) · 3 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1605 fix(dashcore-rpc): stop leaking dashd test datadirs](https://github.com/dashpay/rust-dashcore/pull/1605) — ✋ changes requested · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="xdustinface-ready-for-human"></a>
#### Ready for human (1)
- [dashpay/rust-dashcore#1605 fix(dashcore-rpc): stop leaking dashd test datadirs](https://github.com/dashpay/rust-dashcore/pull/1605) — ✋ changes requested · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="xdustinface-unresolved-comments"></a>
#### Unresolved Comments (2)
- [dashpay/rust-dashcore#1595 fix(dash-spv): wait for old filter replies after a rescan](https://github.com/dashpay/rust-dashcore/pull/1595) — 2 unresolved (2 CodeRabbit) · 2 days stale · 🔴 CI failing · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 2 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/rust-dashcore#1374 fix(dash-spv): retry a refused request at another peer](https://github.com/dashpay/rust-dashcore/pull/1374) — 1 unresolved (1 CodeRabbit) · 3 days stale · areas: dash-spv · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 3 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="xdustinface-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/rust-dashcore#1605 fix(dashcore-rpc): stop leaking dashd test datadirs](https://github.com/dashpay/rust-dashcore/pull/1605) — ✋ changes requested · areas: fallback · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="xdustinface-draft"></a>
#### Draft (11)
- [dashpay/rust-dashcore#541 ci: integrate Codecov test analytics via \`cargo-nextest\`](https://github.com/dashpay/rust-dashcore/pull/541) — ⚠ merge conflict · 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1375 fix(dash-spv): rank a stalled peer last when routing](https://github.com/dashpay/rust-dashcore/pull/1375) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1586 fix(dash-spv): keep parked InstantSend locks on disconnect](https://github.com/dashpay/rust-dashcore/pull/1586) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1587 fix(dash-spv): reclaim expired entries in the ban table](https://github.com/dashpay/rust-dashcore/pull/1587) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1588 fix(dash-spv)!: stop header segments at their target](https://github.com/dashpay/rust-dashcore/pull/1588) — 🔴 CI failing · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1589 fix(key-wallet)!: reject unrelayable OP_RETURN builds](https://github.com/dashpay/rust-dashcore/pull/1589) — 🔴 CI failing · 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1590 fix(key-wallet): validate an \`AddressPool\` on decode](https://github.com/dashpay/rust-dashcore/pull/1590) — 📝 draft · areas: key-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1592 ci: wake PR Hygiene when Manki's check finishes](https://github.com/dashpay/rust-dashcore/pull/1592) — 📝 draft · areas: github · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1593 fix(dash-spv): stop banning peers on decode failures](https://github.com/dashpay/rust-dashcore/pull/1593) — 📝 draft · areas: dash-spv, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1594 fix(dash-spv)!: request InstantSend locks through the broker](https://github.com/dashpay/rust-dashcore/pull/1594) — 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1596 fix(key-wallet-manager): register accounts made by \`create_account\`](https://github.com/dashpay/rust-dashcore/pull/1596) — 📝 draft · areas: key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="xdustinface-stale"></a>
#### Stale (3)
- [dashpay/rust-dashcore#1600 fix(key-wallet)!: refuse caller outputs on an asset lock](https://github.com/dashpay/rust-dashcore/pull/1600) — 📝 draft · 🐢 targets fix/reject-multi-op-return-builds · areas: key-wallet
- [dashpay/rust-dashcore#1602 fix(dash-spv)!: match new scripts against recent committed filters](https://github.com/dashpay/rust-dashcore/pull/1602) — 📝 draft · 🐢 targets fix/rescan-reset-queued-pass · areas: dash-spv, key-wallet, key-wallet-manager
- [dashpay/rust-dashcore#1603 feat(key-wallet-manager)!: add a \`SyncHeightRewound\` event](https://github.com/dashpay/rust-dashcore/pull/1603) — 📝 draft · 🐢 targets fix/derived-script-lookback · areas: dash-spv, key-wallet-manager

<a id="xdustinface-clean"></a>
#### Clean (2)
- [dashpay/rust-dashcore#1591 fix(dash-spv): use the served rotation type for the previous cycle](https://github.com/dashpay/rust-dashcore/pull/1591) — areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 0b6c628abf038b8618d9f0236cecb528fc0282f5
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1601 fix(dash-spv): keep stale block passes out of a rescan](https://github.com/dashpay/rust-dashcore/pull/1601) — areas: dash-spv · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b38726c772682776f0249918c9976aca3e06f44f

<a id="xdustinface-ready-for-review"></a>
#### Ready for Review (7)
- [dashpay/rust-dashcore#1199 feat(key-wallet)!: only final coins fund a build](https://github.com/dashpay/rust-dashcore/pull/1199) — by @ZocoLini · areas: dash-spv, key-wallet, key-wallet-manager · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 0ea0afe4f1b10ae25a22076034705e00ec3740ec
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1509 feat(key-wallet): add \`Signer::approve_inputs\`](https://github.com/dashpay/rust-dashcore/pull/1509) — by @PastaPastaPasta · areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: skipped by @PastaPastaPasta
- [dashpay/rust-dashcore#1582 fix(dash-spv): check every checkpoint whatever the peers report](https://github.com/dashpay/rust-dashcore/pull/1582) — by @ZocoLini · areas: dash-spv · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
- [dashpay/rust-dashcore#1583 ci: drop the hand-written CI test groups](https://github.com/dashpay/rust-dashcore/pull/1583) — by @ZocoLini · areas: github, fallback · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1611 feat(dash-spv): log whether each broadcast gets an InstantSend lock](https://github.com/dashpay/rust-dashcore/pull/1611) — by @romchornyi · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1619 feat(dashcore-crypto): add the composite's Platform key type number](https://github.com/dashpay/rust-dashcore/pull/1619) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 30ca89ab477fe20a6ab2bf622b5affd6aec52c3b
- [dashpay/rust-dashcore#1621 fix(rpc-json)!: accept payouts to post-quantum outputs](https://github.com/dashpay/rust-dashcore/pull/1621) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed e489de9b3e651ae3cd8ba613879e9bc5e9e5795a
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="shumkov"></a>
### @shumkov
<a id="shumkov-open"></a>
#### Open (7)
- [dashpay/platform#6406 feat(dpp)!: document permissions contract model, shared roles and conditions](https://github.com/dashpay/platform/pull/6406) — 6 unresolved (6 bot) · 5 days stale · ⚠ merge conflict · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Each document type copies its freshly compiled roles before storing them**" — 5 days old
  - Blocker: Author must post /self-reviewed ccadacec4245c0d9cfd334bcb96e2f59f12b8109
- [dashpay/platform#6358 fix(drive-abci): send the quorum key shares Core has when rotating into a validator set first seen without them](https://github.com/dashpay/platform/pull/6358) — 2 unresolved (2 bot) · 10 days stale · 🐢 targets v5.1-dev · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The threshold-quorum fixture counts repeated member IDs as distinct shares**" — 10 days old
  - Blocker: Author must post /self-reviewed 87fc438caa1744a8b85bf7f27d26bc68256ce474
- [dashpay/platform#5763 docs: e2e test architecture and legacy JS retirement plans (draft, not for merge)](https://github.com/dashpay/platform/pull/5763) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6300 feat(dashmate): report nodes not restarted on the installed dashmate in doctor](https://github.com/dashpay/platform/pull/6300) — areas: dashmate · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 8babaf256a89546b92316ec4baf0b2ad4c4c7019
- [dashpay/platform#6304 fix(dashmate): guide recovery from a dashmate helper that is older than the config](https://github.com/dashpay/platform/pull/6304) — ⚠ merge conflict · 📝 draft · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — ⚠ merge conflict · areas: dashmate, github, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed d5a418d123742f0b85dbf50e122cb2f75ff83157
- [dashpay/rust-dashcore#1580 fix(rpc-json)!: preserve legacy payout scripts](https://github.com/dashpay/rust-dashcore/pull/1580) — ✋ changes requested · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 216b9e2e1523ee7a248f8ef69c5cc384af32cc8f

<a id="shumkov-needs-action"></a>
#### Needs action (3)
- [dashpay/platform#6406 feat(dpp)!: document permissions contract model, shared roles and conditions](https://github.com/dashpay/platform/pull/6406) — 6 unresolved (6 bot) · 5 days stale · ⚠ merge conflict · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Each document type copies its freshly compiled roles before storing them**" — 5 days old
  - Blocker: Author must post /self-reviewed ccadacec4245c0d9cfd334bcb96e2f59f12b8109
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — ⚠ merge conflict · areas: dashmate, github, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed d5a418d123742f0b85dbf50e122cb2f75ff83157
- [dashpay/rust-dashcore#1580 fix(rpc-json)!: preserve legacy payout scripts](https://github.com/dashpay/rust-dashcore/pull/1580) — ✋ changes requested · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 216b9e2e1523ee7a248f8ef69c5cc384af32cc8f

<a id="shumkov-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#6406 feat(dpp)!: document permissions contract model, shared roles and conditions](https://github.com/dashpay/platform/pull/6406) — 6 unresolved (6 bot) · 5 days stale · ⚠ merge conflict · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: Each document type copies its freshly compiled roles before storing them**" — 5 days old
  - Blocker: Author must post /self-reviewed ccadacec4245c0d9cfd334bcb96e2f59f12b8109

<a id="shumkov-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/rust-dashcore#1580 fix(rpc-json)!: preserve legacy payout scripts](https://github.com/dashpay/rust-dashcore/pull/1580) — ✋ changes requested · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 216b9e2e1523ee7a248f8ef69c5cc384af32cc8f

<a id="shumkov-draft"></a>
#### Draft (2)
- [dashpay/platform#5763 docs: e2e test architecture and legacy JS retirement plans (draft, not for merge)](https://github.com/dashpay/platform/pull/5763) — 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6304 fix(dashmate): guide recovery from a dashmate helper that is older than the config](https://github.com/dashpay/platform/pull/6304) — ⚠ merge conflict · 📝 draft · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="shumkov-stale"></a>
#### Stale (1)
- [dashpay/platform#6358 fix(drive-abci): send the quorum key shares Core has when rotating into a validator set first seen without them](https://github.com/dashpay/platform/pull/6358) — 2 unresolved (2 bot) · 10 days stale · 🐢 targets v5.1-dev · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Top thread: "🟡 Suggestion: The threshold-quorum fixture counts repeated member IDs as distinct shares**" — 10 days old
  - Blocker: Author must post /self-reviewed 87fc438caa1744a8b85bf7f27d26bc68256ce474

<a id="shumkov-clean"></a>
#### Clean (2)
- [dashpay/platform#6300 feat(dashmate): report nodes not restarted on the installed dashmate in doctor](https://github.com/dashpay/platform/pull/6300) — areas: dashmate · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 8babaf256a89546b92316ec4baf0b2ad4c4c7019
- [dashpay/platform#6531 feat(dashmate): add opt-in automatic updates](https://github.com/dashpay/platform/pull/6531) — ⚠ merge conflict · areas: dashmate, github, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed d5a418d123742f0b85dbf50e122cb2f75ff83157

<a id="shumkov-ready-for-review"></a>
#### Ready for Review (11)
- [dashpay/platform#6575 feat(dpp)!: check protocol versions 1 to 14 in Platform's own code and drop the jsonschema crate](https://github.com/dashpay/platform/pull/6575) — by @QuantumExplorer · areas: rs-drive-abci, dpp, fallback · Policy: waiting-bots
  - Blocker: thepastaclaw has not reported for the current head
- [dashpay/platform#6601 feat: show where the emergency switches stand in dashmate status](https://github.com/dashpay/platform/pull/6601) — by @QuantumExplorer · areas: rs-drive-abci, dpp, dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed ffe4b3e20de29d2bdf447a821144ff5fa4217b83
- [dashpay/platform#6609 fix(dpp)!: measure a byte array sent as a list of bytes as one value against the size cap (PV16)](https://github.com/dashpay/platform/pull/6609) — by @QuantumExplorer · areas: rs-drive-abci, dpp, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 1226a9767a8a969b4f105bb18c85e7eaee441553
- [dashpay/platform#6611 fix(sdk): read the info of a platform address of any type from Swift and Kotlin](https://github.com/dashpay/platform/pull/6611) — by @QuantumExplorer · areas: swift-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 232f68bcd4c7e7a4ca2901e1bab20ea816825637
- [dashpay/platform#6612 feat: show where the emergency switches stand in the Swift and Kotlin example apps](https://github.com/dashpay/platform/pull/6612) — by @QuantumExplorer · areas: dpp, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed a17e782bf0f9d46583cf9f01704bdeb1c613a7bb
- [dashpay/platform#6623 test(drive-abci): expect the key lookup hash charge in the solitude chain test](https://github.com/dashpay/platform/pull/6623) — by @QuantumExplorer · areas: rs-drive-abci · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b7bed6be6e4e58cd7927bea6df4134b42cff6eac
- [dashpay/platform#6625 fix(sdk): take PlatformAddressInput, PlatformAddressOutput and FeeStrategyStep instances in the address transitions](https://github.com/dashpay/platform/pull/6625) — by @QuantumExplorer · areas: js-wasm-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed badc7857ad8df7ce773aec08b17cd62823c6a4c3
- [dashpay/platform#6630 fix(sdk): apply a tree scan's ancestor branch query to the leaves it was asked for](https://github.com/dashpay/platform/pull/6630) — by @QuantumExplorer · areas: rust-sdk, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed b454269b4ae65a179f1828692eafa288cad52b35
- [dashpay/platform#6633 test(dpp): make the unique-list comparison cases independent of hash order](https://github.com/dashpay/platform/pull/6633) — by @QuantumExplorer · areas: dpp · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 3c626c1cc4d96fa625dd95199959629f9fe7ebae
- [dashpay/rust-dashcore#1583 ci: drop the hand-written CI test groups](https://github.com/dashpay/rust-dashcore/pull/1583) — by @ZocoLini · areas: github, fallback · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/tenderdash#1584 fix(statesync): restore LastAppHash of the snapshot height, not the next one](https://github.com/dashpay/tenderdash/pull/1584) — by @QuantumExplorer · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 23c1443e4077c7c7dfedf00f9446c762e669660f

<a id="romchornyi"></a>
### @romchornyi
<a id="romchornyi-open"></a>
#### Open (18)
- [dashpay/platform#5930 feat(platform-wallet): record the payment intent of external asset locks](https://github.com/dashpay/platform/pull/5930) — 12 unresolved (12 bot) · 19 days stale · ✋ changes requested · 🐢 targets feat/platform-wallet-asset-lock-recipients-store · areas: rs-platform-wallet, rs-platform-wallet-ffi
  - Top thread: "✅ **Resolved** at \`a2ed9e10\`; see the replies below." — 19 days old
- [dashpay/platform#6273 feat(kotlin-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6273) — 10 unresolved (10 bot) · 12 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: kotlin-sdk, sdk-parity
  - Top thread: "🔴 Blocking: The Android wallet database cannot open after upgrading from the published 5.1 dev SDKs**" — 12 days old
- [dashpay/platform#6139 feat(swift-sdk): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/6139) — 7 unresolved (7 bot) · 14 days stale · ⚠ merge conflict · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: swift-sdk, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`a242c339\`; see the replies below." — 14 days old
- [dashpay/platform#6272 feat(swift-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6272) — 6 unresolved (6 bot) · 12 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: swift-sdk, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`c154235e\`; see the replies below." — 12 days old
- [dashpay/platform#5258 feat(platform-wallet): probe the network about sends with an unknown broadcast outcome](https://github.com/dashpay/platform/pull/5258) — 3 unresolved (3 human) · 52 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: draft
  - Top thread: "\[P2\] Carry the originating wallet generation in probe events" — 52 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5540 fix(platform-wallet): store externally supplied identity keys without a derivation breadcrumb](https://github.com/dashpay/platform/pull/5540) — 3 unresolved (3 bot) · 46 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`b25b2543\`; see the replies below." — 46 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5549 fix(platform-wallet-storage): restore DashPay contact address pools on SQLite load](https://github.com/dashpay/platform/pull/5549) — 3 unresolved (3 bot) · 44 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "✅ **Withdrawn** at \`2bee2705\`; see the replies below." — 44 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5395 feat(platform-wallet): spend only final coins and report funds waiting on the network](https://github.com/dashpay/platform/pull/5395) — 1 unresolved (1 human) · 52 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "this should belong to another layer - likely platform-wallet, or even rust-dashcore's key-wallet. FFI is not meant to st…" — 52 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — 6 unresolved (6 bot) · 2 days stale · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage
  - Top thread: "✅ **Resolved** at \`6bda1ff0\`; see the replies below." — 2 days old
- [dashpay/platform#6464 fix(platform-wallet)!: carry Rust's handback class on every paid output a binding cannot hand back](https://github.com/dashpay/platform/pull/6464) — 2 unresolved (2 bot) · 1 days stale · areas: rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`22f4b07f\`; see the replies below." — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#5587 fix(platform-wallet)!: keep a contact's payment account across relaunches and replace it cleanly on rotation](https://github.com/dashpay/platform/pull/5587) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5589 feat(platform-wallet-ffi)!: let hosts reset an outbound contact account's pool and keep its request digest](https://github.com/dashpay/platform/pull/5589) — 🔴 CI failing · 📝 draft · 🐢 targets fix/contact-rebuild-keeps-pool · areas: rs-platform-wallet-ffi, swift-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5590 feat(kotlin-sdk)!: reset an outbound contact account's pool and keep its request digest on Android](https://github.com/dashpay/platform/pull/5590) — 🔴 CI failing · 📝 draft · 🐢 targets fix/contact-rebuild-ffi-swift · areas: kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6530 feat(platform-wallet)!: refuse an asset lock whose fee is above the approved one](https://github.com/dashpay/platform/pull/6530) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/platform#6549 feat(platform-wallet): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/6549) — 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1610 fix(dash-spv): evict the oldest early InstantSend lock when full](https://github.com/dashpay/rust-dashcore/pull/1610) — 🔴 CI failing · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1611 feat(dash-spv): log whether each broadcast gets an InstantSend lock](https://github.com/dashpay/rust-dashcore/pull/1611) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="romchornyi-needs-action"></a>
#### Needs action (2)
- [dashpay/platform#6464 fix(platform-wallet)!: carry Rust's handback class on every paid output a binding cannot hand back](https://github.com/dashpay/platform/pull/6464) — 2 unresolved (2 bot) · 1 days stale · areas: rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`22f4b07f\`; see the replies below." — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them
- [dashpay/platform#6530 feat(platform-wallet)!: refuse an asset lock whose fee is above the approved one](https://github.com/dashpay/platform/pull/6530) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required

<a id="romchornyi-ready-for-human"></a>
#### Ready for human (3)
- [dashpay/platform#6530 feat(platform-wallet)!: refuse an asset lock whose fee is above the approved one](https://github.com/dashpay/platform/pull/6530) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1610 fix(dash-spv): evict the oldest early InstantSend lock when full](https://github.com/dashpay/rust-dashcore/pull/1610) — 🔴 CI failing · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return
- [dashpay/rust-dashcore#1611 feat(dash-spv): log whether each broadcast gets an InstantSend lock](https://github.com/dashpay/rust-dashcore/pull/1611) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="romchornyi-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#6464 fix(platform-wallet)!: carry Rust's handback class on every paid output a binding cannot hand back](https://github.com/dashpay/platform/pull/6464) — 2 unresolved (2 bot) · 1 days stale · areas: rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: waiting-author
  - Top thread: "✅ **Resolved** at \`22f4b07f\`; see the replies below." — 1 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="romchornyi-ci-failing"></a>
#### CI Failing (1)
- [dashpay/rust-dashcore#1610 fix(dash-spv): evict the oldest early InstantSend lock when full](https://github.com/dashpay/rust-dashcore/pull/1610) — 🔴 CI failing · areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="romchornyi-draft"></a>
#### Draft (7)
- [dashpay/platform#5258 feat(platform-wallet): probe the network about sends with an unknown broadcast outcome](https://github.com/dashpay/platform/pull/5258) — 3 unresolved (3 human) · 52 days stale · ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk · Policy: draft
  - Top thread: "\[P2\] Carry the originating wallet generation in probe events" — 52 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5540 fix(platform-wallet): store externally supplied identity keys without a derivation breadcrumb](https://github.com/dashpay/platform/pull/5540) — 3 unresolved (3 bot) · 46 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`b25b2543\`; see the replies below." — 46 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5549 fix(platform-wallet-storage): restore DashPay contact address pools on SQLite load](https://github.com/dashpay/platform/pull/5549) — 3 unresolved (3 bot) · 44 days stale · ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: wallet-storage · Policy: draft
  - Top thread: "✅ **Withdrawn** at \`2bee2705\`; see the replies below." — 44 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5395 feat(platform-wallet): spend only final coins and report funds waiting on the network](https://github.com/dashpay/platform/pull/5395) — 1 unresolved (1 human) · 52 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "this should belong to another layer - likely platform-wallet, or even rust-dashcore's key-wallet. FFI is not meant to st…" — 52 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5587 fix(platform-wallet)!: keep a contact's payment account across relaunches and replace it cleanly on rotation](https://github.com/dashpay/platform/pull/5587) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6014 feat(platform-wallet)!: give identity slots one wallet-owned lease](https://github.com/dashpay/platform/pull/6014) — ⚠ merge conflict · ✋ changes requested · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6549 feat(platform-wallet): send a shielded tip against a confirmed spend plan](https://github.com/dashpay/platform/pull/6549) — 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-stale"></a>
#### Stale (7)
- [dashpay/platform#5930 feat(platform-wallet): record the payment intent of external asset locks](https://github.com/dashpay/platform/pull/5930) — 12 unresolved (12 bot) · 19 days stale · ✋ changes requested · 🐢 targets feat/platform-wallet-asset-lock-recipients-store · areas: rs-platform-wallet, rs-platform-wallet-ffi
  - Top thread: "✅ **Resolved** at \`a2ed9e10\`; see the replies below." — 19 days old
- [dashpay/platform#6273 feat(kotlin-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6273) — 10 unresolved (10 bot) · 12 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: kotlin-sdk, sdk-parity
  - Top thread: "🔴 Blocking: The Android wallet database cannot open after upgrading from the published 5.1 dev SDKs**" — 12 days old
- [dashpay/platform#6139 feat(swift-sdk): top up someone else's identity from the Core balance](https://github.com/dashpay/platform/pull/6139) — 7 unresolved (7 bot) · 14 days stale · ⚠ merge conflict · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: swift-sdk, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`a242c339\`; see the replies below." — 14 days old
- [dashpay/platform#6272 feat(swift-sdk): persist and resume the Platform addresses an external asset lock pays](https://github.com/dashpay/platform/pull/6272) — 6 unresolved (6 bot) · 12 days stale · ⚠ merge conflict · ✋ changes requested · 📝 draft · 🐢 targets feat/platform-wallet-asset-lock-intent · areas: swift-sdk, kotlin-sdk, sdk-parity
  - Top thread: "✅ **Resolved** at \`c154235e\`; see the replies below." — 12 days old
- [dashpay/platform#6519 feat(platform-wallet)!: store the Platform-address recipients of an asset lock](https://github.com/dashpay/platform/pull/6519) — 6 unresolved (6 bot) · 2 days stale · 🐢 targets HashEngineering/platform-wallet-top-up-someone-elses-identity-fr · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage
  - Top thread: "✅ **Resolved** at \`6bda1ff0\`; see the replies below." — 2 days old
- [dashpay/platform#5589 feat(platform-wallet-ffi)!: let hosts reset an outbound contact account's pool and keep its request digest](https://github.com/dashpay/platform/pull/5589) — 🔴 CI failing · 📝 draft · 🐢 targets fix/contact-rebuild-keeps-pool · areas: rs-platform-wallet-ffi, swift-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5590 feat(kotlin-sdk)!: reset an outbound contact account's pool and keep its request digest on Android](https://github.com/dashpay/platform/pull/5590) — 🔴 CI failing · 📝 draft · 🐢 targets fix/contact-rebuild-ffi-swift · areas: kotlin-sdk, sdk-parity · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="romchornyi-clean"></a>
#### Clean (2)
- [dashpay/platform#6530 feat(platform-wallet)!: refuse an asset lock whose fee is above the approved one](https://github.com/dashpay/platform/pull/6530) — ⚠ merge conflict · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk, sdk-parity · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1611 feat(dash-spv): log whether each broadcast gets an InstantSend lock](https://github.com/dashpay/rust-dashcore/pull/1611) — areas: dash-spv · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="romchornyi-ready-for-review"></a>
#### Ready for Review (2)
- [dashpay/platform#6611 fix(sdk): read the info of a platform address of any type from Swift and Kotlin](https://github.com/dashpay/platform/pull/6611) — by @QuantumExplorer · areas: swift-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 232f68bcd4c7e7a4ca2901e1bab20ea816825637
- [dashpay/platform#6612 feat: show where the emergency switches stand in the Swift and Kotlin example apps](https://github.com/dashpay/platform/pull/6612) — by @QuantumExplorer · areas: dpp, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed a17e782bf0f9d46583cf9f01704bdeb1c613a7bb

<a id="ktechmidas"></a>
### @ktechmidas
<a id="ktechmidas-open"></a>
#### Open (6)
- [dashpay/platform#5188 ci: tolerate optional S3 cache export outages on chore/bump-rust-dashcore-secp-033](https://github.com/dashpay/platform/pull/5188) — 1 unresolved (1 bot) · 69 days stale · 🐢 targets chore/bump-rust-dashcore-secp-033 · areas: github
  - Top thread: "🟡 Suggestion: New regression tests are not executed by any CI workflow on this branch**" — 69 days old
- [dashpay/platform#6018 ci: move CI Docker images from ECR to GHCR (saves about $265 a month)](https://github.com/dashpay/platform/pull/6018) — 1 unresolved (1 CodeRabbit) · 8 days stale · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 8 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
- [dashpay/platform#5186 ci: tolerate optional S3 cache export outages on v5.0-dev](https://github.com/dashpay/platform/pull/5186) — 🔴 CI failing · 🐢 targets v6.0-dev · areas: github · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 843052c2dce26a80065c15b1219bbc8211264161
- [dashpay/platform#5198 ci: bound default Binaryen optimizer threads in NPM builds](https://github.com/dashpay/platform/pull/5198) — 🐢 targets v6.0-dev · areas: github · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 23b41b477bc038965b686b4a75412b1c21fc6d98
- [dashpay/platform#5205 fix(release): install verified cargo-binstall binary directly](https://github.com/dashpay/platform/pull/5205) — 🐢 targets v6.0-dev · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 8a8ac2c788b5338416e18045001d9115ba3ac80a
- [dashpay/platform#5866 feat(dashmate): clean up historical Docker images after updates](https://github.com/dashpay/platform/pull/5866) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dashmate · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="ktechmidas-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#5866 feat(dashmate): clean up historical Docker images after updates](https://github.com/dashpay/platform/pull/5866) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dashmate · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="ktechmidas-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#6018 ci: move CI Docker images from ECR to GHCR (saves about $265 a month)](https://github.com/dashpay/platform/pull/6018) — 1 unresolved (1 CodeRabbit) · 8 days stale · areas: github, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 8 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them

<a id="ktechmidas-changes-requested"></a>
#### Changes Requested (1)
- [dashpay/platform#5866 feat(dashmate): clean up historical Docker images after updates](https://github.com/dashpay/platform/pull/5866) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · areas: dashmate · Policy: waiting-author
  - Blocker: Author response is required after the latest human objection

<a id="ktechmidas-stale"></a>
#### Stale (4)
- [dashpay/platform#5188 ci: tolerate optional S3 cache export outages on chore/bump-rust-dashcore-secp-033](https://github.com/dashpay/platform/pull/5188) — 1 unresolved (1 bot) · 69 days stale · 🐢 targets chore/bump-rust-dashcore-secp-033 · areas: github
  - Top thread: "🟡 Suggestion: New regression tests are not executed by any CI workflow on this branch**" — 69 days old
- [dashpay/platform#5186 ci: tolerate optional S3 cache export outages on v5.0-dev](https://github.com/dashpay/platform/pull/5186) — 🔴 CI failing · 🐢 targets v6.0-dev · areas: github · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 843052c2dce26a80065c15b1219bbc8211264161
- [dashpay/platform#5198 ci: bound default Binaryen optimizer threads in NPM builds](https://github.com/dashpay/platform/pull/5198) — 🐢 targets v6.0-dev · areas: github · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 23b41b477bc038965b686b4a75412b1c21fc6d98
- [dashpay/platform#5205 fix(release): install verified cargo-binstall binary directly](https://github.com/dashpay/platform/pull/5205) — 🐢 targets v6.0-dev · areas: fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 8a8ac2c788b5338416e18045001d9115ba3ac80a

<a id="ktechmidas-ready-for-review"></a>
#### Ready for Review (3)
- [dashpay/platform#6300 feat(dashmate): report nodes not restarted on the installed dashmate in doctor](https://github.com/dashpay/platform/pull/6300) — by @shumkov · areas: dashmate · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 8babaf256a89546b92316ec4baf0b2ad4c4c7019
- [dashpay/platform#6601 feat: show where the emergency switches stand in dashmate status](https://github.com/dashpay/platform/pull/6601) — by @QuantumExplorer · areas: rs-drive-abci, dpp, dashmate, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed ffe4b3e20de29d2bdf447a821144ff5fa4217b83
- [dashpay/rust-dashcore#1583 ci: drop the hand-written CI test groups](https://github.com/dashpay/rust-dashcore/pull/1583) — by @ZocoLini · areas: github, fallback · Policy: too-many-open-prs
  - Blocker: Human review is still required; automatic reviewer requests are paused until a review slot is available
  - Blocker: Proceeded without coderabbitai: it reported a rate limit and did not return

<a id="thepastaclaw"></a>
### @thepastaclaw
<a id="thepastaclaw-open"></a>
#### Open (1)
- [dashpay/platform#5581 feat(platform): add proof-backed asset lock outpoint query](https://github.com/dashpay/platform/pull/5581) — 5 unresolved (5 CodeRabbit) · 6 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-dapi, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 6 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="thepastaclaw-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#5581 feat(platform): add proof-backed asset lock outpoint query](https://github.com/dashpay/platform/pull/5581) — 5 unresolved (5 CodeRabbit) · 6 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-dapi, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 6 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="thepastaclaw-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#5581 feat(platform): add proof-backed asset lock outpoint query](https://github.com/dashpay/platform/pull/5581) — 5 unresolved (5 CodeRabbit) · 6 days stale · ⚠ merge conflict · 🔴 CI failing · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rust-sdk, rust-dapi, sdk-parity, fallback · Policy: waiting-author
  - Top thread: "&lt;picture&gt;&lt;img src="https://storage.googleapis.com/coderabbit_public_assets/review-comment-icons-v1/amber-16.svg" width="…" — 6 days old
  - Blocker: coderabbitai left review threads unresolved; resolve them
  - Blocker: thepastaclaw left review threads unresolved; resolve them

<a id="pastapastapasta"></a>
### @PastaPastaPasta
<a id="pastapastapasta-open"></a>
#### Open (39)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state (protocol v15)](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 63 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 63 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6370 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/6370) — 10 unresolved (10 bot) · 9 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive-abci, fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/platform/issues/6374) at \`d3ed…" — 9 days old
- [dashpay/platform#5786 feat(sdk): tri-state quorum lookups, bounded funding retries and a DPNS contest policy in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5786) — 3 unresolved (3 bot) · 30 days stale · ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-platform-wallet, rust-sdk, js-wasm-sdk, fallback · Policy: draft
  - Top thread: "✅ **Resolved** at \`e46d43eb\`; see the replies below." — 30 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — 1 unresolved (1 bot) · 61 days stale · 📝 draft · areas: github, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Correct the claim that PV13 reaches the V0 proof decoder**" — 61 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 9 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 9 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 8 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 8 days old
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — 1 unresolved (1 bot) · 1 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Top thread: "✅ **Resolved** at \`c21a2354\`; see the replies below." — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1090 perf(lignindb): log 24 to 30% fewer bytes per transition, within the accept in every phase](https://github.com/dashpay/grovedb/pull/1090) — 🐢 targets perf/lignindb-hillclimb · areas: fallback
- [dashpay/platform#5289 feat(sdk)!: optional BIP-39 passphrase through the mnemonic resolver and wallet creation](https://github.com/dashpay/platform/pull/5289) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi, kotlin-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5292 feat(dashmate): state sync configuration for tenderdash and drive snapshots](https://github.com/dashpay/platform/pull/5292) — ⚠ merge conflict · 📝 draft · 🐢 targets v5.3-dev · areas: dashmate · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5475 feat(sdk): forward DashPay profiles, invitations and masternode voting in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5475) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5610 perf(sdk): verify each block's signature once instead of on every proved response](https://github.com/dashpay/platform/pull/5610) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5784 fix(platform-wallet): export AssetLockBuildAmount](https://github.com/dashpay/platform/pull/5784) — 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5792 fix(platform-wallet): persist coins a block's re-scan credits](https://github.com/dashpay/platform/pull/5792) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5802 fix(platform-wallet-storage): don't look for or count non-funds used addresses as unresolved](https://github.com/dashpay/platform/pull/5802) — ⚠ merge conflict · 📝 draft · areas: wallet-storage, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6042 feat(platform-wallet-ffi): prefetch shielded spend anchors when a send screen opens](https://github.com/dashpay/platform/pull/6042) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6257 fix(platform-wallet)!: allow one live shielded store per file](https://github.com/dashpay/platform/pull/6257) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6258 feat(platform-wallet): fund platform addresses from a shielded lock's remaining value](https://github.com/dashpay/platform/pull/6258) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6259 fix(platform-wallet-storage): restore only InstantSend locks stored as verified](https://github.com/dashpay/platform/pull/6259) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6260 fix(platform-wallet): keep a sync pass off wallets removed, re-keyed or cleared after its list](https://github.com/dashpay/platform/pull/6260) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6264 fix(platform-wallet-storage): keep a DashPay contact payable after it rotates its payment xpub](https://github.com/dashpay/platform/pull/6264) — 📝 draft · 🐢 targets fix/storage-verified-instant-locks · areas: wallet-storage
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6266 feat(platform-wallet): ask the dispatch hook to admit each shielded re-broadcast](https://github.com/dashpay/platform/pull/6266) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-hook · areas: rs-platform-wallet
- [dashpay/platform#6269 fix(platform-wallet): forward the dismissal and sweep calls](https://github.com/dashpay/platform/pull/6269) — ⚠ merge conflict · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6270 fix(platform-wallet)!: release the wallet's store on shutdown](https://github.com/dashpay/platform/pull/6270) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6271 feat(platform-wallet): spend shielded notes with a caller-held keyset](https://github.com/dashpay/platform/pull/6271) — 📝 draft · 🐢 targets feat/platform-wallet-shielded-dispatch-admit · areas: rs-platform-wallet
- [dashpay/platform#6285 feat(drive): choose GroveDB's storage engine by configuration](https://github.com/dashpay/platform/pull/6285) — 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, rust-sdk, rust-sdk-ffi, dashmate, rust-dapi, kotlin-sdk, sdk-parity, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6293 feat(platform-wallet-storage): persist the wallet's dismissed transactions](https://github.com/dashpay/platform/pull/6293) — 📝 draft · 🐢 targets fix/storage-verified-instant-locks · areas: rs-platform-wallet, wallet-storage
- [dashpay/platform#6302 fix(platform-wallet): store key-wallet's dismissals and restore them on load](https://github.com/dashpay/platform/pull/6302) — 📝 draft · 🐢 targets integration/dashwallet-desktop-6 · areas: rs-platform-wallet, wallet-storage
- [dashpay/rust-dashcore#1509 feat(key-wallet): add \`Signer::approve_inputs\`](https://github.com/dashpay/rust-dashcore/pull/1509) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: skipped by @PastaPastaPasta
- [dashpay/rust-dashcore#1512 feat(dash-spv): opt-in mempool relay while filters still sync](https://github.com/dashpay/rust-dashcore/pull/1512) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1516 fix(dash-spv): look at the mempool again when the wallets change](https://github.com/dashpay/rust-dashcore/pull/1516) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1518 feat(key-wallet)!: dismissed transactions stay out until settled](https://github.com/dashpay/rust-dashcore/pull/1518) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1519 fix(key-wallet): credit again a swept loser's coins only it spent](https://github.com/dashpay/rust-dashcore/pull/1519) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1520 fix(key-wallet-manager): keep a conflict for its ChainLock](https://github.com/dashpay/rust-dashcore/pull/1520) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1522 feat(key-wallet-manager)!: report dismissal changes for persistence](https://github.com/dashpay/rust-dashcore/pull/1522) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1523 fix(key-wallet): a pending spend needs its owner's signature](https://github.com/dashpay/rust-dashcore/pull/1523) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-ready-for-human"></a>
#### Ready for human (2)
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — 1 unresolved (1 bot) · 1 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Top thread: "✅ **Resolved** at \`c21a2354\`; see the replies below." — 1 days old
  - Blocker: Human approval or objection resolution is required
- [dashpay/rust-dashcore#1509 feat(key-wallet): add \`Signer::approve_inputs\`](https://github.com/dashpay/rust-dashcore/pull/1509) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: skipped by @PastaPastaPasta

<a id="pastapastapasta-unresolved-comments"></a>
#### Unresolved Comments (1)
- [dashpay/platform#5934 fix(platform-wallet): own the shielded coordinator and wipe host rows inside Clear](https://github.com/dashpay/platform/pull/5934) — 1 unresolved (1 bot) · 1 days stale · areas: rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, kotlin-sdk · Policy: ready-for-human
  - Top thread: "✅ **Resolved** at \`c21a2354\`; see the replies below." — 1 days old
  - Blocker: Human approval or objection resolution is required

<a id="pastapastapasta-draft"></a>
#### Draft (25)
- [dashpay/platform#5786 feat(sdk): tri-state quorum lookups, bounded funding retries and a DPNS contest policy in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5786) — 3 unresolved (3 bot) · 30 days stale · ⚠ merge conflict · 📝 draft · areas: rs-drive, rs-platform-wallet, rust-sdk, js-wasm-sdk, fallback · Policy: draft
  - Top thread: "✅ **Resolved** at \`e46d43eb\`; see the replies below." — 30 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4965 test(sdk): cargo-fuzz harness over drive-proof-verifier FromProof](https://github.com/dashpay/platform/pull/4965) — 1 unresolved (1 bot) · 61 days stale · 📝 draft · areas: github, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Correct the claim that PV13 reaches the V0 proof decoder**" — 61 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1007 build(deps)!: use dashpay/orchard with the faster prover](https://github.com/dashpay/grovedb/pull/1007) — 🔴 CI failing · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/grovedb#1054 feat: LigninDB storage engine (tracking, do not merge)](https://github.com/dashpay/grovedb/pull/1054) — 📝 draft · areas: github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5289 feat(sdk)!: optional BIP-39 passphrase through the mnemonic resolver and wallet creation](https://github.com/dashpay/platform/pull/5289) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk-ffi, kotlin-sdk · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5475 feat(sdk): forward DashPay profiles, invitations and masternode voting in dash-sdk-cxx](https://github.com/dashpay/platform/pull/5475) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, rust-sdk, github, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5610 perf(sdk): verify each block's signature once instead of on every proved response](https://github.com/dashpay/platform/pull/5610) — ⚠ merge conflict · 📝 draft · areas: fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5784 fix(platform-wallet): export AssetLockBuildAmount](https://github.com/dashpay/platform/pull/5784) — 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5792 fix(platform-wallet): persist coins a block's re-scan credits](https://github.com/dashpay/platform/pull/5792) — ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#5802 fix(platform-wallet-storage): don't look for or count non-funds used addresses as unresolved](https://github.com/dashpay/platform/pull/5802) — ⚠ merge conflict · 📝 draft · areas: wallet-storage, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6042 feat(platform-wallet-ffi): prefetch shielded spend anchors when a send screen opens](https://github.com/dashpay/platform/pull/6042) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, rust-sdk, rust-sdk-ffi, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6257 fix(platform-wallet)!: allow one live shielded store per file](https://github.com/dashpay/platform/pull/6257) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6258 feat(platform-wallet): fund platform addresses from a shielded lock's remaining value](https://github.com/dashpay/platform/pull/6258) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6259 fix(platform-wallet-storage): restore only InstantSend locks stored as verified](https://github.com/dashpay/platform/pull/6259) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6260 fix(platform-wallet): keep a sync pass off wallets removed, re-keyed or cleared after its list](https://github.com/dashpay/platform/pull/6260) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6265 feat(platform-wallet): let a host see and refuse each shielded note spend before its broadcast](https://github.com/dashpay/platform/pull/6265) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6269 fix(platform-wallet): forward the dismissal and sweep calls](https://github.com/dashpay/platform/pull/6269) — ⚠ merge conflict · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, wallet-storage, swift-sdk, js-wasm-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6270 fix(platform-wallet)!: release the wallet's store on shutdown](https://github.com/dashpay/platform/pull/6270) — ⚠ merge conflict · 📝 draft · areas: rs-platform-wallet, wallet-storage · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1512 feat(dash-spv): opt-in mempool relay while filters still sync](https://github.com/dashpay/rust-dashcore/pull/1512) — ⚠ merge conflict · 📝 draft · areas: dash-spv · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1516 fix(dash-spv): look at the mempool again when the wallets change](https://github.com/dashpay/rust-dashcore/pull/1516) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1518 feat(key-wallet)!: dismissed transactions stay out until settled](https://github.com/dashpay/rust-dashcore/pull/1518) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1519 fix(key-wallet): credit again a swept loser's coins only it spent](https://github.com/dashpay/rust-dashcore/pull/1519) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1520 fix(key-wallet-manager): keep a conflict for its ChainLock](https://github.com/dashpay/rust-dashcore/pull/1520) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1522 feat(key-wallet-manager)!: report dismissal changes for persistence](https://github.com/dashpay/rust-dashcore/pull/1522) — ⚠ merge conflict · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/rust-dashcore#1523 fix(key-wallet): a pending spend needs its owner's signature](https://github.com/dashpay/rust-dashcore/pull/1523) — ⚠ merge conflict · 🔴 CI failing · 📝 draft · areas: dash-spv, key-wallet, key-wallet-manager, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="pastapastapasta-stale"></a>
#### Stale (12)
- [dashpay/platform#4648 feat(drive-abci)!: state sync via ABCI snapshots with reduced platform state (protocol v15)](https://github.com/dashpay/platform/pull/4648) — 8 unresolved (8 bot) · 63 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · 🐢 targets v5.3-dev · areas: rs-drive, rs-drive-abci, dpp, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Continue the restored target through consensus and a restart**" — 63 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#6370 feat(drive-abci): replay without a Core node, with a report of every block](https://github.com/dashpay/platform/pull/6370) — 10 unresolved (10 bot) · 9 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive-abci, fallback
  - Top thread: "⏭️ **Deferred** (maintainer decision; not blocking; tracked in https://github.com/dashpay/platform/issues/6374) at \`d3ed…" — 9 days old
- [dashpay/platform#6356 feat(drive-abci): shadow mode, a second database on the other storage engine](https://github.com/dashpay/platform/pull/6356) — 1 unresolved (1 bot) · 9 days stale · 🐢 targets feat/lignindb-engine · areas: rs-drive, rs-drive-abci
  - Top thread: "🟡 Suggestion: Shadow-enabled strategy tests leak every shadow Platform until process exit**" — 9 days old
- [dashpay/grovedb#1091 perf(lignindb): ~20% fewer page reads per transition; warm point get ~5% slower (gate flag)](https://github.com/dashpay/grovedb/pull/1091) — 1 unresolved (1 bot) · 8 days stale · 🐢 targets perf/lignindb-hillclimb · areas: fallback
  - Top thread: "🟡 Suggestion: Reacquiring the last listed value leaves a stale high-water mark**" — 8 days old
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

<a id="pastapastapasta-clean"></a>
#### Clean (1)
- [dashpay/rust-dashcore#1509 feat(key-wallet): add \`Signer::approve_inputs\`](https://github.com/dashpay/rust-dashcore/pull/1509) — areas: key-wallet · Policy: ready-for-human
  - Blocker: Human approval or objection resolution is required
  - Blocker: Proceeded without coderabbitai: skipped by @PastaPastaPasta

<a id="dcg-claude"></a>
### @DCG-Claude
<a id="dcg-claude-open"></a>
#### Open (3)
- [dashpay/platform#4794 feat: pin contract configuration vectors and mirror them in wasm-dpp2 and the sdk ffi](https://github.com/dashpay/platform/pull/4794) — ⚠ merge conflict · 🔴 CI failing · areas: dpp, rust-sdk-ffi, fallback · Policy: waiting-build
  - Blocker: The build must pass before a human is asked
- [dashpay/platform#4934 docs: correct the smart-contract target, version counts, transition list and mobile sdk availability](https://github.com/dashpay/platform/pull/4934) — 📝 draft · 🐢 targets v6.0-dev · areas: swift-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4938 docs(platform): distinguish current-state proofs, stored receipts and execution result text](https://github.com/dashpay/platform/pull/4938) — 📝 draft · 🐢 targets v6.0-dev · areas: dpp, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="dcg-claude-needs-action"></a>
#### Needs action (1)
- [dashpay/platform#4794 feat: pin contract configuration vectors and mirror them in wasm-dpp2 and the sdk ffi](https://github.com/dashpay/platform/pull/4794) — ⚠ merge conflict · 🔴 CI failing · areas: dpp, rust-sdk-ffi, fallback · Policy: waiting-build
  - Blocker: The build must pass before a human is asked

<a id="dcg-claude-ci-failing"></a>
#### CI Failing (1)
- [dashpay/platform#4794 feat: pin contract configuration vectors and mirror them in wasm-dpp2 and the sdk ffi](https://github.com/dashpay/platform/pull/4794) — ⚠ merge conflict · 🔴 CI failing · areas: dpp, rust-sdk-ffi, fallback · Policy: waiting-build
  - Blocker: The build must pass before a human is asked

<a id="dcg-claude-stale"></a>
#### Stale (2)
- [dashpay/platform#4934 docs: correct the smart-contract target, version counts, transition list and mobile sdk availability](https://github.com/dashpay/platform/pull/4934) — 📝 draft · 🐢 targets v6.0-dev · areas: swift-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4938 docs(platform): distinguish current-state proofs, stored receipts and execution result text](https://github.com/dashpay/platform/pull/4938) — 📝 draft · 🐢 targets v6.0-dev · areas: dpp, rust-sdk, fallback · Policy: draft
  - Blocker: Draft PR does not occupy a review slot

<a id="llbartekll"></a>
### @llbartekll
<a id="llbartekll-open"></a>
#### Open (1)
- [dashpay/platform#6509 feat(platform-wallet): buy a token straight into its shielded pool](https://github.com/dashpay/platform/pull/6509) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="llbartekll-ci-failing"></a>
#### CI Failing (1)
- [dashpay/platform#6509 feat(platform-wallet): buy a token straight into its shielded pool](https://github.com/dashpay/platform/pull/6509) — 🔴 CI failing · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, sdk-parity · Policy: waiting-author
  - Blocker: thepastaclaw requested changes on this head; dismiss the review or push a fix

<a id="llbartekll-ready-for-review"></a>
#### Ready for Review (2)
- [dashpay/platform#6611 fix(sdk): read the info of a platform address of any type from Swift and Kotlin](https://github.com/dashpay/platform/pull/6611) — by @QuantumExplorer · areas: swift-sdk, rust-sdk-ffi, kotlin-sdk, sdk-parity · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed 232f68bcd4c7e7a4ca2901e1bab20ea816825637
- [dashpay/platform#6612 feat: show where the emergency switches stand in the Swift and Kotlin example apps](https://github.com/dashpay/platform/pull/6612) — by @QuantumExplorer · areas: dpp, swift-sdk, rust-sdk, rust-sdk-ffi, js-wasm-sdk, kotlin-sdk, sdk-parity, fallback · Policy: waiting-self-review
  - Blocker: Author must post /self-reviewed a17e782bf0f9d46583cf9f01704bdeb1c613a7bb

<a id="bfoss765"></a>
### @bfoss765
<a id="bfoss765-open"></a>
#### Open (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 98 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 98 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 98 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 98 days old
  - Blocker: Draft PR does not occupy a review slot

<a id="bfoss765-draft"></a>
#### Draft (2)
- [dashpay/platform#4313 feat(kotlin-sdk): one-time Orchard key shielded-invite API (inviter + claim)](https://github.com/dashpay/platform/pull/4313) — 6 unresolved (6 bot) · 98 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: rs-platform-wallet, rs-platform-wallet-ffi, swift-sdk, kotlin-sdk · Policy: draft
  - Top thread: "✅ **Resolved** at \`eccc65fa\`; see the replies below." — 98 days old
  - Blocker: Draft PR does not occupy a review slot
- [dashpay/platform#4312 feat(platform-wallet): multi-output shielded transfers + output-aware fee predictor](https://github.com/dashpay/platform/pull/4312) — 1 unresolved (1 bot) · 98 days stale · ⚠ merge conflict · ✋ changes requested · 🔴 CI failing · 📝 draft · areas: dpp, rs-platform-wallet, rs-platform-wallet-ffi, kotlin-sdk, fallback · Policy: draft
  - Top thread: "🟡 Suggestion: Keep envelope-aware action counting behind the crate boundary**" — 98 days old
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
