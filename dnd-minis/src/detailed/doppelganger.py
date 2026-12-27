"""Doppelganger, Medium, 25 mm base: a shapeshifter caught mid-change beside a cracked standing mirror,
its right half still a cloaked traveller (hair, a jerkin with buttons, a boot, a dagger and a
wind-blown half-cape), its left half already shed back into its true form: a gaunt, hairless, wrinkled
grey body with over-long limbs, long-fingered claws and a blank, bulging-eyed half-face. The seam
between the two halves melts and drips.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), the two halves
built differently. The right side is clothed: a jerkin with a hem band, a buttoned front edge and a
rolled collar (`human.surface_ring`, `add_strap`), a folded sleeve, trousers and a boot (`human.boot_ops`),
a cap of hair with a side-swept fringe, a hood thrown back into a cowl behind the neck, and a dagger
(`human.dagger_ops`) in the fist. The half-cape (`HalfCape`) is a sheet of even thickness that wraps from
the right shoulder past the middle of the back. It flares to a rounded, rolled hem and has irregular folds
(its thickness is held even where they tilt it), with its lower part blown back by a wind. The left side
is thinned and wrinkled: fine creases and pitting on its hide, a narrow waist, ribs showing, a long
three-jointed claw (`ghoul._hand`) and a long bare foot. Face: the right half is a normal face with a brow
and lip. The left half is smooth and noseless, with a huge, glossy, bulging eye in a rimmed socket and a
lipless slit mouth. Seam: overlapping, sagging lips of grey flesh down the midline, with drips beading
below.

Base (flagstone): an inn cellar floor. A cracked standing mirror on claw feet has turned posts, finials and
an arched crest. Cracks radiate from an impact pit across its glass, and the true form's one-eyed head and
shoulders show there in low relief as its reflection. There is also a coopered barrel with hoops
(`barrel_ops`), a cask on its side with a chock, a braced plank crate, cobwebs strung between the barrel
and the crate, and a dropped coin purse.

Engraved HP 52 (SRD 5.1 Doppelganger).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Doppelganger", "diam": 25.0, "size": "M", "height": 25.0, "color": (150, 150, 156)}
TAGS = {"category": "monster", "race": "doppelganger", "creature_type": "monstrosity", "role": "infiltrator",
        "weapons": ["dagger", "claws"], "gear": ["dagger", "cape", "mirror"], "armor": "leather",
        "features": ["shapeshifting", "half-transformed", "blank face", "long claws"], "pose": "mid-transformation, by a mirror"}
INFO = {}


def build():
    return rustmodel.build("doppelganger", INFO)  # dnd-models/src/models/doppelganger.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/doppelganger.py",
#  "items": [
#   {"id": "detail:doppelganger", "name": "Doppelganger", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp": 52, "armor_class": 14, "challenge": 3.0, "stat_block": "Doppelganger (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "forest", "grassland", "hills", "laboratory", "ruins", "sewer", "shadowfell", "underdark", "urban"],
#     "features": ["blank face", "half-transformed", "long claws", "shapeshifting"],
#     "gear": ["cape", "dagger", "mirror"],
#     "origin": ["germanic"],
#     "pose": ["mid-transformation, by a mirror"],
#     "race": ["doppelganger"],
#     "role": ["infiltrator"],
#     "weapons": ["claws", "dagger"]}}
#  ]}
# ///
