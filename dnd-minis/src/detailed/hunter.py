"""Hunter (#49), Medium, 25 mm base: a village hunter stalking forward, left foot leading, a strung
shortbow held low in the left hand with an arrow nocked and the right hand at the string.

Deep hood with the face visible inside it (brow, eyes, short beard); a fur mantle over the shoulders
with directional fur clumps, a ragged hem and an antler-tine toggle at the throat. Leather jerkin with
laced front, stitched side seams and a split skirt; belt with a buckle and a knife in a sheath; laced
archer's bracer on the bow arm; trousers and turned-down boots. Back quiver (mouth over the right
shoulder) with crude arrows, on a strap crossing the chest. A brace of two rabbits hangs by their hind
feet from the right hip. Earth (forest floor) base with a fern.

Realism pass: a weathered face (open eyes under a heavy brow, crow's feet, nasolabial folds) with a
scar through the left eyebrow and a combed, grooved beard; a pheasant tail feather tucked into the
left side of the hood. Shins cross-gartered over the trousers above the boots, three horn toggles on
each boot shaft, a sewn leather patch on the forward knee, a cut-leather fringe round the hem of the
split skirt, a centre-back seam and yoke stitching on the jerkin. On the belt: an ox-horn hunting
horn with brass bands, mouthpiece and carrying cord (left rear), a fox tail hanging at the back, and
a flap pouch with a toggle (right rear). Base: a line of cloven deer slots pressed into the earth, a
fallen forked twig and a mossy stone.

Conventions: millimetres, Z up, the hunter faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Hunter", "diam": 25.0, "size": "M", "height": 31.0, "color": (146, 132, 108)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "hunter",
        "weapons": ["shortbow", "knife"], "gear": ["quiver", "arrows", "rabbits", "bracer", "hunting horn", "pouch", "fox tail"],
        "armor": "leather", "features": ["hood", "beard", "fur", "boots", "feather", "scar", "fringe"], "pose": "stalking"}
INFO = {}


def build():
    return rustmodel.build("hunter", INFO)  # dnd-models/src/models/hunter.rs


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 1 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hunter.py",
#  "items": [
#   {"id": "detail:hunter", "name": "Hunter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["beard", "boots", "feather", "fringe", "fur", "hood", "scar"],
#     "gear": ["arrows", "bracer", "fox tail", "hunting horn", "pouch", "quiver", "rabbits"],
#     "pose": ["stalking"],
#     "race": ["human"],
#     "role": ["hunter"],
#     "weapons": ["knife", "shortbow"]}}
#  ]}
# ///
