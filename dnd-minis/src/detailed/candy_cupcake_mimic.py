"""Cupcake Mimic, Medium, 25 mm base: the only cupcake on the plate that nobody baked. The paper case has split into a
ring of fangs, a long tongue unrolls across the frosting toward the next guest, two sticky arms drag it forward, and
the cherry on top has opened to show an eye.

Built from the confectionery kit (`candy.py`, #481): a pleated paper case, a piped swirl of frosting tilted back as
the upper jaw, sprinkles, a wafer stick.

Base: piped frosting with sprinkles. Original design. Stand-in stat block: Mimic.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cupcake Mimic", "diam": 25.0, "size": "M", "height": 21.0, "color": (214, 132, 160)}
TAGS = {"category": "monster", "race": "cupcake mimic", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "sticky pseudopods"], "gear": ["wafer stick"], "armor": "none",
        "features": ["paper case", "piped frosting", "fangs", "long tongue", "cherry eye"], "pose": "lunging, jaws open"}


def build():
    return rustmodel.build("candy_cupcake_mimic")  # dnd-models/src/models/candy_cupcake_mimic.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_cupcake_mimic.py",
#  "items": [
#   {"id": "detail:candy_cupcake_mimic", "name": "Cupcake Mimic", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/candy_cupcake_mimic.jpg", "hp": 58, "armor_class": 12, "challenge": 2.0, "stat_block": "Mimic (SRD 5.1)", "engraved": "HP 58 (Mimic)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["acid", "bludgeoning", "piercing"],
#     "environment": ["feywild", "urban"],
#     "features": ["cherry eye", "fangs", "long tongue", "paper case", "piped frosting"],
#     "gear": ["wafer stick"],
#     "immunity": ["acid"],
#     "pose": ["lunging, jaws open"],
#     "race": ["cupcake mimic"],
#     "role": ["ambusher"],
#     "theme": ["candy"],
#     "weapons": ["bite", "sticky pseudopods"]}}
#  ]}
# ///
