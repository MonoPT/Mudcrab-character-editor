# TRI readers compared

Source review and [synthetic probe](../experiments/tri.md), 2026-12-16. The [Rust contract](../../specifications/tri.md) describes the implemented subset.

## PyNifly

Revision c100d12c2226c3662764f2a54e25785c7969865e. The [Blender importer](https://github.com/BadDogSkyrim/PyNifly/blob/c100d12c2226c3662764f2a54e25785c7969865e/io_scene_nifly/tri/import_tri.py#L20-L160) calls TriFile.from_file or TripFile.from_file before creating shape keys. Both reader modules can run directly with Python's standard library.

- [TriFile](https://github.com/BadDogSkyrim/PyNifly/blob/c100d12c2226c3662764f2a54e25785c7969865e/io_scene_nifly/tri/trifile.py#L132-L355) adds signed scaled triples to the basis. It consumes texture indices even when UV and vertex counts differ and UV import is disabled. Its Basis entry is synthetic. Modifier blocks substitute absolute points from a shared sequential list.
- [TripFile](https://github.com/BadDogSkyrim/PyNifly/blob/c100d12c2226c3662764f2a54e25785c7969865e/io_scene_nifly/tri/tripfile.py#L76-L122) accepts PIRT and a zero byte followed by IRT. It returns sparse offsets grouped by shape and morph. Its coordinate filter can discard small offsets. It stops after position data.

## BodySlide and Outfit Studio

Revision 6f4efc6c7fee6563a99c79539d2a859b7c9a7baf. Source inspection only.

- [TriFile::Read](https://github.com/ousnius/BodySlide-and-Outfit-Studio/blob/6f4efc6c7fee6563a99c79539d2a859b7c9a7baf/src/files/TriFile.cpp#L45-L169) compares a multi-character magic value. Use PyNifly's observed bytes for dispatch. BodySlide attempts a second shape table with signed XY offsets after XYZ. Its pre-read EOF check alone cannot establish that the next count is complete.
- [TriHeadFile::Read](https://github.com/ousnius/BodySlide-and-Outfit-Studio/blob/6f4efc6c7fee6563a99c79539d2a859b7c9a7baf/src/files/TriFile.cpp#L396-L522) retains scaled **deltas** for dense targets. It consumes modifier indices without reconstructing the modified positions. Compare dense output to PyNifly only after adding the basis once. Neither reader here establishes a quad layout.

## Licensing and reuse

Both [PyNifly LICENSE](https://github.com/BadDogSkyrim/PyNifly/blob/c100d12c2226c3662764f2a54e25785c7969865e/LICENSE) and [BodySlide LICENSE](https://github.com/ousnius/BodySlide-and-Outfit-Studio/blob/6f4efc6c7fee6563a99c79539d2a859b7c9a7baf/LICENSE) contain GPL version 3. The C++ file points to its repository license. The Python reader files lack a separate grant in their headers. The license text alone does not establish an or-later grant for each file. [Mudcrab](https://github.com/Mudcrab-Team/mudcrab/blob/39c377b/README.md) advertises GPL-3.0-or-later.

Implement from the documented byte layout and synthetic expectations. No reference implementation or game files are vendored. Before directly translating code, verify file provenance, compatible terms and attribution with upstream. Keep external readers optional and out of the Rust dependency graph.
