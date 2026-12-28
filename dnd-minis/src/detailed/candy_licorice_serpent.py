"""Licorice Serpent, Large, 50 mm base: a constrictor of twisted black licorice, six strands wound as tight as cable.
Somebody has been eating it from the tail end. The halfling sits astride its coils with a napkin round the neck, cheeks
full, and winds the unraveled strands on a fork like spaghetti. The serpent has only just found out: the head has come
round, jaws wide, and the tongue is a hand's breadth from the fork. The halfling's eyes have seen it; the head does not
dare to turn, and one strand is still between the lips.

The body is one seamless cable with the ridges of the nozzle on every strand. The tail comes apart over the halfling's
lap; two of the ends are bitten off. In the middle of the coil stands the picnic basket on its cloth, with a bottle and
more sweets; layered sweets lie about, two of them tried already.

Base: piped frosting with sprinkles. Original design. Stand-in stat block: Constrictor Snake.

Conventions: millimetres, Z up, the base front is -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Licorice Serpent", "diam": 50.0, "size": "L", "height": 26.5, "color": (74, 62, 78)}
TAGS = {"category": "monster", "race": "licorice serpent", "creature_type": "beast", "role": "constrictor",
        "weapons": ["bite", "constriction"], "gear": ["layered sweets", "picnic basket", "fork", "napkin"], "armor": "none",
        "features": ["twisted strands", "fangs", "forked tongue", "unraveled tail", "halfling eating its tail"],
        "pose": "head coming round on the halfling who eats its tail"}


def build():
    return rustmodel.build("candy_licorice_serpent")  # dnd-models/src/models/candy_licorice_serpent.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_licorice_serpent.py",
#  "items": [
#   {"id": "detail:candy_licorice_serpent", "name": "Licorice Serpent", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.5, "hp": 13, "armor_class": 12, "challenge": 0.25, "stat_block": "Constrictor Snake (SRD 5.1)", "engraved": "HP 13 (Constrictor Snake)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["feywild", "forest", "swamp"],
#     "features": ["fangs", "forked tongue", "halfling eating its tail", "twisted strands", "unraveled tail"],
#     "gear": ["fork", "layered sweets", "napkin", "picnic basket"],
#     "pose": ["head coming round on the halfling who eats its tail"],
#     "race": ["licorice serpent"],
#     "role": ["constrictor"],
#     "theme": ["candy"],
#     "weapons": ["bite", "constriction"]}}
#  ]}
# ///
