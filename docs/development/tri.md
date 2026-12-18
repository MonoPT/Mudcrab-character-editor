# TRI development and upstream integration

## Reader and evaluation

Run `cargo test -p mudcrab-tri -p mudcrab-character` for the renderer-independent subset. No Blender, Bevy or game installation is required for these tests.

1. Bound the file read before loading it. Pass a byte slice and Limits to mudcrab_tri::decode. The defaults cap input at 128 MiB, decoded vector storage at 256 MiB, cumulative entries at 16 million and each name at 4096 wire bytes. For the PyNifly zero-prefix variant opt into allow_zero_magic. See the [binary contract](../specifications/tri.md).
2. Match Tri::Head or Tri::Body. Select one body shape by exact name and channel. Reject ambiguous shapes. Resolve names with mudcrab_character::morph::find. Body TRI supplies offsets only, so obtain neutral geometry from the corresponding mesh.
3. Call morph::evaluate with immutable base values and weighted morph references. Pass an empty list to reset. Use morph::expand to duplicate offsets across known seam splits. Do not infer vertex identity from equal counts.

## Bevy

Run `cargo test -p mudcrab-character-bevy --test mesh` for complete synthetic examples. Retain the neutral mesh in the main world. Pass its Mesh3d and a render-to-source index per vertex to head_instance. The function checks positions and triangle order, then returns a new handle for the edited actor. Keep the neutral handle for later edits. Replace only the selected entity's Mesh3d.

For body edits, clone the mesh for the actor first. Pass separate position and optional UV channels to update. None leaves UVs unchanged. To reset UVs pass the neutral UV channel with no active targets. A failed edit leaves both attributes untouched. The caller must validate the shape's source mapping and convert coordinates and deltas consistently.

These are CPU asset operations. No viewer controls or automatic asset discovery are installed. The adapters preserve existing normals and tangents. Shading, bounds after edits, converted meshes with reordered topology and real-game correspondence still need validation.

## Reproduce the upstream check

From the editor repository root, use a local Mudcrab clone containing commit 39c377b80e458a3fa6af994ea92ac1874a0f3b8a and an unused destination path.

```sh
python3 scripts/check_mudcrab.py /path/to/mudcrab /tmp/mudcrab-tri-check
```

The equivalent recipe is `just check-mudcrab /path/to/mudcrab /tmp/mudcrab-tri-check`. Cargo needs the upstream Rust toolchain, build prerequisites and access to uncached dependencies. The script creates a detached local clone and registers four members. It runs only those packages with test optimization disabled. Inspect Cargo.toml, Cargo.lock and the new directories there. The source checkout stays untouched.

The converter-only adapter lives under integrations/mudcrab/tri-nif because it needs Mudcrab's vendored project-wormhole-nif. In the staged checkout it is crates/tri-nif. Call mudcrab_tri_nif::head_target on a matching StaticMesh before coordinate changes. Append a successful result to that shape's SkeletalMesh::morph_targets after checking for duplicate target names. Keep the existing thin target. TRI supplies no normal deltas, so this adapter emits zeros. It rejects different source positions or triangle order. The staged code does not modify existing conversion or spawn paths.

## Contribution boundaries

Start with the standalone decoder. Follow with character evaluation and then the adapters. Each step should include its own tests and the upstream workspace member and lockfile changes. Keep local scripts, tasks and editor configuration downstream. Follow [Mudcrab contribution guidance](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/CONTRIBUTING.md) and [AI disclosure guidance](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/docs/AI_POLICY.md). The crate manifests inherit upstream version, edition, license and lints. No upstream submission is automated.

## Verification record

On Linux with stable Rust 1.100.1, 13 standalone tests passed. The staged workspace at the pinned revision passed all 14 tests across the four added packages, including the NIF adapter with the vendored model and Bevy 0.19.0. Cargo added only the four local packages to the upstream lockfile. The isolated NIF test links the C++ runtime for intel_tex_2 on Linux and macOS. Only Linux was tested. The full Mudcrab engine, upstream's pinned Rust 1.98.1 and GPU output remain unverified.
