"""Plague Doctor (#2512), Medium NPC, 25 mm base: a beak-masked physician halted on a cobbled street, a
crook-topped staff planted in the right hand with a smoking censer slung from the crook, the left hand
holding a round-bellied flask of physic up to the light, the mask turned to look at it.

Coat: one waxed-cloth surface (`Robe`), an elliptical profile swept up a slightly swaying centre line,
with irregular folds that start at the belt and deepen toward the hem, a lapped front with buttons, and a
front vent that opens on the boots. Over it a shoulder cape (a second `Robe`) with a turned hem and a high
collar. Sleeves: loose, creased at the elbow, ending in turned-back cuffs over gauntlets. Head: a leather
hood under a flat, wavy, wide-brimmed hat with a buckled band; the mask has a long down-curved beak with a
stitched side seam, a ridge, breathing holes, two rimmed glass eyes and a strap round the hood. Gear: belt
with buckle, three stoppered vials and a pouch, a cross-strapped satchel on the left hip.

Base (cobblestone): a rat sitting up to look at him, a skull and a dropped herb bundle.

Townsfolk NPC; the SRD has no plague doctor, so the base carries the Commoner stand-in (HP 4), as the
Herbalist does.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Plague Doctor", "diam": 25.0, "size": "M", "height": 31.0, "color": (112, 108, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "healer",
        "weapons": ["staff"], "gear": ["censer", "flask", "vials", "satchel", "pouch"], "armor": "none",
        "features": ["beaked mask", "wide-brimmed hat", "long coat", "shoulder cape", "gauntlets"],
        "pose": "standing, holding up a flask"}
INFO = {}


def build():
    return rustmodel.build("plague_doctor", INFO)  # dnd-models/src/models/plague_doctor.rs


def measure_height(m):
    """Top of the hat above the base top (the staff's crook excluded)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/plague_doctor.py",
#  "items": [
#   {"id": "detail:plague_doctor", "name": "Plague Doctor", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/plague_doctor.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["beaked mask", "gauntlets", "long coat", "shoulder cape", "wide-brimmed hat"],
#     "gear": ["censer", "flask", "pouch", "satchel", "vials"],
#     "pose": ["standing, holding up a flask"],
#     "race": ["human"],
#     "role": ["healer"],
#     "weapons": ["staff"]}}
#  ]}
# ///
