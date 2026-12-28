"""Bennu, Medium, 25 mm base: the sun bird of Egyptian myth, linked with Ra, creation and rebirth, drawn
in New Kingdom art as a great grey heron with a long beak and a crest of two feathers. It stands on
the benben stone, the first mound of creation, with a sun disc on its head.

Detail pass:
- Neck: one smooth, tapering S (it was four straight pipes), the head turned a little to its left.
- Head: a dagger beak that tapers to its tip, with a gape line and nostril; eyes under a brow; the crest is two
  long, curved plumes.
- Plumage: folded wings shingled in four rows of coverts over long secondaries and primaries, scapulars over the
  back, a layered tail and a fall of lanceolate plumes from the breast.
- Legs: heron's legs with swollen ankles, feathered thighs, scutes down the shank (resin), jointed toes and claws.
- Sun disc: a thick disc with a raised rim, held between two short horns.
- Base: the benben as dressed stone, coursed, its edges chipped, a winged sun carved on the front face. A clump of
  papyrus and an open lotus stand by it.

Base (flagstone): the benben stone, a truncated pyramid.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bennu", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 156, 160)}
TAGS = {"category": "monster", "race": "bennu", "creature_type": "celestial", "role": "sun bird",
        "weapons": ["beak"], "gear": ["sun disc", "benben stone"], "armor": "none",
        "features": ["heron", "layered plumage", "long beak", "two-feathered crest", "folded wings", "long legs"], "pose": "standing on the benben stone"}
INFO = {}


def build():
    return rustmodel.build("bennu", INFO)  # dnd-models/src/models/bennu.rs


def measure_height(m):
    """Top of the head above the base top (sun disc excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bennu.py",
#  "items": [
#   {"id": "detail:bennu", "name": "Bennu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple"],
#     "features": ["folded wings", "heron", "layered plumage", "long beak", "long legs", "two-feathered crest"],
#     "gear": ["benben stone", "sun disc"],
#     "origin": ["egyptian"],
#     "pose": ["standing on the benben stone"],
#     "race": ["bennu"],
#     "role": ["sun bird"],
#     "weapons": ["beak"]}}
#  ]}
# ///
