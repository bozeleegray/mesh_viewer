"""Gladiator, Medium, 25 mm base: an arena champion in a low fighting lunge, left foot forward, a round
shield braced high on the left arm and a spear drawn back overhand at head height in the right fist, the
point levelled forward over the shield rim for the thrust.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`, `head_ops`),
heavy in the chest and shoulders. Armour (studded leather, SRD 5.1): a moulded leather cuirass over the
ribcage with a rolled lower edge and rows of domed studs front and back; a broad belt with a square plate;
a skirt of leather strips (pteruges) hanging from the belt, each with a stud near its tip. The spear arm
is sheathed in a manica of overlapping bands from the shoulder to the wrist, under a tall, curved
shoulder guard that rises beside the head. The forward (left) leg wears a greave with a knee disc and a
rolled top edge; the other shin is bound in cloth wraps. Low laced sandal-boots.

Head: an open-faced helmet (rounded skull, a broad flat brim, cheek-guard lobes, a tall crest fin from brow
to nape with a forward-curling front and grooved sides) over a short-bearded face set in a scowl.

Spear: an ash shaft with a leaf-shaped blade (midrib, socket and two binding rings) and a butt spike.
Shield: a round parma with a domed boss, a raised inner ring, a rolled rim and a ring of rivets.

Base (earth, as arena sand): a dropped wooden practice sword, scuffed drag marks and a few stones.

SRD 5.1 Gladiator (HP 112).

Conventions: millimetres, Z up, the gladiator faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gladiator", "diam": 25.0, "size": "M", "height": 30.0, "color": (150, 128, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "gladiator",
        "weapons": ["spear", "shield"], "gear": ["crested helmet", "manica", "greave", "shoulder guard", "belt",
        "practice sword"], "armor": "leather", "features": ["beard", "studs", "pteruges", "sandals", "muscular"],
        "pose": "lunging, spear drawn back"}
INFO = {}


def build():
    return rustmodel.build("gladiator", INFO)  # dnd-models/src/models/gladiator.rs


def measure_height(m):
    """Top of the helmet crest above the base top (the spear excluded)."""
    return INFO.get("helmet_top")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gladiator.py",
#  "items": [
#   {"id": "detail:gladiator", "name": "Gladiator", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/gladiator.jpg", "hp": 112, "armor_class": 16, "challenge": 5.0, "stat_block": "Gladiator (SRD 5.1)", "engraved": "HP 112",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["desert", "urban"],
#     "features": ["beard", "muscular", "pteruges", "sandals", "studs"],
#     "gear": ["belt", "crested helmet", "greave", "manica", "practice sword", "shoulder guard"],
#     "pose": ["lunging, spear drawn back"],
#     "race": ["human"],
#     "role": ["gladiator"],
#     "weapons": ["shield", "spear"]}}
#  ]}
# ///
