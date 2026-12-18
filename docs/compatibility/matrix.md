# Compatibility evidence

| Configuration | Evidence |
| --- | --- |
| Synthetic Rust body weights | Unit tests for valid and invalid input |
| Synthetic FRTRI003 | Dense and modifier vectors compared with PyNifly |
| Synthetic body TRI | Position vectors compared with PyNifly. UV tables tested against the documented layout |
| Bevy 0.19 | CPU mesh positions, UVs, winding rejection and asset isolation tested |
| Mudcrab actor preview | Source inspection only |
| Skyrim SE, appearance mods and Godot | Untested |

For each trial record exact versions, load order, asset winner, expected behavior, result and limitations.
