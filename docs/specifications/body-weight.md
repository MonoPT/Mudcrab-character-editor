# Body weight

BodyWeight::new accepts finite f32 values from 0 through 100 inclusive. Invalid editor input returns None. This validation is a local choice. The thin target weight equals 1 minus the value divided by 100. A renderer should leave meshes without this target unchanged.
