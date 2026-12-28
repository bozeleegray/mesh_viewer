"""Roper, Large, 50 mm base: the stalagmite that was not one, hauling a halfling miner off the cave floor feet first into its maw.

Detail pass, sculpted from scratch:
- Body: a leaning column of flowstone with its tip hooked forward: fluted curtains, drip ledges with small stalactites
  hanging from them, terraces that run out over the floor and hide a skirt of gripping feet.
- Face: a maw wider than a man is thick, with a lumpy lip and two rows of stone fangs round a ringed gullet; over it
  one great eye with a slit pupil, turned to its catch, under a scowling brow of broken slabs.
- Six tendrils, ringed, with suckers below and a barbed pad at the tip: one round the miner's ankles, one holding up the pickaxe it
  has snatched, one drawn back to strike, one wound round a stalagmite, one arched over the back and one feeling along the floor.
- The miner: stretched between the tendril and the stalagmite he hugs, one bare foot kicking free, mouth open in a yell.
- Joke for the back: a climber took it for rock; the piton and the knotted rope are still in it.
- Base: cave floor with stalagmites, a rimstone pool, the miner's fallen lantern, and the bones of earlier meals below the maw.
In FDM the tendrils, fangs and rope are thicker and the suckers are left out.

Engraved HP 93 (SRD 5.1 Roper).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Roper", "diam": 50.0, "size": "L", "height": 40.5, "color": (138, 132, 124)}
TAGS = {"category": "monster", "race": "roper", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "tendrils"], "gear": ["lantern", "pickaxe", "rope"], "armor": "none",
        "features": ["stalagmite body", "single eye", "fanged mouth", "tendrils", "cave base", "victim"],
        "pose": "leaning forward, hauling a halfling miner into its maw"}
INFO = {}


def build():
    return rustmodel.build("roper", INFO)  # dnd-models/src/models/roper.rs


def measure_height(m):
    """Top of the body above the base top (tendrils excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/roper.py",
#  "items": [
#   {"id": "detail:roper", "name": "Roper", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.5, "preview": "dnd-minis/previews/detail/roper.jpg", "hp": 93, "armor_class": 20, "challenge": 5.0, "stat_block": "Roper (SRD 5.1)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave base", "fanged mouth", "single eye", "stalagmite body", "tendrils", "victim"],
#     "gear": ["lantern", "pickaxe", "rope"],
#     "pose": ["leaning forward, hauling a halfling miner into its maw"],
#     "race": ["roper"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "tendrils"]}}
#  ]}
# ///
