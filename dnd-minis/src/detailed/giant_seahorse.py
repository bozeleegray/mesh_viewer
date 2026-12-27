"""Giant Seahorse (#1093), Large beast on a 50 mm base: a bull hatching his young over a sunken temple.

He has reared up with his tail wound round a broken fluted column. In seahorses the male carries the brood: one young
looks out of the pouch, one has hooked its tail round his snout, one rides a sea fan and one a blade of kelp.

Anatomy after the Project Seahorse identification guide: eleven trunk rings, bony plates with a spine where rings and
ridges cross, a coronet on the head, eyes that turn on their own, a tail that is square in section and grasps.

Engraved HP 16 (SRD 5.1 Giant Sea Horse, SRD 5.2 Giant Seahorse).

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Seahorse", "diam": 50.0, "size": "L", "height": 54.4, "color": (214, 150, 74)}
TAGS = {"category": "monster", "race": "seahorse", "creature_type": "beast", "role": "brood father", "armor": "none",
        "weapons": ["ram"], "gear": ["fluted column", "bronze helmet", "amphora", "fallen capital"],
        "features": ["bony rings", "spines", "coronet", "tube snout", "brood pouch", "young", "grasping tail", "coral",
                     "kelp"],
        "pose": "reared up, tail wound round a broken column, young hatching from his pouch"}


def build():
    return rustmodel.build("giant_seahorse")  # dnd-models/src/models/giant_seahorse.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_seahorse.py",
#  "items": [
#   {"id": "detail:giant_seahorse", "name": "Giant Seahorse", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 54.4, "preview": "dnd-minis/previews/detail/giant_seahorse.jpg", "hp": 16, "armor_class": 14, "challenge": 0.5, "stat_block": "Giant Seahorse (SRD 5.2)", "engraved": "HP 16",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["water"],
#     "features": ["bony rings", "brood pouch", "coral", "coronet", "grasping tail", "kelp", "spines", "tube snout", "young"],
#     "gear": ["amphora", "bronze helmet", "fallen capital", "fluted column"],
#     "pose": ["reared up, tail wound round a broken column, young hatching from his pouch"],
#     "race": ["seahorse"],
#     "role": ["brood father"],
#     "weapons": ["ram"]}}
#  ]}
# ///
