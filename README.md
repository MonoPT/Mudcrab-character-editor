# Mudcrab Character Editor

An early Rust workspace for a Mudcrab character editor. The shared library validates NPC body weights and calculates the composed body's thin morph. There is no interactive editor or Godot plugin yet.

Install stable Rust with rustfmt and Clippy, and Python 3.11 or newer. From the repository root run

```sh
cargo build --locked
python3 scripts/check.py
```

With [just](https://just.systems/) installed, use `just build`, `just fmt` and `just check`. Checks need no Skyrim installation.

- [Setup and upstream preview](docs/development/setup.md)
- [Architecture](docs/architecture/overview.md)
- [Editor milestones](docs/proposals/editor.md)
- [Upstream findings](docs/research/upstream/actor-preview.md)
- [Compatibility](docs/compatibility/matrix.md)
- [TRI reader research and proposed Rust contract](docs/research/upstream/tri.md)
