"""Jiangshi, Medium, 25 mm base: the hopping corpse of Chinese folklore, a stiff revenant in the robes and
hat of a dead Qing official. It has thrown the lid off its coffin and comes down on it in one hop, feet together,
arms rigid before it, long nails reaching for the breath of the living. The paper talisman that held it still
has torn loose at the foot and curls away from its face.

Detail pass (modelled from scratch; it was a smooth column on the human kit with a string of beads for a talisman):
- Robes (`Robe`): a long court robe with a wave-and-stripe hem, blown back and ragged, under a knee-length surcoat
  with folds, a front closing with toggles, and a rank badge (a crane over waves) on chest and back.
- Sleeves: the surcoat's hang open below the elbow; the robe's end in horse-hoof cuffs over the hands.
- Head: sunken eyes and cheeks, bared teeth and fangs, a winter hat with upturned brim, fringe, finial and
  peacock feather, a three-strand queue flying up behind, a string of court beads swinging to one side.
- Base (earth): the open coffin with its quilt, the lid slid down in front of it with a longevity medallion, a
  leaning gravestone, a censer with joss sticks, a paper lantern, and the bell and coin sword of the priest who ran.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jiangshi", "diam": 25.0, "size": "M", "height": 24.0, "color": (88, 112, 104)}
TAGS = {"category": "monster", "race": "jiangshi", "creature_type": "undead", "role": "revenant",
        "weapons": ["claws", "bite"], "gear": ["talisman", "official's hat", "robe", "court beads", "coffin", "coin sword", "bell"],
        "armor": "none",
        "features": ["long nails", "paper talisman", "queue braid", "outstretched arms", "fangs", "rank badge", "gravestone"],
        "pose": "hopping out of its coffin, feet together, arms held straight out"}
INFO = {}


def build():
    return rustmodel.build("jiangshi", INFO)  # dnd-models/src/models/jiangshi.rs


def measure_height(m):
    """Crown of the head above the base top (hat excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jiangshi.py",
#  "items": [
#   {"id": "detail:jiangshi", "name": "Jiangshi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/jiangshi.jpg", "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["fangs", "gravestone", "long nails", "outstretched arms", "paper talisman", "queue braid", "rank badge"],
#     "gear": ["bell", "coffin", "coin sword", "court beads", "official's hat", "robe", "talisman"],
#     "origin": ["chinese"],
#     "pose": ["hopping out of its coffin, feet together, arms held straight out"],
#     "race": ["jiangshi"],
#     "role": ["revenant"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
