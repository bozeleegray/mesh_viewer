"""Cupcake Mimic, Medium, 25 mm base: the only cupcake on the plate that nobody baked. A mouse came for the treat whose
flag says EAT ME, and is being reeled in: the tongue has gone twice round its waist and lifted its hindquarters off the
plate while its claws rip the lace doily. The mimic props itself up on one sticky arm and holds the fork ready in the
other.

The case is pleated paper, torn where the arms broke through. The frosting is the upper jaw: a rope piped with a star
nozzle, melting over the gum, with a ribbed palate, fangs, strings of slobber, a lidded cherry for the main eye, two
small eyes between the turns, sprinkles and a rolled wafer.

Base: a plate with a lace doily, crumbs, sprinkles, and the skull and bones of the last mouse. Original design. Stand-in
stat block: Mimic.

Print: resin with light supports under the flag, the upper jaw, the raised hind foot, the mouse's belly and chin, and the
drips; FDM with tree supports in the same places.
"""
from detailkit import rustmodel

META = {"name": "Cupcake Mimic", "diam": 25.0, "size": "M", "height": 26.7, "color": (214, 132, 160)}
TAGS = {"category": "monster", "race": "cupcake mimic", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "sticky pseudopods", "fork"], "gear": ["fork", "flag", "wafer stick"], "armor": "none",
        "features": ["paper case", "piped frosting", "fangs", "long tongue", "cherry eye", "captured mouse", "lace doily"],
        "pose": "reeling in a mouse with its tongue, fork raised"}


def build():
    return rustmodel.build("candy_cupcake_mimic")  # dnd-models/src/models/candy_cupcake_mimic.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_cupcake_mimic.py",
#  "items": [
#   {"id": "detail:candy_cupcake_mimic", "name": "Cupcake Mimic", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.7, "hp": 58, "armor_class": 12, "challenge": 2.0, "stat_block": "Mimic (SRD 5.1)", "engraved": "HP 58 (Mimic)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["acid", "bludgeoning", "piercing"],
#     "environment": ["feywild", "urban"],
#     "features": ["captured mouse", "cherry eye", "fangs", "lace doily", "long tongue", "paper case", "piped frosting"],
#     "gear": ["flag", "fork", "wafer stick"],
#     "immunity": ["acid"],
#     "pose": ["reeling in a mouse with its tongue, fork raised"],
#     "race": ["cupcake mimic"],
#     "role": ["ambusher"],
#     "theme": ["candy"],
#     "weapons": ["bite", "fork", "sticky pseudopods"]}}
#  ]}
# ///
