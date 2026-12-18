# Development setup

Follow the [native prerequisites](../../CONTRIBUTING.md) and install rustup. Run commands at the repository root so rustup selects [the workspace toolchain](../../rust-toolchain.toml). Install just and uv, then run `just build` and `just check`. Checks use Python 3.11+, validate links and agent metadata, check workspace formatting and run strict Clippy and tests for the four [editor packages](tri.md). In a Python environment, `python scripts/check.py` runs the same checks. Use `cargo check --workspace --locked` for the full engine workspace.

## Synchronize the editor branch

The editor repository is standalone. Its default `origin/main` contains the original editor history. The integrated branch descends from Mudcrab. On a fresh clone run

```sh
git remote add upstream https://github.com/Mudcrab-Team/mudcrab.git
git remote set-url --push upstream DISABLED
git switch character-editor
```

With a clean tree on `character-editor`, run `git fetch upstream main`, review `git log HEAD..upstream/main`, then `git merge upstream/main`. Run checks before `git push origin character-editor`. Keep `legacy` at the original editor tip. In the migration checkout local `main` tracks `upstream/main` and can fast-forward with `git pull --ff-only` while on that branch. Never push this local main over the standalone main.

For upstream review, start from current upstream main and cherry-pick the package commits in dependency order. Publish the reviewed commits on a feature branch in a GitHub fork. Leave editor infrastructure separate. Follow [the contribution workflow](../contributing/workflow.md) and [AI policy](../AI_POLICY.md), including human review, disclosure and commit trailers.

## Optional reference render

Follow the [Mudcrab prerequisites](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/README.md) in a separate checkout at [the recorded revision](../research/upstream/actor-preview.md). Use a local conversion of your own game. From that checkout run

```sh
cargo run -p engine --example actor_preview -- /absolute/converted /tmp/actor.png --weight 25
```

This runs upstream's offscreen example. Use a writable output path. Keep assets and output outside Git. See the [experiment plan](../research/experiments/weight.md).
