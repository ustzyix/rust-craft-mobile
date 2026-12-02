# Branch Management Guide

Repository: `ustzyix/rust-craft-mobile`
Default branch: `main`

Last reviewed: 2026-12-01 (PR #10 merged; exact-commit post-merge CI and device regression passed; PR #11 Draft opened)

## Current branch rules

1. `main` is the only integration/stable branch. Do not commit application code directly to it.
2. Create exactly one short-lived feature branch for one task or PR. Use the pattern:
   `feat/phase-<phase>-<short-task-name>` or `fix/<short-task-name>`.
3. Keep application changes in a Draft PR while implementation and tests are in progress.
4. Keep one active implementation branch for the current task. Do not create a second branch for the same task unless the first is explicitly superseded.
5. Once a PR is merged, its feature branch is no longer an active development branch and should be deleted after verifying:
   - PR is merged (not merely closed).
   - Merge commit is on `main`.
   - Post-merge CI for the exact merge commit succeeded.
   - Required artifacts/evidence have been retained in the PR, workflow run, and roadmap.
6. Never delete `main`, a branch attached to an open PR, an unmerged branch, or a branch whose work has not been confirmed integrated.
7. Before deleting any branch, compare it with `main` and inspect its PR state. A branch that is only behind `main` with zero unique commits is a cleanup candidate only when its PR is confirmed merged.
8. Branch deletion does not delete the PR, commits already reachable from `main`, workflow runs, or artifacts. Keep the PR and CI evidence as the permanent record.

## Branch naming and lifecycle

```text
main
  └── feat/phase-<phase>-<task>
        └── Draft PR
              ├── implement + tests + CI + device validation as applicable
              ├── Ready for review (notify user with exact SHA and evidence)
              ├── explicit user approval required
              ├── merge
              ├── verify post-merge CI on exact merge SHA
              └── delete feature branch
```

## Branch inventory reviewed on 2026-12-01

| Branch | State | Decision |
|---|---|---|
| `main` | Default branch | KEEP |
| `feat/phase-2-chunk-mesh-generation` | PR #5 merged; exact merge-SHA CI passed; squash branch retains 3 graph-ahead commits | KEEP pending safe cleanup review |
| `feat/developer-diagnostics-apk` | PR #2 merged; branch has zero commits ahead of main | DELETE CANDIDATE |
| `feat/phase-2-terrain-generation` | PR #4 merged; branch has zero commits ahead of main | DELETE CANDIDATE |
| `feat/phase-2-voxel-foundation` | PR #3 merged; branch has zero commits ahead of main | DELETE CANDIDATE |
| `fix/phase-1-apk-build` | PR #1 merged; branch has zero commits ahead of main | DELETE CANDIDATE |

The previously listed four delete candidates are fully merged historical branches. PR #5 is merged and its post-merge CI has passed. However, because PR #5 used squash merge, the source branch still reports 3 graph-ahead commits relative to `main`. The `src/lib.rs` and `src/mesh.rs` file blobs were checked and match `main` exactly; the safe-cleanup workflow preserves any branch with commits ahead of `main`. Keep this branch until the cleanup workflow is safely adapted or a supported direct delete action is available.

## Current PR #5 CI evidence

- PR: https://github.com/ustzyix/rust-craft-mobile/pull/5
- Branch: `feat/phase-2-chunk-mesh-generation`
- Head SHA: `dd3345e1ae1ae73796fb9f1f0abb97516020f907`
- Workflow run: https://github.com/ustzyix/rust-craft-mobile/actions/runs/46664312984
- Run ID: `46664312984`, run #47, conclusion: `success`
- Job: `build-apks`, ID `142701956455`, conclusion: `success`
- Host Rust tests, Normal APK, Developer APK, APK verification, and artifact upload all succeeded.
- Artifact: `rust-craft-android-apks`, ID `15494414751`, 32,962,826 bytes, SHA-256 `eada9ecfc0d6e82e165cc9081fce024ffeebc486daa91eb5d01f7ebd765e9a12`, expires 2027-03-01.
- PR #5 is closed and merged; the exact merged source head is `d1f79df9ebc2a16ae76738b2ebd586592282241d`.

## Routine for future cleanup

At the start/end of a milestone:
1. List all remote branches.
2. Map every non-main branch to its PR.
3. Preserve branches for open PRs and unmerged work.
4. Mark merged branches as cleanup candidates only after checking merge SHA and post-merge CI.
5. Delete only verified merged branches; record the remaining active branch and its PR here.
6. Keep this file and `ROADMAP.md` synchronized.

## Owner-confirmed automated cleanup

The repository includes `.github/workflows/safe-branch-cleanup.yml` (introduced by the Safe Branch Cleanup PR).

After that workflow is merged to `main`, the repository owner can invoke it by posting an exact command as a GitHub issue/PR comment:

- `/branch-cleanup preview` — read-only audit; no refs are deleted.
- `/branch-cleanup confirm` — re-runs every safety check and deletes only eligible branches.

The workflow accepts commands only from the repository owner. It preserves `main`, branches with open PRs, branches whose current head does not match the head of a merged PR, branches with commits ahead of `main`, and branches without a successful post-merge `Build Android APKs` run on the exact merge commit. It reports deleted and preserved branches in a comment on the same issue/PR.

Required repository setting: Settings → Actions → General → Workflow permissions → **Read and write permissions**. The workflow itself narrows its token to `contents: write`, `pull-requests: read`, `actions: read`, and `issues: write`. Do not grant repository Admin permission or add a personal access token.

The first run after merging the workflow should be `/branch-cleanup preview`. Review the report before issuing `/branch-cleanup confirm`.


## Verified branch cleanup — 2026-12-01

- [x] Preview Run `46671734723` completed successfully on `main` SHA `8dd9c5bb3049b4e056977c5133ec4153f844d783`; Job `142728502942` passed.
- [x] Preview identified seven eligible merged branches and preserved the active `feat/phase-2-chunk-mesh-generation` branch because PR #5 is open.
- [x] Following explicit owner approval, `/branch-cleanup confirm` was posted as comment `7314974130` on PR #5.
- [x] Confirm Run `46672459696` completed successfully; Job `142731115526` passed.
- [x] Deleted seven verified historical branches: `feat/developer-diagnostics-apk` (PR #2), `feat/ops-safe-branch-cleanup` (PR #6), `feat/phase-2-terrain-generation` (PR #4), `feat/phase-2-voxel-foundation` (PR #3), `fix/branch-cleanup-job-summary` (PR #8), `fix/branch-cleanup-rest-comment` (PR #7), and `fix/phase-1-apk-build` (PR #1).
- [x] Post-cleanup branch inventory verified through GitHub API: only `main` and `feat/phase-2-chunk-mesh-generation` remain.
- [x] PRs, merged commits on `main`, workflow runs, and artifacts remain available as audit evidence.
- [ ] Hardening follow-up: make `/branch-cleanup confirm` revalidate the merged PR head, zero-ahead comparison, and successful post-merge CI immediately before each deletion, not only branch SHA and open-PR state. Until hardened, retain owner-only invocation and preview-first procedure.

Current inventory: `main` (KEEP), `feat/phase-2-chunk-mesh-generation` (KEEP temporarily — PR #5 squash merge leaves 3 graph-ahead commits; do not bypass cleanup guard), and `feat/phase-2-terrain-renderer` (PR #9 merged; retain until exact merge-SHA post-merge CI passes and cleanup safety checks pass).


## PR #5 merge and branch status — 2026-12-01

- [x] PR #5 was changed from Draft to Ready for review after readiness verification.
- [x] User explicitly approved PR #5; it was squash-merged.
- [x] PR #5: https://github.com/ustzyix/rust-craft-mobile/pull/5
- [x] Source head: `d1f79df9ebc2a16ae76738b2ebd586592282241d`.
- [x] Merge commit / `main` head: `4d442d06390b09c46b8029d8272fe6eab68a2344`.
- [x] Pre-merge CI Run `46674023675` passed; 20/20 Rust tests; both APK variants built and verified; device regression passed.
- [x] Post-merge main CI Run `46676019626`, Job `142743954954`, completed successfully on exact merge SHA `4d442d06390b09c46b8029d8272fe6eab68a2344`.
- [x] All workflow steps passed, including host tests, both APK builds, APK verification, and artifact upload.
- [x] Artifact ID `15503740812`, 32,962,741 bytes, SHA-256 `9b4c3d07ee896f47d85a0077f9379409a560c8234e26620c558af91a3dd62789`.
- [x] Verified the `src/lib.rs` and `src/mesh.rs` blobs on the feature branch match `main` exactly.
- [ ] Branch deletion is deferred: `main...feat/phase-2-chunk-mesh-generation` reports 3 commits ahead because the PR was squash-merged. The repository's safe-cleanup workflow is explicitly designed to preserve ahead branches, and the current GitHub connection exposes no direct branch-delete action. Do not bypass the safety guard.
- [ ] Expected next active task: Bevy renderer integration for CPU-side chunk meshes, on a new isolated feature branch and Draft PR.

Current branch status: `main` at the post-merge integration line (subsequent documentation commits are recorded separately); PR #5 is merged and post-merge CI passed. Its source branch is retained temporarily pending a safe cleanup path.


## PR #9 — Renderer Integration — merged 2026-12-01

- [x] Branch: `feat/phase-2-terrain-renderer`.
- [x] PR: https://github.com/ustzyix/rust-craft-mobile/pull/9.
- [x] Base: `main`; branch was created from `main` after documentation commit `f72ecf2e47e2ca611e115fd00968656637ef6a01`.
- [x] Current head SHA at initial CI: `e2468ec2e60b139a7f25aad72902b73cdf7e8061`.
- [x] PR was marked ready for review after device validation; user explicitly approved the merge.
- [x] CI Run `46677202856`, Job `142748249949`, passed on exact PR head `e2468ec2e60b139a7f25aad72902b73cdf7e8061`; 23/23 Rust tests passed, both APKs built and verified.
- [x] Artifact ID `15505395072`, 32,997,898 bytes, SHA-256 `9dc32c248fe07695e912e1872e0c9c759cfba0a5e3b6543da4bf1b4f58a549b2`.
- [x] Physical-device validation passed: terrain Grass/Dirt/Stone visible, Green Cube visible, four touch directions correct, normal launch, no freeze/force-close or visual anomaly. User supplied matching Adreno 640/Vulkan diagnostics log with no observed crash or renderer validation failure.
- [x] Scope: `src/lib.rs` and `src/render.rs`; finite 3×3 surface terrain plus one support layer; no streaming/infinite-world claim.

PR #9 is merged as `561961cc908616b34652d4b7f558aad9fc6303e6`. Its feature branch is no longer active; retain it until the exact merge-SHA post-merge CI succeeds and safe cleanup confirms it is eligible for deletion.


## PR #9 merge and post-merge verification — 2026-12-01

- [x] User explicitly approved squash merge of PR #9.
- [x] PR #9: https://github.com/ustzyix/rust-craft-mobile/pull/9; source branch `feat/phase-2-terrain-renderer`.
- [x] Exact tested source head: `e2468ec2e60b139a7f25aad72902b73cdf7e8061`.
- [x] Merge commit / confirmed `main` head: `561961cc908616b34652d4b7f558aad9fc6303e6`.
- [x] GitHub confirms PR #9 is closed and merged.
- [x] Pre-merge CI Run `46677202856`, Job `142748249949`: success; 23/23 Rust tests; both APKs verified.
- [x] User confirmed all six physical-device checks passed; Developer Diagnostics excerpt reviewed.
- [ ] Post-merge main CI Run `46681613261`, Job `142764220943`, is still running on the exact merge SHA.
- [ ] Keep `feat/phase-2-terrain-renderer` until post-merge CI succeeds and the safe branch-cleanup workflow validates it. Do not delete manually or bypass safeguards.


## PR #9 post-merge verification and PR #10 active branch — 2026-12-01

- [x] PR #9 post-merge Build Android APKs Run `46681613261`, Job `142764220943`, completed with `success` on exact merge SHA `561961cc908616b34652d4b7f558aad9fc6303e6`.
- [x] Post-merge artifact `rust-craft-android-apks`, ID `15505835111`, size 32,997,902 bytes, SHA-256 `1426a7c78de53748ce51b289b9aa4cdee2b3c51fcc92227d135533f9adb69593`, expires 2027-03-01.
- [x] Created isolated branch `feat/phase-2-player-physics` from main SHA `8861c4588c07803c5014433016da10380054a23a`.
- [x] Opened Draft PR #10: https://github.com/ustzyix/rust-craft-mobile/pull/10.
- [x] PR #10 current head at documentation update: `9508963547cf576af12de8a27547f1517fe1b0f4`.
- [x] Scope: swept AABB voxel collision, axis-separated movement, collision flags, gravity and grounded jump core; nine unit tests added.
- [ ] PR #10 CI is pending; do not mark ready or merge before exact-head CI, review, and physical-device validation of the eventual player integration.
- [ ] Retain merged PR #9 feature branch until safe cleanup workflow verifies its exact merge identity, zero-ahead comparison, and successful post-merge CI.


## Authoritative branch inventory — 2026-12-01 (supersedes older snapshots above)

Current remote branch list was checked through the GitHub Branches API:

| Branch | Current head | PR / state | Decision |
|---|---|---|---|
| `main` | `22958f4c003806329e82e2d23eed081dc8aff400` | Integration branch | KEEP |
| `feat/phase-2-player-physics` | `9508963547cf576af12de8a27547f1517fe1b0f4` | PR #10 open, Draft; CI passed | KEEP — active work |
| `feat/phase-2-terrain-renderer` | `e2468ec2e60b139a7f25aad72902b73cdf7e8061` | PR #9 merged | RETAIN pending safe-cleanup eligibility |
| `feat/phase-2-chunk-mesh-generation` | `d1f79df9ebc2a16ae76738b2ebd586592282241d` | PR #5 squash-merged | RETAIN; prior audit found graph-ahead commits |

No other remote branches were returned by the current branch inventory query. Do not delete either retained merged branch manually: use the repository's safe cleanup workflow and its preview-first checks. Do not delete the PR #10 branch while its PR remains open.

## PR #10 current verification snapshot — 2026-12-01

- PR: https://github.com/ustzyix/rust-craft-mobile/pull/10
- Draft state: open; base `main`; source branch `feat/phase-2-player-physics`.
- Exact tested head: `9508963547cf576af12de8a27547f1517fe1b0f4`.
- CI Run: https://github.com/ustzyix/rust-craft-mobile/actions/runs/46683874687 — conclusion `success`.
- Job `build-apks`, ID `142772340618`: all 16 workflow steps succeeded.
- Artifact `rust-craft-android-apks`, ID `15505786750`; SHA-256 `4dce89f5178b1214c9a67527677163bac74a3dce146154ce9d01c80bbd481014`.
- Scope remains physics primitives and kinematic movement core only; no in-scene player, camera controller, joystick, or block interaction.
- User device regression result has not yet been recorded. CI success does not replace device validation or merge approval.


## Project documentation map

- [`ROADMAP.md`](ROADMAP.md) — milestone status, acceptance evidence, and current work.
- [`ARCHITECTURE.md`](ARCHITECTURE.md) — approved target architecture and reference-project/legal boundaries.
- [`ALIGNMENT_AUDIT.md`](ALIGNMENT_AUDIT.md) — evidence-based comparison of the current repository against the target architecture.
- [`MERGE_POLICY.md`](MERGE_POLICY.md) — readiness notification and explicit per-PR merge authorization.


## Current active implementation — PR #11

- [ ] `feat/phase-2-player-controller` — Draft PR [#11](https://github.com/ustzyix/rust-craft-mobile/pull/11), head `b524b27d7a40922ac092b40298579bcbe1503205`.
- Initial commit adds `docs/PLAYER_CONTROLLER_PLAN.md` only; no runtime Player/controller code has been implemented yet.
- Keep the PR Draft while implementing safe Player spawn, physics integration, camera follow, tests, and Android device validation.
- Do not delete the branch or merge the PR until the implementation and evidence are complete and the user explicitly approves.


## Authoritative branch inventory — 2026-12-01 (latest API check)

This snapshot supersedes the older inventory above. The GitHub Branches API returned exactly five remote branches:

| Branch | Current head | PR / state | Decision |
|---|---|---|---|
| `main` | `7a759f267b90ab36d71d707e7601b67ec9dab7d0` | Default integration branch | KEEP |
| `feat/phase-2-player-controller` | `26f3be7076fceb14ec8e6e647d8f8ef981bb9b04` | PR #11 open, Draft; exact-head CI passed | KEEP — active work |
| `feat/phase-2-player-physics` | `9508963547cf576af12de8a27547f1517fe1b0f4` | PR #10 merged | RETAIN until safe-cleanup workflow proves eligibility |
| `feat/phase-2-terrain-renderer` | `e2468ec2e60b139a7f25aad72902b73cdf7e8061` | PR #9 merged | RETAIN until safe-cleanup workflow proves eligibility |
| `feat/phase-2-chunk-mesh-generation` | `d1f79df9ebc2a16ae76738b2ebd586592282241d` | PR #5 squash-merged; graph-ahead commits previously observed | RETAIN; do not bypass safe-cleanup guard |

No branch deletion was performed during this audit. The two older merged feature branches are not automatically safe to delete because squash merges can leave graph-ahead commits. The active PR #11 branch must remain.

## PR #11 latest CI snapshot — 2026-12-01

- Draft PR [#11](https://github.com/ustzyix/rust-craft-mobile/pull/11), exact head `ed9de5fb561f7fde63dc7560c904c606d0c36803`.
- Run [`46691025167`](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46691025167), Job `142798146921`: success; 34/34 Rust tests; both APKs built and verified.
- Artifact ID `15511605512`, SHA-256 `9a91a06b62ef6aba6621fbfab3e978a443c5de78acabad543fd6b1dfae833537`.
- Device regression remains pending; do not mark PR ready or merge based on CI alone.

## Documentation map — expanded

- [`LEVI_LAUNCHER_RESEARCH.md`](LEVI_LAUNCHER_RESEARCH.md) — source-level findings, license notes, and adoption plan for LeviLauncher-Android.
- [`DEVELOPER-DIAGNOSTICS.md`](DEVELOPER-DIAGNOSTICS.md) — Developer APK diagnostics behavior and log location.
- [`PLAYER_CONTROLLER_PLAN.md`](docs/PLAYER_CONTROLLER_PLAN.md) — active PR #11 implementation plan (lives on the feature branch until merged).


## PR #11 input-boundary refactor — 2026-12-01

- Latest branch head: `26f3be7076fceb14ec8e6e647d8f8ef981bb9b04`.
- Exact-head CI Run `46695725771`, Job `142815044691`: success; 35/35 Rust tests; Normal and Developer APKs built and verified.
- Refactor moves keyboard collection to ClientPlugin, passes normalized input through local PlayerInput, and moves visual Transform synchronization to ClientPlugin. Two Query mutability compile errors were caught and corrected before the passing run.
- Artifact ID `15513707472`, SHA-256 `33781e699d8b28b4af8e0f98f36060e9b0e7816c883c86dc3f1b34b3c48db33c`.
- Device validation remains pending. PR #11 remains Draft.


## Merged feature branch comparison — 2026-12-01

Read-only compare against current integration code shows the three historical merged feature branches remain graph-diverged after squash merges:

| Branch | Ahead / behind vs main | Source file comparison | Cleanup decision |
|---|---:|---|---|
| `feat/phase-2-player-physics` | 5 / 15 | `src/lib.rs` and `src/physics.rs` blobs match main exactly | Retain; safe-cleanup workflow still sees graph-ahead commits |
| `feat/phase-2-terrain-renderer` | 3 / 24 | `src/render.rs` matches; `src/lib.rs` is an older snapshot | Retain; do not bypass cleanup guard |
| `feat/phase-2-chunk-mesh-generation` | 3 / 44 | `src/mesh.rs` matches; `src/lib.rs` is an older snapshot | Retain; do not bypass cleanup guard |

No branch was deleted. A future safe-cleanup improvement could recognize merged PRs whose changed source-file blobs are already present on main, but it must preserve a preview/approval gate and must not weaken the current safety checks.


## External research documents — 2026-12-02

| Document | Scope | Source-review level |
|---|---|---|
| [LEVI_LAUNCHER_RESEARCH.md](LEVI_LAUNCHER_RESEARCH.md) | Bedrock package/split handling, resource packs, world tools, provenance | Source-level review with unresolved file rights called out |
| [SMAPI_ANDROID_LAUNCHER_RESEARCH.md](SMAPI_ANDROID_LAUNCHER_RESEARCH.md) | Android package lifecycle, asset/assembly preparation, mod UX, diagnostics | Source-level review; GPL-3.0; no reuse approved |
| [STARLING_RESEARCH.md](STARLING_RESEARCH.md) | Rust/Android game architecture, touch controls, rendering, resource pipeline, diagnostics, tests | Documentation/architecture review only; source not inspected due upstream contribution/license restrictions |

All three are research references, not dependencies. New implementation must be original, tested against our target device and own schemas, and remain on a feature branch/Draft PR until reviewed and explicitly approved. Documentation/status updates may continue directly on main.


## Latest integration and acceptance state — 2026-12-02

- `main` head: `a254c7b1614fae78d2e867f7af71a0e748f5304e`; docs CI Run `46699022199` completed successfully on the exact head.
- Active application branch: `feat/phase-2-player-controller`, head `26f3be7076fceb14ec8e6e647d8f8ef981bb9b04`; Draft PR #11 remains open and unmerged.
- PR #11 exact-head CI Run `46695725771` passed 35/35 Rust tests and both APK build/signature checks. Artifact ID `15513707472`, SHA-256 `33781e699d8b28b4af8e0f98f36060e9b0e7816c883c86dc3f1b34b3c48db33c`.
- Required next gate: physical-device Developer APK test for Player visibility, landing on terrain, camera follow, and stability. No joystick/touch-look controls are claimed.
- Keep application code isolated to feature branches and Draft PRs; do not merge without explicit user approval.


## Authoritative branch inventory and cleanup audit — 2026-12-02

Current GitHub Branches API inventory returned 13 branches total, including main. Current main head: 972fcdd0ec6f6fbc85f3568ea516e69862c30875.

| Branch | Current head | PR / comparison vs main | Decision |
|---|---|---|---|
| main | 972fcdd0ec6f6fbc85f3568ea516e69862c30875 | Default branch | KEEP |
| docs/phase-3-resource-pipeline-plan | 48755e2c9ad03abd3f006f919824b1c501fbeba9 | PR #12 merged; 7 ahead / 2 behind | RETAIN — squash/graph-ahead history |
| feat/phase-2-chunk-mesh-generation | d1f79df9ebc2a16ae76738b2ebd586592282241d | PR #5 merged; 3 ahead / 83 behind | RETAIN — graph-ahead |
| feat/phase-2-player-physics | 9508963547cf576af12de8a27547f1517fe1b0f4 | PR #10 merged; 5 ahead / 54 behind | RETAIN — graph-ahead |
| feat/phase-2-terrain-renderer | e2468ec2e60b139a7f25aad72902b73cdf7e8061 | PR #9 merged; 3 ahead / 63 behind | RETAIN — graph-ahead |
| feat/phase-3-resource-manifest-validator | 63c29f2061e915c6af9806b2f0d04bf365afc43b | PR #13 merged; 3 ahead / 2 behind | RETAIN — graph-ahead |
| feat/phase-3c-gpu-runtime-diagnostic | ae567fb58de89e53b27d81176b144ae8349d4028 | PR #18 open Draft | KEEP — active PR |
| feat/phase-3c-gpu-runtime-diagnostic-plan | 405b429bf949105635edd1b2c729875fa9a641be | PR #17 open Draft | KEEP — active PR |
| feat/phase-3c-gpu-strategy-spike | f7bc6ed569946d98c605ba332571f81a57bca52f | No open PR or matching merged PR; 27 ahead / 0 behind | KEEP — orphaned work requires manual audit; do not delete |
| feat/phase-3c-gpu-strategy-spike-main | 7a22d29b2e93783f1f224f6416bb02279ff28d8f | PR #16 open Draft; 6 ahead / 0 behind | KEEP — active PR |
| feat/phase-3c-image-atlas-prototype | 6e07f40187d53d173be6e52290266c12f099fc12 | PR #14 open Draft; 21 ahead / 0 behind | KEEP — active PR |
| feat/phase-3d-bounded-zip-validator | 2d8cfce286bc07d77fe4761f4ccccfe6b77926e7 | PR #20 open Draft; 11 ahead / 0 behind | KEEP — active PR |
| feat/phase-3d-resource-pack-import-plan | 456485a024d71e804865f81e7ad4af0843bf74e0 | PR #19 open Draft; 2 ahead / 0 behind | KEEP — active PR |

### Cleanup preview result
- Owner-invoked read-only preview comment on PR #20: /branch-cleanup preview.
- Run 46791568079 completed successfully.
- Result: 0 eligible branches; 0 deleted.
- The five merged historical branches remain graph-ahead of main; the cleanup workflow correctly preserved them. The orphan feat/phase-3c-gpu-strategy-spike has 27 unique commits and no matching merged PR; preserve pending manual audit.
- Do not post /branch-cleanup confirm for this snapshot.

### Cleanup workflow hardening requirement
The current workflow's preview validates merged-PR head identity, zero commits ahead of main, and successful post-merge Build Android APKs on the exact merge SHA. Its confirm loop currently rechecks only branch SHA and open-PR count immediately before deletion. Before any future deletion, update confirm to repeat all preview predicates immediately before deleting each branch. Keep owner-only invocation and preview-first review.

### Current open PR map
- #14 CPU PNG/atlas prototype — exact-head CI passed; keep pending merge-order review with #16/#18/#20.
- #16 WGSL/Naga shader spike — exact-head CI passed; keep pending merge-order review.
- #17 GPU runtime diagnostic plan — docs-only; exact-head CI passed; merge candidate.
- #18 GPU runtime diagnostic APK — exact-head CI passed; initial device smoke test passed; full matrix incomplete; keep Draft.
- #19 bounded resource-pack import plan — docs-only; latest exact-head CI passed; merge candidate.
- #20 bounded ZIP/manifest/PNG validator — exact-head CI passed; reconcile duplicate PNG decoder with #14 before merge.

Do not delete any branch solely because its PR is merged. Require exact merged-head identity, zero-ahead comparison, successful post-merge CI on the merge commit, no open PR, and a fresh preview. Preserve any orphaned branch until its unique commits are reviewed.


## Authoritative branch / PR maintenance update — 2026-12-02

Current remote branch inventory was rechecked after merging PR #17 and PR #19. `main` now points to `1ff5893b1633cca26a06354f0a313e07d9c9c4aa` (roadmap maintenance update).

| Branch | Head | PR state | Decision |
|---|---|---|---|
| `main` | `1ff5893b1633cca26a06354f0a313e07d9c9c4aa` | Integration | KEEP |
| `docs/phase-3-resource-pipeline-plan` | `48755e2c9ad03abd3f006f919824b1c501fbeba9` | PR #12 merged | RETAIN — graph-ahead history |
| `feat/phase-2-chunk-mesh-generation` | `d1f79df9ebc2a16ae76738b2ebd586592282241d` | PR #5 merged | RETAIN — graph-ahead history |
| `feat/phase-2-player-physics` | `9508963547cf576af12de8a27547f1517fe1b0f4` | PR #10 merged | RETAIN — graph-ahead history |
| `feat/phase-2-terrain-renderer` | `e2468ec2e60b139a7f25aad72902b73cdf7e8061` | PR #9 merged | RETAIN — graph-ahead history |
| `feat/phase-3-resource-manifest-validator` | `63c29f2061e915c6af9806b2f0d04bf365afc43b` | PR #13 merged | RETAIN — graph-ahead history |
| `feat/phase-3c-gpu-runtime-diagnostic` | `ae567fb58de89e53b27d81176b144ae8349d4028` | PR #18 open Draft | KEEP — active device validation |
| `feat/phase-3c-gpu-runtime-diagnostic-plan` | `405b429bf949105635edd1b2c729875fa9a641be` | PR #17 merged | RETAIN — squash-merge branch; cleanup gate not met |
| `feat/phase-3c-gpu-strategy-spike` | `f7bc6ed569946d98c605ba332571f81a57bca52f` | No PR; orphaned work | KEEP — 27 unique commits require manual review |
| `feat/phase-3c-gpu-strategy-spike-main` | `7a22d29b2e93783f1f224f6416bb02279ff28d8f` | PR #16 open Draft | KEEP — active prototype |
| `feat/phase-3c-image-atlas-prototype` | `6e07f40187d53d173be6e52290266c12f099fc12` | PR #14 open Draft | KEEP — active prototype |
| `feat/phase-3d-bounded-zip-validator` | `2d8cfce286bc07d77fe4761f4ccccfe6b77926e7` | PR #20 open Draft | KEEP — active validator; reconcile PNG decoder with #14 |
| `feat/phase-3d-resource-pack-import-plan` | `456485a024d71e804865f81e7ad4af0843bf74e0` | PR #19 merged | RETAIN — squash-merge branch; cleanup gate not met |

### PR merge record
- [x] PR #17 documentation-only plan merged by squash after explicit approval. Source head `405b429bf949105635edd1b2c729875fa9a641be`; merge commit `424fa472a2f6b7cab36d933611da9d58dae27559`; exact-head CI Run `46729415699` passed.
- [x] PR #19 documentation-only resource-pack import plan merged by squash after explicit approval. Source head `456485a024d71e804865f81e7ad4af0843bf74e0`; merge commit `699b45a0457c2fcd02ebcd7a9ad4b763da1da352`; exact-head CI Run `46790114722` passed.
- [x] Main CI on maintenance commit `1c2005c6175cc1c5ec0d7ba1550e0ed005a1278f`, Run `46791834981`, completed successfully.
- [ ] Post-merge CI for final main integration head must be checked separately; pre-merge or earlier-main success is not a substitute.
- [x] Branch cleanup preview Run `46791568079`: zero eligible, zero deleted. No branch was deleted in this maintenance pass.

No code PR was merged. PR #14/#16/#18/#20 remain Draft. Do not delete merged PR #17/#19 source branches until a fresh cleanup preview confirms exact merged-head identity, zero-ahead status, successful post-merge CI on the exact merge commit, and no open PR. The cleanup confirm workflow must repeat every eligibility predicate immediately before each deletion.


## Resource-pipeline consolidation branch — 2026-12-02

- [x] PR #21 opened as Draft: https://github.com/ustzyix/rust-craft-mobile/pull/21
- Branch: `feat/phase-3-resource-pipeline-consolidated-v2`
- Base: `main` at `85187e341ec06174cba03cdf69d87be5fd348dad`; source head at opening: `2d1bacddc7618b4872e330e25cb480e98775b936`.
- Scope: merge the bounded archive/manifest loader from PR #20 with the CPU atlas layout from PR #14, using one shared `resource_image::DecodedTexture` and one PNG decoder.
- CI Run `46793200389` started on the exact PR head; result pending at this snapshot.
- PR #14 and #20 remain open Draft source PRs, held to avoid merging duplicate decoder implementations. Do not close them until PR #21 has passed exact-head CI and review.
- Older experimental branch `feat/phase-3-resource-pipeline-consolidated` was created during the first consolidation attempt but superseded before PR creation because it was based on an outdated main. Retain pending cleanup audit; no deletion performed.
- PR #16 remains an independent WGSL/Naga validation spike. PR #18 remains an Android GPU diagnostic prototype with additional device acceptance tests outstanding.


## PR #21 exact-head verification and readiness — 2026-12-02

- PR: https://github.com/ustzyix/rust-craft-mobile/pull/21
- Branch: `feat/phase-3-resource-pipeline-consolidated-v2`
- Exact head: `fbed9ce6123b8b645739b0499db6549879442dbe`; base `main` at `85187e341ec06174cba03cdf69d87be5fd348dad`.
- Scope: bounded ZIP/manifest validation, canonical bounded PNG decoding, deterministic CPU atlas layout using the same decoded texture type.
- Exact-head CI Run `46793356294`: success; 71/71 Rust tests; Normal and Developer APK builds; APK package/ABI/signature verification; artifact upload.
- Artifact ID `15561044873`, size 33,097,896 bytes, SHA-256 `2bd843d85608cc1a689d488461fd30043ee065781ebd69724a7fdd5abf18eead`.
- PR #21 is Ready for review and mergeable. **No merge has occurred; explicit user approval is still required.**
- Initial CI Run `46793200389` failed on compile-time integration errors; the errors were fixed and the corrected exact-head run passed. Preserve both runs as audit evidence.
- PR #14 and #20 remain open Draft source PRs; hold both to avoid duplicate PNG decoder implementations until PR #21 is approved/merged.
- Main documentation CI after recording the consolidation state passed: Runs `46793308857` and `46793315973` on the two successive documentation commits.
- No branch deletion performed. The earlier experimental branch `feat/phase-3-resource-pipeline-consolidated` remains retained pending a fresh cleanup audit.


## PR #21 merge record — 2026-12-02

- [x] Explicit user approval received for PR #21.
- [x] Squash merge succeeded: `e5e3d9d0ba4b9c1cdf6aa4d3771970505ee881f8`.
- [x] Merged source head exactly matched CI-tested SHA `fbed9ce6123b8b645739b0499db6549879442dbe`; no head movement occurred before merge.
- [x] Exact-head CI Run `46793356294`: 71/71 Rust tests; Normal and Developer ARM64 APK builds; package, ABI, and signature verification; artifact upload. Artifact `15561044873`, SHA-256 `2bd843d85608cc1a689d488461fd30043ee065781ebd69724a7fdd5abf18eead`.
- [x] Main CI Run `46793707186` passed on pre-merge main head `e3fe5d63c9abc2eb4c3d522331751a38f7f5d2d9`.
- [ ] Post-merge Main CI for `e5e3d9d0ba4b9c1cdf6aa4d3771970505ee881f8` must be checked before marking the code integration stable.
- [ ] PR #14 and #20 are not yet closed. Reconcile their complete changed-file/commit intent against the merged #21 tree before closing either.
- [ ] No branch deletion was performed. Keep the superseded consolidation branch and PR source branches until a fresh, predicate-complete cleanup preview.


## PR #21 post-merge verification and superseded PR closure — 2026-12-02

- [x] Post-merge Main CI Run `46794867164` passed on exact merge commit `e5e3d9d0ba4b9c1cdf6aa4d3771970505ee881f8`. Rust unit tests, Normal and Developer ARM64 APK builds, APK verification, and artifact upload all passed. Artifact `15563312321`; SHA-256 `0d2b91791ecc06a34f9321b7019c6f86e20e66cf23887e05125213cecbcfbfea`.
- [x] PR #14's unique CPU atlas behavior was reconciled with `src/resource_atlas.rs` and its tests; the standalone decoder was replaced by the shared canonical decoder.
- [x] PR #20's ZIP/manifest/PNG work was reconciled with `src/resource_archive.rs` and `src/resource_image.rs`.
- [x] PR #14 and PR #20 were closed as superseded, with explanatory comments. Neither was merged separately.
- [x] No branch deletion was performed. Keep their source branches until a fresh cleanup preview rechecks merged/superseded status, exact heads, zero-ahead conditions, post-merge CI, and absence of open PRs.
- [ ] PR #16 (WGSL/Naga strategy spike) remains Draft; PR #18 (GPU runtime diagnostic) remains Draft pending full device acceptance. Do not merge without readiness review and explicit approval.


## GPU spike PR freshness review — 2026-12-02

- Current main at review time: `af3a04a3edb8327686c7b250924fd3ce29b14625`.
- PR #16 branch `feat/phase-3c-gpu-strategy-spike-main`: 6 commits ahead / 17 behind current main; merge base `972fcdd0ec6f6fbc85f3568ea516e69862c30875`. Its Naga/WGSL exact-head CI Run `46727984020` passed on `7a22d29b2e93783f1f224f6416bb02279ff28d8f`, but the result predates PR #21 integration. Comment posted; keep Draft and refresh/rebase plus rerun CI.
- PR #18 branch `feat/phase-3c-gpu-runtime-diagnostic`: 23 commits ahead / 17 behind current main; same merge base. Its three-APK exact-head CI Run `46737914724` passed on `ae567fb58de89e53b27d81176b144ae8349d4028`; prior six-fixture device screenshot is a visual pass for the displayed fixtures only. Atlas bleed remains inconclusive; filtering/mipmap stress and performance are unmeasured. Comment posted; keep Draft and refresh/rebase plus rerun CI and complete device matrix.
- GitHub branch inventory currently contains 15 branches total. No branches were deleted. Closed/superseded PR #14 and #20 source branches remain for audit; merged PR #17/#19/#21 source branches remain pending cleanup predicates.
- Do not merge PR #16 or #18 until current-main integration, exact-head CI, and the applicable device evidence gates are complete. No merge approval has been requested or assumed.


## PR #22 — refreshed GPU diagnostic on current main — 2026-12-02

- [x] Draft PR: https://github.com/ustzyix/rust-craft-mobile/pull/22
- Branch: `feat/phase-3c-gpu-runtime-diagnostic-v2`; based on main head `8cfaef0cd27c0763c3f95f6b4f5a07ae558410cd`.
- Head: `e0168e9007723da4266985debf60bfd3ecdf3e60`.
- Reapplied PR #18's isolated Bevy GPU diagnostic, shaders, three-APK workflow, six-face UV matrix, and synthetic atlas bleed fixture while preserving PR #21's `image` dependency and `resource_archive/resource_image/resource_atlas` module declarations.
- PR #22 exact-head CI Run `46796809338` was in progress at this snapshot. Do not claim success until completed.
- Original PR #18 remains open as source/evidence record until PR #22 passes and the refreshed APK is tested. PR #16 remains Draft and is 17 commits behind current main; it requires refresh and exact-head CI.
- No merge and no branch deletion performed.


## PR #22 exact-head CI completed — 2026-12-02

- [x] Run `46796809338` succeeded on exact head `e0168e9007723da4266985debf60bfd3ecdf3e60`.
- [x] Rust unit tests passed; Normal, Developer, and GPU Diagnostic ARM64 APK builds passed; all three package IDs, ARM64 native libraries, and APK signatures verified; artifact upload passed.
- [x] Artifact `15563983421`, 33,099,804 bytes, SHA-256 `c4c497ff3bebaa0c54ad306bfafcbfc5867081e00c2450fdecf6353dd7ddaf9f`.
- [ ] Target-device test of the refreshed GPU Diagnostic APK remains outstanding. Specifically require close-up high-contrast atlas gutter inspection, filtering/minification/magnification stress, and responsiveness check. No performance winner or production strategy is inferred.
- [ ] Keep PR #22 Draft until the device evidence is recorded and reviewed. No merge approval is assumed.


## Branch audit — 2026-12-02 (current authoritative inventory)

GitHub API inventory: 16 remote branches including `main` (15 non-main branches). All comparisons below use the current `main` ref at audit time. Ahead/behind counts are graph comparisons and must not be treated as proof that source changes are absent from `main`, because this repository uses squash merges.

| Branch | PR / relationship | Compare vs main (ahead/behind) | Audit decision |
|---|---|---:|---|
| `main` | Default branch | — | KEEP |
| `feat/phase-3c-gpu-runtime-diagnostic-v2` | PR #22 open Draft; exact-head CI passed; device test pending | 11/4 | KEEP — active diagnostic |
| `feat/phase-3c-gpu-runtime-diagnostic` | PR #18 open Draft; superseded implementation/evidence source for #22 | 23/22 | KEEP temporarily — do not close/delete until #22 device evidence is conclusive |
| `feat/phase-3c-gpu-strategy-spike-main` | PR #16 open Draft; refresh and exact-head CI required | 6/22 | KEEP — active review record |
| `feat/phase-3c-gpu-strategy-spike` | PR #15 closed, unmerged; superseded by #16 | 27/22 | REVIEW candidate only — preserve until its unique commits/evidence are reconciled |
| `feat/phase-3c-image-atlas-prototype` | PR #14 closed, unmerged; CPU work superseded by merged #21 | 21/22 | REVIEW candidate only — source audit record |
| `feat/phase-3d-bounded-zip-validator` | PR #20 closed, unmerged; work reconciled into merged #21 | 11/22 | REVIEW candidate only — source audit record |
| `feat/phase-3-resource-pipeline-consolidated-v2` | PR #21 merged | 7/16 | DELETE candidate after hardened cleanup checks |
| `feat/phase-3-resource-pipeline-consolidated` | No PR currently mapped in all-PR inventory | 14/22 | KEEP pending manual provenance/content audit |
| `feat/phase-2-chunk-mesh-generation` | PR #5 merged | 3/105 | DELETE candidate after hardened cleanup checks |
| `feat/phase-2-player-physics` | PR #10 merged | 5/76 | DELETE candidate after hardened cleanup checks |
| `feat/phase-2-terrain-renderer` | PR #9 merged | 3/85 | DELETE candidate after hardened cleanup checks |
| `docs/phase-3-resource-pipeline-plan` | PR #12 merged | 7/24 | DELETE candidate after hardened cleanup checks |
| `feat/phase-3-resource-manifest-validator` | PR #13 merged | 3/24 | DELETE candidate after hardened cleanup checks |
| `feat/phase-3c-gpu-runtime-diagnostic-plan` | PR #17 merged | 1/22 | DELETE candidate after hardened cleanup checks |
| `feat/phase-3d-resource-pack-import-plan` | PR #19 merged | 2/22 | DELETE candidate after hardened cleanup checks |

### Cleanup workflow safety finding

The current `.github/workflows/safe-branch-cleanup.yml` preview phase checks merged-PR identity, exact branch head, zero graph-ahead commits, and successful post-merge Build Android APKs CI. However, the confirm/delete loop rechecks only the branch SHA and open-PR count immediately before deletion. It does not repeat the merged-PR identity, ahead comparison, or exact-merge-SHA CI checks. This is a safety gap: do not invoke `/branch-cleanup confirm` until the workflow is hardened.

The zero-ahead predicate also blocks legitimate squash-merged source branches that retain graph-ahead commits even when their PR is merged. A safer squash-aware policy should require: current branch SHA exactly equals the head SHA of a merged PR; no open PR targets that branch; the merged PR's merge SHA is present on main; successful post-merge CI exists for that exact merge SHA; and every one of those predicates is revalidated immediately before each deletion. Do not replace this with a blanket removal of safeguards.

### Current cleanup decision

- No branch was deleted during this audit.
- Merged PR branches listed as DELETE candidates remain in place until the cleanup workflow is hardened and a fresh preview is reviewed.
- Closed/unmerged superseded branches #14, #15, and #20 require explicit source/evidence reconciliation; do not pass them through the merged-PR cleanup workflow.
- PR #22 device validation remains the immediate project gate. PR #18 remains preserved until that gate is resolved.


## Authoritative branch cleanup result — 2026-12-02

- [x] User explicitly approved deletion of the nine branches listed in the preview.
- [x] Confirm workflow Run [46869013022](https://github.com/ustzyix/rust-craft-mobile/actions/runs/46869013022) completed successfully on main SHA `961e9fabbd6448ddc5f3195cc12a1a1ea07db002`.
- [x] The workflow revalidated each named branch immediately before deletion and reported all nine as deleted: `docs/phase-3-resource-pipeline-plan` (PR #12), `feat/phase-2-chunk-mesh-generation` (PR #5), `feat/phase-2-player-physics` (PR #10), `feat/phase-2-terrain-renderer` (PR #9), `feat/phase-3-resource-manifest-validator` (PR #13), `feat/phase-3-resource-pipeline-consolidated-v2` (PR #21), `feat/phase-3c-gpu-runtime-diagnostic-plan` (PR #17), `feat/phase-3d-resource-pack-import-plan` (PR #19), and `fix/squash-aware-safe-branch-cleanup` (PR #23).
- [x] Post-cleanup GitHub Branches API verification returned exactly eight branches including `main`; no additional branch was deleted.
- [x] Preserved non-main branches: `feat/phase-3-resource-pipeline-consolidated`, `feat/phase-3c-gpu-runtime-diagnostic`, `feat/phase-3c-gpu-runtime-diagnostic-v2`, `feat/phase-3c-gpu-strategy-spike`, `feat/phase-3c-gpu-strategy-spike-main`, `feat/phase-3c-image-atlas-prototype`, and `feat/phase-3d-bounded-zip-validator`.
- [x] PRs, commits reachable from main, workflow runs, and retained artifacts were not deleted.
- [ ] Continue separate manual reconciliation of the seven preserved branches. Keep PR #18 and #22 diagnostic branches until device evidence is conclusive; keep PR #16 Draft/stale branch for refresh and exact-head CI; inspect orphan/closed source branches for unique commits before any retirement.
- [ ] Refresh this inventory after any subsequent branch creation, merge, or deletion.

Current verified inventory: 8 remote branches total (7 non-main + `main`).

### Documentation branch accounting

- The cleanup result above records the stable inventory at the end of the cleanup: `main` plus seven preserved branches (8 total).
- While this documentation PR is open, its own branch `docs/branch-cleanup-2026-12-02` is an additional temporary ninth remote branch. Do not confuse it with a retained application-work branch.
- After this documentation PR is merged and its post-merge CI passes, its branch may be removed only through the same Preview/explicit-approval/Confirm cleanup process.
