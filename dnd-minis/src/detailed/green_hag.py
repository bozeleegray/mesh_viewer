"""Green Hag, Medium, 25 mm base: a hunched, gaunt crone in swamp rags stooping over a bubbling
cauldron, leaning on a gnarled staff crowned with an animal skull in her right hand, the left hand
hooked over the pot, long clawed fingers spread as she casts a pinch of something into the brew.

Body on the clothed human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`,
`fist_ops`): a stooped back, a forward-thrust head, bony arms. Face: a long hooked nose with a wart,
a jutting chin, sunken cheeks, deep-set eyes under a heavy brow, a thin wide mouth with a snaggle
tooth, big pointed ears. Long, lank, matted hair hanging forward over the shoulders and down the back.
The free hand is the ghoul's long, knuckled, clawed hand (`ghoul._hand`). Clothing: a ragged dress to
the ankles in pipe folds torn into tatters at the hem, a shawl over the hunched shoulders with a
fringe of tatters, bare bony feet with long toes. Staff: a crooked branch with knots, a cord binding,
an antlered skull on top and two charms hanging from it.

Base (earth): the swamp bank: a three-legged iron cauldron over a small fire of sticks, its brew
bubbling (domed blisters and a burst bubble), a toad, mushrooms and a scatter of bones.

Detail pass (#757): folds over the bent knees (the cloth tight over each knee and falling from it,
sagging folds slung between them); the shawl's rolled edge and tattered fringe, found on the surface of
the hump; matted, knotted, clumped hair; more bubbles and wisps of steam on the brew; extra antler tines
and larger charms with beads; a bigger wart, a second on the cheek, eye glints. FDM: thicker fire sticks
and brew, no snaggle tooth, a blunter nose hook.

Engraved HP 82 (SRD 5.1 Green Hag).

Conventions: millimetres, Z up, the hag faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Green Hag", "diam": 25.0, "size": "M", "height": 25.0, "color": (118, 132, 96)}
TAGS = {"category": "monster", "race": "green hag", "creature_type": "fey", "role": "spellcaster",
        "weapons": ["claws", "staff"], "gear": ["cauldron", "skull staff", "charms", "rags", "shawl"], "armor": "none",
        "features": ["hooked nose", "warts", "long claws", "lank hair", "hunched", "cauldron"],
        "pose": "stooping over a cauldron, leaning on a staff"}
INFO = {}


def build():
    return rustmodel.build("green_hag", INFO)  # dnd-models/src/models/green_hag.rs


def measure_height(m):
    """Crown of the head above the base top (hump and staff excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/green_hag.py",
#  "items": [
#   {"id": "detail:green_hag", "name": "Green Hag", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/green_hag.jpg", "hp": 82, "armor_class": 17, "challenge": 3.0, "stat_block": "Green Hag (SRD 5.1)", "engraved": "HP 82",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["slashing"],
#     "environment": ["caves", "feywild", "forest", "hills", "jungle", "ruins", "shadowfell", "swamp", "urban"],
#     "features": ["cauldron", "hooked nose", "hunched", "lank hair", "long claws", "warts"],
#     "gear": ["cauldron", "charms", "rags", "shawl", "skull staff"],
#     "pose": ["stooping over a cauldron, leaning on a staff"],
#     "race": ["green hag"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "staff"]}}
#  ]}
# ///
