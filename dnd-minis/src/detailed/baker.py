"""Baker (#1685), Small NPC, 25 mm base: a halfling baker hauling the morning's loaves out of the oven on a long peel. A
mouse has come out with them, sitting on the best loaf, and the cat sleeps through it against the bread basket.

Floppy flour cap, curls and whiskers, sleeves rolled above the elbow, a long apron with floury handprints, a towel
through the apron string, bare hairy feet. Base: brick hearth with a fire, basket of bread, tipped flour sack.

Townsfolk NPC of the Bakery (`village:rustic_bakery`); the SRD has no baker, so the base carries the Commoner stand-in
(HP 4).
"""
from detailkit import rustmodel

META = {"name": "Baker", "diam": 25.0, "size": "S", "height": 16.8, "color": (176, 146, 108)}
TAGS = {"category": "npc", "race": "halfling", "creature_type": "humanoid", "role": "baker", "armor": "none",
        "weapons": [], "gear": ["peel", "loaves", "towel", "bread basket", "flour sack"],
        "features": ["flour cap", "apron with handprints", "rolled sleeves", "bare hairy feet", "mouse on a loaf",
                     "sleeping cat", "brick hearth"],
        "pose": "leaning back to haul three loaves out of the oven on a peel"}


def build():
    return rustmodel.build("baker")  # dnd-models/src/models/baker.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/baker.py",
#  "items": [
#   {"id": "detail:baker", "name": "Baker", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 16.8, "preview": "dnd-minis/previews/detail/baker.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["apron with handprints", "bare hairy feet", "brick hearth", "flour cap", "mouse on a loaf", "rolled sleeves", "sleeping cat"],
#     "gear": ["bread basket", "flour sack", "loaves", "peel", "towel"],
#     "pose": ["leaning back to haul three loaves out of the oven on a peel"],
#     "race": ["halfling"],
#     "role": ["baker"]}}
#  ]}
# ///
