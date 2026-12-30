"""Giant Constrictor Snake (#1092), Huge beast on the 50 mm base of the other Huge figures: which of the two is the statue? The snake has
squeezed the stone warrior in a ruined temple and found no give in it. The cook of an expedition stands on a broken column in the same
pose and does not breathe while the snake's tongue tries his cheek.

- Snake: one body along a line, from the tail on the pavement in two and three quarter turns round plinth and statue, then over in an
  arch to the cook. Rows of scales, saddles with a raised edge down the back, belly plates. Mouth shut, corner drawn up, one brow
  raised, slit pupils, heat pits in the lip, forked tongue.
- Statue: warrior with crested helmet, cuirass, round shield with a crack from the rim, sword with its point broken off.
- Cook: a pot with a scrubbing brush on it for the helmet, a lid for the shield, a wooden spoon for the sword; moustache, apron, sweat
  on the temple, only his eyes move. A bird has settled on the spoon, as on any statue.
- Base: uneven pavement with a crack, the head of another statue that did have some give in it, the stump of a fluted column with ivy,
  rubble, grass.

Statistics: name, size and hit points (HP 60) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Constrictor Snake", "diam": 50.0, "size": "L", "height": 21.6, "color": (124, 116, 78)}
TAGS = {"category": "monster", "race": "constrictor snake", "creature_type": "beast", "role": "grappler", "armor": "none",
        "weapons": ["bite", "constrict"], "gear": ["pot", "pot lid", "wooden spoon", "scrubbing brush"],
        "features": ["coils", "scales", "saddle pattern", "belly scutes", "forked tongue", "statue", "cook", "bird", "broken column", "ivy"],
        "pose": "coiled round a statue, its tongue on the cheek of a cook who poses as another one"}
INFO = {}


def build():
    return rustmodel.build("giant_constrictor_snake", INFO)  # dnd-models/src/models/giant_constrictor_snake.rs


def measure_height(m):
    """Highest point of the snake's back above the base top (statue, cook and bird excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_constrictor_snake.py",
#  "items": [
#   {"id": "detail:giant_constrictor_snake", "name": "Giant Constrictor Snake", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 21.6, "hp": 60, "armor_class": 12, "challenge": 2.0, "stat_block": "Giant Constrictor Snake (SRD 5.1)", "engraved": "HP 60",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["forest", "jungle", "ruins", "swamp", "water"],
#     "features": ["belly scutes", "bird", "broken column", "coils", "cook", "forked tongue", "ivy", "saddle pattern", "scales", "statue"],
#     "gear": ["pot", "pot lid", "scrubbing brush", "wooden spoon"],
#     "pose": ["coiled round a statue, its tongue on the cheek of a cook who poses as another one"],
#     "race": ["constrictor snake"],
#     "role": ["grappler"],
#     "weapons": ["bite", "constrict"]}}
#  ]}
# ///
