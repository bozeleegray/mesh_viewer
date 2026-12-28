"""Mari Lwyd, Medium, 25 mm base: the "grey mare" of the Welsh midwinter wassailing custom, a horse's skull on a
pole carried by a bearer hidden under a white sheet, going from door to door at night to trade insults in verse.
Here it is the monster of the tale: what holds the lantern under the sheet has no flesh on its hand.

Detail pass:
- Skull: a horse's, built from its side and plan outlines: flat forehead and long nasal bones ending in a free
  spike over the open nose, deep cheeks with facial crests, bony cheek arches standing off the temples, cheek teeth
  and incisors with the toothless gap between them, and a hinged lower jaw with deep rounded angles, dropped open.
  Glass-bauble eyes with drilled pupils bulge in rimmed orbits.
- Sheet: one hanging cloth. Folds start at the bell collar, spread and deepen to an uneven, wind-blown hem, and the
  cloth hangs in a curtain from the raised right arm. The bearer's boots show under the hem.
- Trimmings: cupped cloth ears, a holly crown with berries, a bridle with rosettes, a collar of bells, and long
  ribbons lying over the folds of the back.
- Base (cobbles): the doorstep of the house it is calling at, with the wassail bowl knocked over, apples, and snow
  drifted against the step and the hem.
In FDM the folds are shallower, the upper cheek teeth are a grooved bar and the lower ones are left out, and the straps, ribbons, rims, ears and lantern are thicker.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mari Lwyd", "diam": 25.0, "size": "M", "height": 22.0, "color": (210, 206, 196)}
TAGS = {"category": "monster", "race": "mari lwyd", "creature_type": "undead", "role": "night visitor",
        "weapons": ["bite"], "gear": ["sheet", "ribbons", "bells", "holly", "lantern"], "armor": "none",
        "features": ["horse skull", "bauble eyes", "sheet", "ribbons", "snapping jaw", "skeletal hand"],
        "pose": "looming at a doorstep, jaw open, lantern raised"}
INFO = {}


def build():
    return rustmodel.build("mari_lwyd", INFO)  # dnd-models/src/models/mari_lwyd.rs


def measure_height(m):
    """Top of the ears above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mari_lwyd.py",
#  "items": [
#   {"id": "detail:mari_lwyd", "name": "Mari Lwyd", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/mari_lwyd.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["arctic", "urban"],
#     "features": ["bauble eyes", "horse skull", "ribbons", "sheet", "skeletal hand", "snapping jaw"],
#     "gear": ["bells", "holly", "lantern", "ribbons", "sheet"],
#     "origin": ["britannic"],
#     "pose": ["looming at a doorstep, jaw open, lantern raised"],
#     "race": ["mari lwyd"],
#     "role": ["night visitor"],
#     "weapons": ["bite"]}}
#  ]}
# ///
