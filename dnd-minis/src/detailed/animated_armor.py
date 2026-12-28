"""Animated Armor, Medium, 25 mm base: an empty suit of plate that has stepped down off its stand and is
advancing on the party, longsword raised for a blow.

Pose: a long, heavy stride with the left foot forward, the torso leaning into the step and turned a
little to its right, so the raised sword arm is drawn back. The right gauntlet holds a longsword high
beside the helm, the blade angled up and back over the shoulder (a high guard, ready to cut). The left
arm reaches out at the viewer, gauntlet open and fingers hooked like claws. The helm is bowed toward
its target.

Armour (no body inside): a closed armet whose skull carries a low keel ridge and a riveted brow band; a
pointed visor with a deep eye slit and a row of breaths on the right cheek, pivot rivets at the sides;
the helm is hollow behind the slit, so it reads dark and empty. A three-lame gorget. A breastplate with
a medial ridge and a plackart line, a rolled neck edge, and a breach punched through its left side: a
jagged, bent-in hole that opens onto the hollow inside. Pauldrons (a dome and three lames, a rolled
edge), rerebraces, couters with a fan wing, vambraces, flared gauntlet cuffs with knuckle plates.
Three fauld lames and two tassets, cuisses with lame lines, poleyns with side wings, greaves with a
shin ridge, and sabatons of overlapping lames with a pointed toe. Rivets on the lames. A thin wisp of
the binding spirit curls out of the breach.

Base (flagstone, a dungeon armoury floor): the toppled wooden armour stand it stepped off (a post with
a shoulder yoke and a cross-foot, the post snapped with a splintered end), and a few loose rivets.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Animated Armor", "diam": 25.0, "size": "M", "height": 33.0, "color": (150, 150, 156)}
TAGS = {"category": "monster", "race": "animated armor", "creature_type": "construct", "role": "guardian",
        "weapons": ["longsword"], "gear": ["armor stand"], "armor": "plate", "features": ["helm", "magic effect"],
        "pose": "advancing"}
INFO = {}


def build():
    return rustmodel.build("animated_armor", INFO)  # dnd-models/src/models/animated_armor.rs


def measure_height(m):
    """Top of the helm above the base top (the raised sword point is higher)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/animated_armor.py",
#  "items": [
#   {"id": "detail:animated_armor", "name": "Animated Armor", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/animated_armor.jpg", "hp": 33, "armor_class": 18, "challenge": 1.0, "stat_block": "Animated Armor (SRD 5.1)", "engraved": "HP 33",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["laboratory", "ruins", "temple"],
#     "features": ["helm", "magic effect"],
#     "gear": ["armor stand"],
#     "immunity": ["poison", "psychic"],
#     "pose": ["advancing"],
#     "race": ["animated armor"],
#     "role": ["guardian"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
