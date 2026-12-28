"""Nopperabo, Medium, 25 mm base: the faceless ghost of Japanese folklore, who appears to a lone night traveller as
an ordinary person. In Lafcadio Hearn's telling a man flees one to the lantern of a soba seller, who asks "was it
anything like this?", wipes his own face, and it is as smooth as an egg.

Detail pass (modelled from scratch; it was a plain column of a robe with a pin head):
- Soba seller: he stoops toward the traveller out of a stride, neck craned, and holds his lantern up beside a head with
  ears, a jaw and a shaved pate, but no face: only the shallow dents where the eyes should be. The face has come away
  in his other hand and hangs from the fingers like a wet cloth, eyes and mouth agape.
- Dress: a kimono wrapped left over right, its edge swinging open over the leading shin, with folds pulled from the
  hip; collar bands crossing over a bare chest, a sash knotted behind, square hanging sleeves, geta on bare feet.
- Hair: combed strands gathered to a tied topknot that folds forward over the pate.
- Base (flagstone): his night stall, a chest of drawers under a plank roof with a split curtain and a steaming pot;
  in front of him the bowl the traveller dropped, noodles spilling from it, the chopsticks, and a lost sandal.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Nopperabo", "diam": 25.0, "size": "M", "height": 22.0, "color": (200, 196, 184)}
TAGS = {"category": "monster", "race": "nopperabo", "creature_type": "fey", "role": "spirit",
        "weapons": [], "gear": ["kimono", "obi", "lantern", "geta"], "armor": "none",
        "features": ["faceless", "topknot", "lantern", "face in hand", "soba stall", "spilled noodles"],
        "pose": "stooping forward, lantern raised beside its blank head, its face hanging from the other hand"}
INFO = {}


def build():
    return rustmodel.build("nopperabo", INFO)  # dnd-models/src/models/nopperabo.rs


def measure_height(m):
    """Top of the topknot above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nopperabo.py",
#  "items": [
#   {"id": "detail:nopperabo", "name": "Nopperabo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["face in hand", "faceless", "lantern", "soba stall", "spilled noodles", "topknot"],
#     "gear": ["geta", "kimono", "lantern", "obi"],
#     "origin": ["japanese"],
#     "pose": ["stooping forward, lantern raised beside its blank head, its face hanging from the other hand"],
#     "race": ["nopperabo"],
#     "role": ["spirit"]}}
#  ]}
# ///
