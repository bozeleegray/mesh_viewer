"""Leprechaun, Small, 25 mm base: the solitary fairy shoemaker of Irish folklore (leipreachán, luchorpán),
a little wizened old man in a cocked hat, a coat with rows of buttons and a leather apron, who sits alone
under a hedge or on a ditch-bank mending a single shoe, and whose hidden crock of gold can be had by anyone
who catches him and never takes their eyes off him. He sits on a mossy tree stump, leaning over the shoe on
his knee, hammer raised, the clay pipe (dúidín) clamped in his teeth.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`, `boot_ops`,
`fist_ops`), small and thin-limbed, seated, the torso leaning forward.
- Head: big and old, with a long hooked nose, bushy brows, deep crow's-feet, a sly grin, large ears and a
  long chin beard of combed locks; a cocked hat (`human.TricornBrim`) with a band and a square buckle.
- Clothes: a skirted coat with a turned-down collar, cuffs and two rows of buttons; a leather cobbler's
  apron over the lap; knee breeches; stockings; buckled shoes.
- Hands: the left holds the shoe upside down on his left knee; the right raises a cobbler's hammer.

Base (earth, a green ditch-bank): the tree stump with bark furrows and growth rings, a mushroom at its
foot; the crock of gold, heaped and spilling coins; a few coins in the grass; clumps of three-leaved
shamrock; and a cobbler's awl dropped beside his foot.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Leprechaun", "diam": 25.0, "size": "S", "height": 15.0, "color": (92, 120, 70)}
TAGS = {"category": "monster", "race": "leprechaun", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["cobbler's hammer", "shoe", "leather apron", "clay pipe", "crock of gold", "awl"],
        "armor": "none", "features": ["cocked hat", "beard", "hooked nose", "buckled shoes", "coat"],
        "pose": "seated on a stump, mending a shoe"}
INFO = {}


def build():
    return rustmodel.build("leprechaun", INFO)  # dnd-models/src/models/leprechaun.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/leprechaun.py",
#  "items": [
#   {"id": "detail:leprechaun", "name": "Leprechaun", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "grassland", "hills"],
#     "features": ["beard", "buckled shoes", "coat", "cocked hat", "hooked nose"],
#     "gear": ["awl", "clay pipe", "cobbler's hammer", "crock of gold", "leather apron", "shoe"],
#     "origin": ["irish"],
#     "pose": ["seated on a stump, mending a shoe"],
#     "race": ["leprechaun"],
#     "role": ["trickster"]}}
#  ]}
# ///
