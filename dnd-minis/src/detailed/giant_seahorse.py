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
        "weapons": ["ram"], "gear": ["fluted column", "bronze helmet", "amphora", "Ionic capital"],
        "features": ["bony rings", "spines", "coronet", "tube snout", "brood pouch", "young", "grasping tail", "coral",
                     "kelp"],
        "pose": "reared up, tail wound round a broken column, young hatching from his pouch"}


def build():
    return rustmodel.build("giant_seahorse")  # dnd-models/src/models/giant_seahorse.rs
