# Actor preview baseline

Inspected Mudcrab 39c377b80e458a3fa6af994ea92ac1874a0f3b8a.

- [actor_preview.rs](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/crates/engine/examples/actor_preview.rs) accepts converted assets and an output path. Its NPC option supplies catalog values while the example uses specific heads. Verify arbitrary actor selection separately.
- [actor_head.rs](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/crates/engine/src/actor_head.rs) rebinds skinned head joints by name. Simple parenting cannot reproduce that binding.
- [actor_body_weight.rs](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/crates/engine/src/actor_body_weight.rs) describes the inverted thin target and bodies without that target.

Source inspection only. No visual parity or runtime compatibility established.

## Integration baseline

At dd81cd7bd96d3c24ea0b109ffd0e59d5434c5628 the [preview](../../../crates/engine/examples/actor_preview.rs) still calls `resolve_body_weight` with the explicit CLI value before database fallback. Weight zero maps to a thin target of one. The six intervening commits include changes to vendored Bevy image handling, but leave the preview, workspace manifest, lockfile and vendored NIF model unchanged. No visual comparison was performed.
