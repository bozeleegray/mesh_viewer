"""Death Tyrant, Large, 50 mm base: what is left of a beholder that dreamed itself past death, a huge fleshless
one-eyed skull drifting over a broken crypt while the dead claw their way up to serve it.

Skull: a broad domed cranium of bare bone (no chitin, no lids: kept distinct from the Beholder), one great socket
under a heavy scowling brow, slit nostrils, flaring cheekbones with open arches behind them, hollow temples, and
a separate jaw dropped in a roar with a gaping hollow behind two rows of long uneven fangs. Zigzag sutures and
cracks run over the dome, and a hole is broken through it at the back left. In the socket hangs a burning orb with
a slit pupil; its flames lick up over the brow.

Eyestalks: ten chains of bare vertebrae, each with a spinous and two transverse processes, bending away from bony
collars on the crown; each ends in a bone cup holding a small burning eye that trails a plume of flame.

Support: a twisting column of grave mist rises into the base of the skull with wailing faces in it.

Base (flagstone; left and right as seen from the front): a crypt floor. A skeleton hauls itself out of a hole ringed by heaved slabs at the front left;
two bony hands claw up at the right and the back; a leaning headstone with a carved eye, a skull and loose bones.

Death Tyrant has no stat block in SRD 5.1 or 5.2, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the skull faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Death Tyrant", "diam": 50.0, "size": "L", "height": 51.5, "color": (196, 190, 166)}
TAGS = {"category": "monster", "race": "beholder", "creature_type": "undead", "role": "tyrant",
        "weapons": ["eye rays", "bite"], "gear": ["headstone", "bones"], "armor": "none",
        "features": ["giant skull", "burning central eye", "ten vertebral eyestalks", "fangs", "floating",
                     "grave mist", "rising skeleton"],
        "pose": "hovering on a column of grave mist, roaring, raising the dead"}
INFO = {}


def build():
    return rustmodel.build("death_tyrant", INFO)  # dnd-models/src/models/death_tyrant.rs


def measure_height(m):
    """Top of the cranium above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_tyrant.py",
#  "items": [
#   {"id": "detail:death_tyrant", "name": "Death Tyrant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 51.5, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "tomb", "underdark"],
#     "features": ["burning central eye", "fangs", "floating", "giant skull", "grave mist", "rising skeleton", "ten vertebral eyestalks"],
#     "gear": ["bones", "headstone"],
#     "pose": ["hovering on a column of grave mist, roaring, raising the dead"],
#     "race": ["beholder"],
#     "role": ["tyrant"],
#     "weapons": ["bite", "eye rays"]}}
#  ]}
# ///
