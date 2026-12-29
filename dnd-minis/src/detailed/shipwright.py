"""Shipwright (#1694), Medium NPC, 25 mm base: astride a curved rib he swings his adze back over the shoulder. The ship has no
hull yet, but her first passenger is already aboard: a rat with its bundle waits at the end of the rib.

- Pose: one foot on each side of the timber, trunk wound up to the right, both fists on the haft, eyes on the next cut, the
  tongue in the corner of the mouth.
- Clothes: shirt with tied-up sleeves, short canvas apron with crossed straps, trousers rolled over the shoes, a patch on each
  knee, knitted cap, beard; pencil stub behind the left ear, folding rule in the bib pocket, caulking mallet and iron at the
  left hip.
- Base: earth; an oak rib on two blocks with wedges, adze marks on the finished part, bark on the rest; shavings, a bucket of
  pitch with its brush, a coil of oakum.

Townsfolk NPC of the Shipwright's Slipway (`village:coast_shipwright`); the SRD has no shipwright, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Shipwright", "diam": 25.0, "size": "M", "height": 23.8, "color": (138, 112, 82)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "shipwright", "armor": "none",
        "weapons": [],
        "gear": ["adze", "caulking mallet", "caulking iron", "folding rule", "pencil stub", "canvas apron", "ship's rib",
                 "pitch bucket", "oakum"],
        "features": ["beard", "knitted cap", "rat with a bundle"],
        "pose": "astride a curved ship's rib, the adze swung back over the shoulder in both hands"}
INFO = {}


def build():
    return rustmodel.build("shipwright", INFO)  # dnd-models/src/models/shipwright.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shipwright.py",
#  "items": [
#   {"id": "detail:shipwright", "name": "Shipwright", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.8, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban"],
#     "features": ["beard", "knitted cap", "rat with a bundle"],
#     "gear": ["adze", "canvas apron", "caulking iron", "caulking mallet", "folding rule", "oakum", "pencil stub", "pitch bucket", "ship's rib"],
#     "pose": ["astride a curved ship's rib, the adze swung back over the shoulder in both hands"],
#     "race": ["human"],
#     "role": ["shipwright"]}}
#  ]}
# ///
