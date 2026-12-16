# Proposed Rust TRI reader

Based on [two pinned implementations](../research/upstream/tri.md). Start with a renderer-independent, read-only FRTRI003 parser. Follow with body data. No writer, slider semantics or mesh conversion in this layer.

## Input and ownership

Decode a bounded byte slice with caller-supplied limits into an owned Head or Body value. Dispatch by magic, independent of filename. All integers and IEEE f32 values below are little-endian. Keep source vertex order, coordinate space, names as bytes, raw indices and UV orientation. Preserve ordered records and report ambiguous names during binding. Never silently replace duplicates in a map.

## FRTRI003

The eight ASCII bytes FRTRI003 precede fourteen u32 words. The first payload byte is at offset 64.

| Offset | Fields in order |
| --- | --- |
| 8 | vertex count V, triangle count T, quad count |
| 20 | two unknown words |
| 28 | UV count U, flags |
| 36 | dense count D, modifier count M, additional point count A |
| 48 | four reserved words |

Reject quads and unsupported nonzero unknown sections before using triangle offsets. Retain flags and reserved words for diagnostics. The initial supported layout follows these records in order.

1. V base positions then A additional positions, each three f32.
2. T triangles of three u32 vertex indices, U pairs of f32 texture coordinates, then T triples of u32 texture indices. Do not assume U equals V. Treat T greater than zero with U zero as unsupported until a fixture establishes the indexing convention.
3. D dense targets. Read a u32 byte length including a final NUL, the name bytes, one f32 scale and V triples of i16. Reject empty, unterminated or internally terminated names. Each delta is scale times the signed triple.
4. M modifiers. Read the same counted name, a u32 count and that many u32 vertex indices. Consume one additional position per index across blocks. Convert each absolute point to a delta by subtracting its indexed base. Require exactly A points consumed. Test this separately before enabling modifiers. An initial dense-only implementation must reject nonzero M or A explicitly.

## Body TRI (TRIP)

Match the four bytes PIRT. Allow hex 00 49 52 54 only as an explicit PyNifly compatibility option. Reject unverified magic including literal ASCII TRIP.

Read a position table. Exact EOF ends a position-only file. Otherwise read one UV table and require EOF. A single trailing byte is a truncated count. Each table contains

- u16 shape count, then that many shapes
- per shape, a name and u16 morph count followed by its morphs
- per morph, a name, f32 scale, u16 entry count and entries
- per entry, a u16 source index and three signed i16 components for positions or two for UVs

Names use a u8 byte length followed by exactly those bytes without a terminator. Multiply components by the scale. Keep position and UV channels independent, including zero deltas. Validate indices against the bound shape before applying any edits.

## Validation and tests

Use checked multiplication and addition for byte spans and aggregate decoded storage. Check remaining bytes and limits on allocations, names, records and total entries before reserving. Report offset, section and reason for unsupported versions, truncation, invalid counts, nonfinite floats or scaled results, bad indices, repeated indices within a sparse target and unexpected trailing bytes. Never return partial output.

Bind only with verified source topology and vertex correspondence. Apply deltas to an immutable base plus weighted sums, including every render vertex split from one source index. Recompute from base on reset. Reject missing correspondence without mutating the mesh.

Use [synthetic vectors](../research/experiments/tri.md) first. Add unequal UV counts, two modifiers sharing one pool, negative extrema, zero weights, combined targets, two shapes sharing a name for a morph, UV-only data, all truncated prefixes except valid table boundaries, count overflows and bad mesh mappings. Compare scaled results with tolerance and names and indices exactly. Real meshes, legacy signatures and other versions require separate compatibility evidence.
