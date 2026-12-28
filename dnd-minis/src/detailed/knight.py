"""Knight (#1061), Medium, 25 mm base: the last one standing in the breach of a castle wall.

- Pose: a long stride, the front knee bent, the greatsword drawn back over the right shoulder in both gauntlets for the
  one stroke that has to count. The trunk is wound up to the right; the helm looks straight at whoever comes next.
- Helm: a great helm with a brass cross on the face plate, sights and breaths; on it a twisted wreath, a crest of two
  upright wings, and the torn mantling streaming away in the wind.
- Harness: full plate under a surcoat: laminated pauldrons, couters, flared gauntlets, fluted cuisses, winged poleyns,
  ridged greaves, lapped sabatons, a mail skirt. One arrow has stuck in the left pauldron.
- Surcoat: a tower on the breast, belted, slit for the leading leg, the skirts blown back.
- Heavy crossbow slung on the back (the stat block's second weapon).
- Base: the flagstones of the wall walk, fallen masonry, spent arrows, and the knight's shield, dropped once it held too
  many of them, with the same tower.

FDM: thicker cloth, feathers, blade and shafts, coarser mail, no breaths.

SRD 5.2 (CC-BY-4.0) gives the size, hit points and weapons. The sculpt is an original design. The plate primitives
(shell, dome, lapped fingers) are those of the Death Knight, the crossbow is the Assassin's.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. Heights are above the base top.
"""
from detailkit import rustmodel

META = {"name": "Knight", "diam": 25.0, "size": "M", "height": 27.0, "color": (150, 156, 170)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "knight",
        "weapons": ["greatsword", "heavy crossbow"], "gear": ["surcoat", "great helm", "heater shield"], "armor": "plate",
        "features": ["winged crest", "mantling", "tower heraldry", "arrow-struck shield", "spent arrows", "fallen masonry"],
        "pose": "long stride forward, greatsword drawn back over the right shoulder in both hands"}
INFO = {}


def build():
    return rustmodel.build("knight", INFO)  # dnd-models/src/models/knight.rs


def measure_height(m):
    """Tips of the crest above the base top (the sword rises beside it)."""
    return INFO["helm"] + 6.8


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/knight.py",
#  "items": [
#   {"id": "detail:knight", "name": "Knight", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/knight.jpg", "hp": 52, "armor_class": 18, "challenge": 3.0, "stat_block": "Knight (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["ruins", "urban"],
#     "features": ["arrow-struck shield", "fallen masonry", "mantling", "spent arrows", "tower heraldry", "winged crest"],
#     "gear": ["great helm", "heater shield", "surcoat"],
#     "pose": ["long stride forward, greatsword drawn back over the right shoulder in both hands"],
#     "race": ["human"],
#     "role": ["knight"],
#     "weapons": ["greatsword", "heavy crossbow"]}}
#  ]}
# ///
