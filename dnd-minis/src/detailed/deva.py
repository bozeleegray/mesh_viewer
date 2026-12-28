"""Deva, Medium, 25 mm base: an angelic celestial messenger alighting on a broken stone outcrop, great
feathered wings swept up and back, long robes streaming in the wind of its landing, a flanged
mace raised high in the right hand and the left hand held out, palm open, a calm, stern face framed by
long hair under a simple circlet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), tall and lean, the
legs hidden under the robe, one bare foot with toes stepping down on the stone from under the lifted hem.
Robes: a belted robe with drapery swagged across the chest and hips, flaring into a full skirt of deep
folds billowing back in the wind of the landing, wide sleeves, and a stole over the left shoulder crossing
the chest and streaming out behind. Face: only the kit's cranium and face; soft full cheeks, calm almond
eyes under lowered lids, level brows, a small chin; hair parted in the centre, framing the face and
falling down the back; a fine circlet with a jewel; a halo ring with rays of radiance behind the head.
Wings: raised high and wide on a jointed arm, with seven separated primaries, secondaries, tertials and
two layered rows of coverts, each feather a flat vane of even thickness. Mace: a haft with a spiral grip
wrap, a pommel and a collar, and a head of seven tall, pointed flanges and a top spike, gripped in the
raised fist (`human.fist_ops`); the open left hand is built here with four spread, jointed fingers.

Base (rocky): broken classical masonry: a fluted column stump with a chipped top on a moulded plinth,
a fallen fluted drum, a broken capital with scrolled volutes, stone chips and grass tufts.

Engraved HP 136 (SRD 5.1 Deva).

Conventions: millimetres, Z up, the deva faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Deva", "diam": 25.0, "size": "M", "height": 25.0, "color": (222, 214, 190)}
TAGS = {"category": "monster", "race": "deva", "creature_type": "celestial", "role": "messenger",
        "weapons": ["mace"], "gear": ["mace", "circlet", "robes"], "armor": "none",
        "features": ["feathered wings", "robes", "circlet", "long hair"], "pose": "alighting, mace raised"}
INFO = {}


def build():
    return rustmodel.build("deva", INFO)  # dnd-models/src/models/deva.rs


def measure_height(m):
    """Crown of the head above the base top (wings and mace excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/deva.py",
#  "items": [
#   {"id": "detail:deva", "name": "Deva", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp": 136, "armor_class": 17, "challenge": 10.0, "stat_block": "Deva (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["bludgeoning", "radiant"],
#     "environment": ["astral-plane", "temple"],
#     "features": ["circlet", "feathered wings", "long hair", "robes"],
#     "gear": ["circlet", "mace", "robes"],
#     "pose": ["alighting, mace raised"],
#     "race": ["deva"],
#     "resistance": ["bludgeoning", "piercing", "radiant", "slashing"],
#     "role": ["messenger"],
#     "weapons": ["mace"]}}
#  ]}
# ///
