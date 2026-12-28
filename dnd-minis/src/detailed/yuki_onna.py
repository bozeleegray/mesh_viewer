"""Yuki-onna, Medium, 25 mm base: the snow woman of Japanese folklore, a pale spirit who appears to
travellers lost in a blizzard and breathes on them a frost that freezes them where they stand. She
stoops here over a man who sat down in the snow to rest, and blows her breath to him off her open palm.

Detail pass (modelled from scratch; she was a stock human body in a plain tube of a robe):
- Pose: gliding, leaning over her victim, the whole figure one curve from the train of the robe to the brow.
- Face: young, smooth and still, with lowered lids and pursed lips.
- Robe: a burial kimono, closed right over left as for the dead, with folds sweeping back into a train and
  snow crystals worked into the cloth; wide sash with cord and knot; long furisode sleeves, open at the wrist.
  There are no feet: the hem goes to pieces in whirling snow.
- Hair: centre parting, a lock before each shoulder, the rest streaming off down the wind to her left.
- Breath: strands of frost twisting down round one another from her lips over her fingers to the
  man's hat, with six-armed snow crystals riding on it.
- Traveller: huddled in a straw cape (mino) under a snow-laden straw hat (kasa) hung with icicles, his staff
  frozen in beside him.
- Base: wind-carved drifts, and a snow-viewing lantern (yukimi-doro) with three legs under a cap of snow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. All heights are above the base top.
"""
from detailkit import rustmodel

META = {"name": "Yuki-onna", "diam": 25.0, "size": "M", "height": 24.0, "color": (214, 222, 232)}
TAGS = {"category": "monster", "race": "yuki-onna", "creature_type": "fey", "role": "spirit",
        "weapons": ["frost breath"], "gear": ["kimono", "obi"], "armor": "none",
        "features": ["long hair", "frost breath", "ice crystals", "snowdrift", "frozen traveller", "stone lantern"],
        "pose": "gliding, stooping over a frozen traveller, blowing frost off her palm"}
INFO = {}


def build():
    return rustmodel.build("yuki_onna", INFO)  # dnd-models/src/models/yuki_onna.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yuki_onna.py",
#  "items": [
#   {"id": "detail:yuki_onna", "name": "Yuki-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/yuki_onna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic"],
#     "features": ["frost breath", "frozen traveller", "ice crystals", "long hair", "snowdrift", "stone lantern"],
#     "gear": ["kimono", "obi"],
#     "origin": ["japanese"],
#     "pose": ["gliding, stooping over a frozen traveller, blowing frost off her palm"],
#     "race": ["yuki-onna"],
#     "role": ["spirit"],
#     "weapons": ["frost breath"]}}
#  ]}
# ///
