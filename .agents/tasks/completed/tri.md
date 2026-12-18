# TRI decoding and rendering
Started 2026-12-16. Implement the pinned contract, compare synthetic values against PyNifly, test a Bevy mesh update and check upstream portability. Preserve body weight. No proprietary fixtures. Next build the standalone reader.

Decoder written for both signatures and modifier pool. Next verify evaluator and mesh binding.

Bevy asset and evaluator tests passed. The first isolated NIF test failed to link intel_tex_2 on Linux because the C++ runtime was missing from the link line. Added target-specific linkage and reran the disposable checkout test.

Completed 2026-12-18. Standalone checks passed with 13 tests. The disposable Mudcrab workspace passed all 14 selected tests with Bevy 0.19.0 and the NIF adapter. Compared face, modifier and body synthetic vectors to PyNifly. See [integration notes](../../../docs/development/tri.md) for reproduction and limits. Next connect the adapters to a viewer using verified asset correspondence.
