"""Shield Guardian, Large, 50 mm base: a hulking bodyguard construct of seasoned timber bound in bronze,
planted in a wide guarding stance on a temple dais, a great tower shield braced forward on its right arm
and its left arm drawn back over its shoulder with a heavy bronze maul-fist, the socket of its master's amulet glowing in
its chest. Gears turn at its shoulders, elbows and knees, and a domed helm with three eye-slits sits low
between its shoulders.

Body on the human kit's joints (`human.solve_pose`, scaled to Large) built as a construct in a low, wide,
hunched stance with broad, heavy shoulders: timber limb segments (tapered cylinders with plank grooves)
bound by bronze bands with rivets, toothed gear wheels at the shoulders, elbows and knees, heavy shoulder
blocks under three layered, riveted bronze pauldron lames, a barrel chest of staves bound in hoops with a
round amulet socket and rune-etched plate, and on its back a riveted boiler hatch with vents and an exposed
drive gear. Waist: a narrow core with a segmented spine column up the back, a piston either side (cylinder
on the chest, rod into the pelvis) and a gear turning in the belly. A fauld of bronze lames, block feet
with bronze toe caps. Head: a squat domed helm with a heavy brow guard over three deep eye-slits, a lens
recessed in each, a crest ridge and curved horns. Shield: a tall tower shield curved round an arc of
vertical strips, bronze-rimmed and studded, with a boss inside an emblem ring and a sunburst of rays,
battle damage (a hacked notch, gouges, a split strip) and two buckled straps to the forearm. Left hand:
a massive flanged bronze maul-fist, drawn back over the shoulder to strike.

Base (flagstone): a temple dais step curving round the back of the base, with a bead moulding along its
carved edge and incised runes on the tread; an offering bowl on a pedestal heaped with petals, and petals
strewn across the floor.

FDM: no plank or stave grooves, vents or eye lenses; thicker lames, hoops, gear teeth and horns.

Engraved HP 142 (SRD 5.1 Shield Guardian).

Conventions: millimetres, Z up, the guardian faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shield Guardian", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 120, 84)}
TAGS = {"category": "monster", "race": "shield guardian", "creature_type": "construct", "role": "bodyguard",
        "weapons": ["fists"], "gear": ["tower shield", "amulet"], "armor": "plate",
        "features": ["timber body", "bronze bands", "gears", "domed helm", "amulet socket"], "pose": "guarding, shield braced"}
INFO = {}


def build():
    return rustmodel.build("shield_guardian", INFO)  # dnd-models/src/models/shield_guardian.rs


def measure_height(m):
    """Crown of the helm above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shield_guardian.py",
#  "items": [
#   {"id": "detail:shield_guardian", "name": "Shield Guardian", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 142, "armor_class": 17, "challenge": 7.0, "stat_block": "Shield Guardian (SRD 5.1)", "engraved": "HP 142",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["laboratory", "ruins", "temple", "tomb", "urban"],
#     "features": ["amulet socket", "bronze bands", "domed helm", "gears", "timber body"],
#     "gear": ["amulet", "tower shield"],
#     "immunity": ["poison"],
#     "pose": ["guarding, shield braced"],
#     "race": ["shield guardian"],
#     "role": ["bodyguard"],
#     "weapons": ["fists"]}}
#  ]}
# ///
