"""Chinese Dragon, Large, 50 mm base: the dragon of Chinese mythology, folklore and culture, which can fly among
the clouds or hide in water without wings. After Wang Fu's description it has the antlers of a stag, the head
of a camel, the eyes of a demon, the neck of a snake, the belly of a clam, the scales of a carp, the claws of
an eagle, the soles of a tiger and the ears of a cow, with a broad lump (the chimu) on its head, without which
it cannot ascend to the sky. Pictures often show a flaming pearl under its chin or in its claws. Here its long
body winds through cloud scrolls, dipping into them and arching high, while it holds the flaming pearl up in
one forefoot and turns its open jaws down toward it.

Built directly as one signed-distance field in the 50 mm frame (after the Bakunawa's spline tube):
- Body: a Catmull-Rom tube from the tail tip to the neck, thickest through the trunk, the tail
  tip trailing a tuft of locks along a cloud. Carp scales in staggered
  rows carved over the back and flanks (rows counted along the spine, so they follow every turn); transverse
  belly plates underneath; a ridge of small dorsal spines; a tuft of locks at the tail tip.
- Legs: four slender legs, each with an upper limb, a forearm, a padded sole and five hooked claws (the
  imperial pattern). The near hind foot and the far forefoot stand on clouds, the far hind leg kicks back
  onto a cloud puff, and the near forefoot grips the pearl from below.
- Head: a long camel-like head with a high brow, the chimu lump on the crown, an upturned snout with flared
  nostrils, bulging eyes under heavy brows, cow ears, two branching stag antlers, jaws open on fangs and
  teeth, long whiskers sweeping back from the lip, a beard, and locks of mane down the back of the neck.
- Pearl: a sphere with a spiral groove (resin), licked by flames (`flameskull.lick`).
- Clouds: auspicious cloud lobes with curled spiral scrolls where the body and feet touch down, and two more
  across the front of the base.

Base (rocky). FDM: shallower scales, thicker whiskers and claws (by the printer minimum), no spiral groove.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Chinese Dragon", "diam": 50.0, "size": "L", "height": 28.0, "color": (186, 64, 52)}
TAGS = {"category": "monster", "race": "chinese dragon", "creature_type": "dragon", "role": "sky dragon",
        "weapons": ["bite", "claws"], "gear": ["flaming pearl"], "armor": "scale",
        "features": ["serpentine body", "stag antlers", "whiskers", "five claws", "carp scales", "chimu",
                     "flaming pearl", "clouds"],
        "pose": "winding through clouds, pearl held up in one forefoot"}
INFO = {}


def build():
    return rustmodel.build("chinese_dragon", INFO)  # dnd-models/src/models/chinese_dragon.rs


def measure_height(m):
    """Top of the chimu on the crown above the base top (antlers excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chinese_dragon.py",
#  "items": [
#   {"id": "detail:chinese_dragon", "name": "Chinese Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["mountain", "water"],
#     "features": ["carp scales", "chimu", "clouds", "five claws", "flaming pearl", "serpentine body", "stag antlers", "whiskers"],
#     "gear": ["flaming pearl"],
#     "origin": ["chinese"],
#     "pose": ["winding through clouds, pearl held up in one forefoot"],
#     "race": ["chinese dragon"],
#     "role": ["sky dragon"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
