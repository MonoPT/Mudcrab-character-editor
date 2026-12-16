# Actor preview baseline

Inspected Mudcrab 39c377b80e458a3fa6af994ea92ac1874a0f3b8a.

- [actor_preview.rs](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/crates/engine/examples/actor_preview.rs) accepts converted assets and an output path. Its NPC option supplies catalog values while the example uses specific heads. Verify arbitrary actor selection separately.
- [actor_head.rs](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/crates/engine/src/actor_head.rs) rebinds skinned head joints by name. Simple parenting cannot reproduce that binding.
- [actor_body_weight.rs](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/crates/engine/src/actor_body_weight.rs) describes the inverted thin target and bodies without that target.

Source inspection only. No visual parity or runtime compatibility established.
