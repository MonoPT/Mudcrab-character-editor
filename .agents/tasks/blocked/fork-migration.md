# Migrate editor to a Mudcrab fork

Started 2026-12-18. Preserve d045e9a793e608b90e09e5d7fcf2d5875af632a4, track upstream main and verify four native members with at least 14 tests.

## Work
- [x] Verify clean editor checkout, sibling copy and complete bundle.
- [x] Verify GitHub network, remotes, default branch and legacy recovery.
- [x] Review separate upstreamable commits, build, lint, test and validate guides.

## Handoff
Maintainer authorized rename, fork and MonoPT pushes for eventual upstream review. No upstream writes or PRs. Keep tooling separate. Six commits since 39c377b80e458a3fa6af994ea92ac1874a0f3b8a leave workspace manifest and actor preview unchanged at dd81cd7bd96d3c24ea0b109ffd0e59d5434c5628.

Updated 2026-12-18. GitHub returned the existing MonoPT/wah-krah-jol-1 fork. The maintainer chose to leave it untouched and restore the original editor name. Verified all three fork branch tips unchanged. Repository 1499840303 is standalone again at its original URL, with default main and legacy at d045e9a. Local main tracks upstream/main with upstream pushes disabled. See [sync instructions](../../../docs/development/setup.md).

The GitHub fork relationship remains blocked by the existing fork and the decision to preserve it. Resume only if the maintainer selects another fork owner or authorizes reuse. The integrated character-editor branch can already fetch and merge upstream. For future upstream work select 9e5c16e1, 83b1c487, dd24f677 and a3eb8ede in order. Exclude f7048b7c and tracking commits.

## Verification
- Compared the legacy source and test trees, including the relocated NIF adapter. All original profiles, tasks and skills remain. Native checks replace disposable staging. Only the four local packages were added to Cargo.lock.
- Windows x64, pinned Rust 1.98.1. Workspace formatting, strict all-target all-feature Clippy for the four members, 14 synthetic tests and Python metadata and link checks passed. Cargo tree confirmed the core only depends on TRI. Used reduced optimization and disabled debug info for local build checks.
- No game assets, GPU rendering, Godot or upstream writes. Linux CI runs on the editor branch.
- Locked build of the four members passed. Upstream actor_preview passed 8 tests. Converter skin_export, skin_fallback and skin_fallback_cache passed 51 tests with five retail cases ignored. Total 73 passed. The unmodified converter warns about unused_mut in derive_material_values.rs. The existing proc-macro-error2 dependency has a future compatibility warning.
- [Linux editor checks](https://github.com/MonoPT/Mudcrab-character-editor/actions/runs/50410882071) passed at f7048b7c. Verified the upstream tip is an ancestor and only Cargo.toml, Cargo.lock, README.md and .gitignore changed among existing upstream files.
