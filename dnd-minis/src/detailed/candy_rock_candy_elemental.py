"""Rock Candy Elemental, Large, 50 mm base: sugar crystals grown on a skeleton of swizzle sticks until they stood up and
walked. A dwarf prospector took it for a seam and drove a pick into it. Now the pick is stuck in its raised fist, the
dwarf dangles from the haft with both legs running, and the other hand is coming round with fingers of crystal.

The elemental: long crystals and a crust of small ones on every stick, knobs of the sticks bare at elbows and knees,
slabs across the breast, a crown of points over cut-stone eyes and a jaw full of teeth. Two of the sticks still stand out
of its back, one with the clothes peg that held it across the mouth of the jar.

Base: piped frosting; one foot is still in the broken jar it grew in, its lid lies in front. Splinters of glass, crystal
clusters, chips from the pick, the dwarf's lantern. Original design. Stand-in stat block: Earth Elemental.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Rock Candy Elemental", "diam": 50.0, "size": "L", "height": 40.0, "color": (120, 170, 204)}
TAGS = {"category": "monster", "race": "rock candy elemental", "creature_type": "elemental", "role": "brute",
        "weapons": ["crystal fists"], "gear": ["swizzle sticks", "pickaxe", "jar", "lantern"], "armor": "none", "features": ["sugar crystals", "crystal crown", "sticks", "dangling dwarf", "broken jar"],
        "pose": "lifting a dwarf by the pick stuck in its fist"}


def build():
    return rustmodel.build("candy_rock_candy_elemental")  # dnd-models/src/models/candy_rock_candy_elemental.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_rock_candy_elemental.py",
#  "items": [
#   {"id": "detail:candy_rock_candy_elemental", "name": "Rock Candy Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "hp": 126, "armor_class": 17, "challenge": 5.0, "stat_block": "Earth Elemental (SRD 5.1)", "engraved": "HP 126 (Earth Elemental)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "feywild", "mountain"],
#     "features": ["broken jar", "crystal crown", "dangling dwarf", "sticks", "sugar crystals"],
#     "gear": ["jar", "lantern", "pickaxe", "swizzle sticks"],
#     "immunity": ["poison"],
#     "pose": ["lifting a dwarf by the pick stuck in its fist"],
#     "race": ["rock candy elemental"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["brute"],
#     "theme": ["candy"],
#     "vulnerability": ["thunder"],
#     "weapons": ["crystal fists"]}}
#  ]}
# ///
