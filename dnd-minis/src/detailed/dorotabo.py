"""Dorotabo, Medium, 25 mm base: the muddy-field man of Japanese folklore (Toriyama Sekien), the ghost of an old
farmer whose carefully tended rice fields were sold off by his idle son; at night a one-eyed, three-fingered figure of
dripping mud rises from the paddy, wailing "Give me back my field!" It rises waist-deep from the mud of a flooded
paddy, its body sagging and dripping, its single eye glaring, its three-fingered hands reaching out, rice stalks
and a broken scarecrow around it.

Built directly as one signed-distance field in the 25 mm frame: a flooded paddy (a mud slab with a rounded, sloping
edge, smooth wet sheen, soft ripples and mud bubbles) with a low rounded earth dyke curving round the back; the
dorotabo: a sagging torso of glossy, streaked mud rising from a spreading mound, rolls of mud slumping round it in
drooping folds with teardrop drips thinning out of them, long arms reaching forward with three long fingers each and
mud sagging off the elbows and hands, a head with one large bulging eye under a heavy brow and a sagging, wailing
mouth; rice hills of arching leaf blades and stalks with drooping heads of grain; a leaning scarecrow on the dyke in a
two-tier straw mino cape with a ragged hem, a cloth head with a painted face and a conical kasa with a rolled rim.

Base (earth): a flooded rice paddy.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Dorotabo", "diam": 25.0, "size": "M", "height": 15.0, "color": (90, 75, 55)}
TAGS = {"category": "monster", "race": "dorotabo", "creature_type": "undead", "role": "mud ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["made of mud", "one eye", "three fingers", "rice paddy", "rice plants", "earth dyke",
                     "scarecrow", "straw mino cape", "kasa hat", "mud drips"],
        "pose": "rising waist-deep from the mud, arms reaching"}
INFO = {}


def build():
    return rustmodel.build("dorotabo", INFO)  # dnd-models/src/models/dorotabo.rs


def measure_height(m):
    """Top of the dorotabo's head or the scarecrow hat above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dorotabo.py",
#  "items": [
#   {"id": "detail:dorotabo", "name": "Dorotabo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/dorotabo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland", "water"],
#     "features": ["earth dyke", "kasa hat", "made of mud", "mud drips", "one eye", "rice paddy", "rice plants", "scarecrow", "straw mino cape", "three fingers"],
#     "origin": ["japanese"],
#     "pose": ["rising waist-deep from the mud, arms reaching"],
#     "race": ["dorotabo"],
#     "role": ["mud ghost"]}}
#  ]}
# ///
