# Development setup

Install stable Rust through rustup. Run `rustup component add rustfmt clippy`. Use Python 3.11+ for the repository checks. On Windows substitute `py -3.11` for `python3` if needed.

Run `cargo build --workspace --locked` to compile the library, `cargo fmt --all` to format and `python3 scripts/check.py` for repository checks, formatting, Clippy and tests. The TRI and character libraries use only Rust and each other. The mesh adapter downloads Bevy mesh and asset dependencies on first build. See [integration checks](tri.md) for the separate NIF adapter.

## Optional reference render

Follow the [Mudcrab prerequisites](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/README.md) in a separate checkout at [the recorded revision](../research/upstream/actor-preview.md). Use a local conversion of your own game. From that checkout run

```sh
cargo run -p engine --example actor_preview -- /absolute/converted /tmp/actor.png --weight 25
```

This runs upstream's offscreen example. Use a writable output path. Keep assets and output outside Git. See the [experiment plan](../research/experiments/weight.md).
