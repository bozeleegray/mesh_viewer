"""Human Monk (#30), Medium, 25 mm base: a martial-arts monk in a deep horse stance (feet wide, toes
turned out, knees bent out over the toes, hips low, back upright), the right fist driven straight
forward at chest height (palm down) and the left fist chambered at the hip (palm up, elbow back).

Head: bald, with ears; a focused expression (brows drawn down and together, a crease between them,
a set mouth), the chin a little down, eyes on the punch.

Body: a wrapped gi jacket whose crossed lapels (a raised collar band, left over right) run from behind
the neck down across the chest to the opposite hip; the jacket skirt below the sash, closed with an
overlap edge; sleeves ending just below the elbow in a hemmed, open cuff, with long folds and a slight sag. A wide sash round the waist
tied in a knot at the left front with two hanging ends. Loose trousers bloused at mid-shin. Forearms
and shins wrapped in bandage turns. Bare feet with five toes and nail dents. Flagstone base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""


from detailkit import rustmodel

META = {"name": "Human Monk", "diam": 25.0, "size": "M", "height": 31.0, "color": (136, 126, 112)}
TAGS = {"category": "hero", "race": "human", "creature_type": "humanoid", "role": "monk",
        "weapons": [], "gear": ["sash", "bandage wraps"], "armor": "none", "features": ["bald", "gi", "barefoot"], "pose": "horse stance"}
INFO = {}


def build():
    return rustmodel.build("human_monk", INFO)  # dnd-models/src/models/human_monk.rs


def measure_height(m):
    """Crown of the bald head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/human_monk.py",
#  "items": [
#   {"id": "detail:human_monk", "name": "Human Monk", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["bald", "barefoot", "gi"],
#     "gear": ["bandage wraps", "sash"],
#     "pose": ["horse stance"],
#     "race": ["human"],
#     "role": ["monk"]}}
#  ]}
# ///
