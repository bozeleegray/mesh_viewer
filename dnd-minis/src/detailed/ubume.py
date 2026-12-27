"""Ubume, Medium, 25 mm base: the birthing ghost of Japanese folklore, the spirit of a woman who died in childbirth,
who waits at river crossings at night, holding out her swaddled baby and begging passers-by to hold it for a moment;
the child grows heavier and heavier in the arms of whoever takes it. She stands at the edge of a stream
by a little plank bridge, stooped, in a white burial kimono with its skirt trailing in rippling shallows, long hair hanging
loose, holding the swaddled infant out toward the viewer.

Built directly as one signed-distance field in the 25 mm frame: a stooped ghost woman in a white kimono with the
left-over-right burial fold, a hitai-kakushi triangular headband, a trailing ragged skirt dissolving into the
water, long straight hair falling forward over her shoulders and down her back, a gaunt sorrowful face, thin arms
holding out the swaddled baby with its tiny face; ripple rings and stones, a plank footbridge on posts, reeds,
and a stone jizo marker.

Base (rocky): a riverbank.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Ubume", "diam": 25.0, "size": "M", "height": 17.0, "color": (215, 215, 205)}
TAGS = {"category": "monster", "race": "ubume", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["swaddled infant"], "armor": "none",
        "features": ["burial kimono", "triangular headband", "long loose hair", "river crossing"],
        "pose": "standing in a stream holding out her baby"}
INFO = {}


def build():
    return rustmodel.build("ubume", INFO)  # dnd-models/src/models/ubume.rs


def measure_height(m):
    """Top of her head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ubume.py",
#  "items": [
#   {"id": "detail:ubume", "name": "Ubume", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["water"],
#     "features": ["burial kimono", "long loose hair", "river crossing", "triangular headband"],
#     "gear": ["swaddled infant"],
#     "origin": ["japanese"],
#     "pose": ["standing in a stream holding out her baby"],
#     "race": ["ubume"],
#     "role": ["ghost"]}}
#  ]}
# ///
