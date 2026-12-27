"""Licorice Serpent, Large, 50 mm base: a constrictor of twisted black licorice, six strands wound as tight as cable.
It rises out of its own coils to strike, jaws wide, a forked red-lace tongue between its fangs. The tail has come
unraveled into loose strands, and layered licorice sweets lie in the loops of its body.

Built from the confectionery kit (`candy.py`, #481): one seamless tube with the strands cut into it, a smooth viper's
head, layered sweets.

Base: piped frosting with sprinkles. Original design. Stand-in stat block: Constrictor Snake.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Licorice Serpent", "diam": 50.0, "size": "L", "height": 27.0, "color": (74, 62, 78)}
TAGS = {"category": "monster", "race": "licorice serpent", "creature_type": "beast", "role": "constrictor",
        "weapons": ["bite", "constriction"], "gear": ["layered sweets"], "armor": "none",
        "features": ["twisted strands", "fangs", "forked tongue", "unraveled tail"], "pose": "rearing out of its coils to strike"}


def build():
    return rustmodel.build("candy_licorice_serpent")  # dnd-models/src/models/candy_licorice_serpent.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_licorice_serpent.py",
#  "items": [
#   {"id": "detail:candy_licorice_serpent", "name": "Licorice Serpent", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/candy_licorice_serpent.jpg", "hp": 13, "armor_class": 12, "challenge": 0.25, "stat_block": "Constrictor Snake (SRD 5.1)", "engraved": "HP 13 (Constrictor Snake)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["feywild", "forest", "swamp"],
#     "features": ["fangs", "forked tongue", "twisted strands", "unraveled tail"],
#     "gear": ["layered sweets"],
#     "pose": ["rearing out of its coils to strike"],
#     "race": ["licorice serpent"],
#     "role": ["constrictor"],
#     "theme": ["candy"],
#     "weapons": ["bite", "constriction"]}}
#  ]}
# ///
