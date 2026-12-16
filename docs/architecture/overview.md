# Character architecture

Today, crates/character owns [body weight](../specifications/body-weight.md). No renderer is linked.

The first consumer will be a Mudcrab viewer. Keep file resolution and conversion upstream. Pass validated appearance values to a Bevy adapter that owns scene entities, joint bindings and materials. A weight edit should update the existing mesh. Changing a head part may require replacing a scene and rebinding joints.

Once the first live edit works, test the same value against a Godot blend shape. Keep bindings and UI downstream. Introduce a catalog or persistence format only once a consumer needs it.

[Decision records](decisions/README.md) distinguish agreed constraints from proposals.
