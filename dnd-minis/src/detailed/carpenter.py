"""Carpenter (#1710), Medium human on a 25 mm base, a new NPC: she planes a door plank and meets a colleague.

She leans into the stroke, right hand on the tote of the jack plane, left on its horn, right leg stretched back. One long
shaving comes out of the throat, falls over the front edge of the plank and curls down to the floor in loops. A woodpecker
has started on the other end of the plank; the plane has stopped short of its beak, and she gives it the look. Sleeves
tied up, leather apron with a folding rule in the pocket, mallet in a loop at the hip, pencil behind the right ear, hair
pinned up in a knot. Base: floorboards, two sawhorses, a screw clamp, a handsaw left standing in a beam, spare boards,
curls of wood. She belongs to the Carpenter's Workshop of the Rustic Town.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no carpenter.

Conventions: millimeters, Z up. The plank lies along X; she stands behind it, turned 48 degrees from -Y toward +X.
"""
from detailkit import rustmodel

META = {"name": "Carpenter", "diam": 25.0, "size": "M", "height": 23.0, "color": (164, 124, 82)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "carpenter", "armor": "none",
        "weapons": ["none"],
        "gear": ["jack plane", "folding rule", "mallet", "pencil", "handsaw", "clamp", "sawhorses", "door plank"],
        "features": ["leather apron", "rolled sleeves", "hair knot", "long curled shaving", "woodpecker on the plank"],
        "pose": "leaning into the stroke of a plane, glaring at a woodpecker"}


def build():
    return rustmodel.build("carpenter")  # dnd-models/src/models/carpenter.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/carpenter.py",
#  "items": [
#   {"id": "detail:carpenter", "name": "Carpenter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["hair knot", "leather apron", "long curled shaving", "rolled sleeves", "woodpecker on the plank"],
#     "gear": ["clamp", "door plank", "folding rule", "handsaw", "jack plane", "mallet", "pencil", "sawhorses"],
#     "pose": ["leaning into the stroke of a plane, glaring at a woodpecker"],
#     "race": ["human"],
#     "role": ["carpenter"]}}
#  ]}
# ///
