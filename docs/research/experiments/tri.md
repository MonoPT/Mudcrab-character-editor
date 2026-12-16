# Synthetic TRI reader probe

Use Python 3.12 and the exact [PyNifly revision](../upstream/tri.md). Place trifile.py and tripfile.py from io_scene_nifly/tri alongside a temporary probe.py outside the repository. Save this block as probe.py and run `python3 probe.py` without optimization.

```python
from io import BytesIO
from struct import pack
from trifile import TriFile
from tripfile import TripFile

face = BytesIO(
    pack("<8s10I16x", b"FRTRI003", 1, 0, 0, 0, 0, 1, 1, 1, 0, 0)
    + pack("<3f2f", 10, 20, 30, 0, 0)
    + pack("<I2sf3h", 2, b"A\0", 0.5, 2, -4, 0)
)
face.name = "synthetic.tri"
assert TriFile.from_file(face).morphs["A"][0] == (11, 18, 30)
section = pack("<H2sH2sfHH3h", 1, b"\x01S", 1, b"\x01A", 0.5, 1, 0, 2, -4, 0)
for magic in (b"PIRT", b"\0IRT"):
    body = BytesIO(magic + section + b"\0\0")
    body.name = "synthetic.tri"
    assert TripFile.from_file(body).shapes["S"]["A"][0] == [0, (1, -2, 0)]
    assert body.read() == b"\0\0"
print("Synthetic head and both body signatures passed")
```

Passed locally on 2026-12-16. The one-point head produces (11, 18, 30). Both body signatures produce (1, -2, 0) at index zero and leave the two-byte empty UV table unread. No Blender, game assets or native libraries were required. This checks arithmetic and cursor position only. BodySlide execution, populated UV tables, modifiers and real meshes remain unverified.
