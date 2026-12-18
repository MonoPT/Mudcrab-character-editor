# Mudcrab Character Editor

Four native Mudcrab workspace members support character editing. The Rust libraries decode FRTRI003 and body TRI files, combine morphs, validate NPC weight and edit Bevy mesh assets. An optional Mudcrab converter adapter creates NIF morph targets. There is no interactive editor or Godot plugin yet.

Install rustup, uv and just. See [setup](docs/development/setup.md) for native prerequisites. From the repository root run

```sh
just build
just check
```

Use `just fmt` to format and `just check-mudcrab` for the four test suites. Checks need no Skyrim installation.

- [Setup and upstream preview](docs/development/setup.md)
- [TRI usage and Mudcrab integration](docs/development/tri.md)
- [Architecture](docs/architecture/overview.md)
- [Editor milestones](docs/proposals/editor.md)
- [Upstream findings](docs/research/upstream/actor-preview.md)
- [Compatibility](docs/compatibility/matrix.md)
- [TRI reader research and Rust contract](docs/research/upstream/tri.md)
