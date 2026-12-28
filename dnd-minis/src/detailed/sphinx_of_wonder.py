"""Sphinx of Wonder (#1079), Tiny celestial on a 25 mm base: a kitten-sized sphinx that has found something that turns.

She sits on a stack of a wizard's books, head cocked, and sets one paw on the rings of an armillary sphere to see what the
sky will do. Large ears, eyes wide open, a striped royal headcloth, a beaded collar with a drop, a circlet with a star,
wings half raised in excitement; the tail hangs down behind the books and curls up into a tuft. She has forgotten all about
her riddle: in front, a mouse has sat down at the scroll and is writing the answer with a goose quill.

Engraved HP 24 (SRD 5.2 Sphinx of Wonder).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Sphinx of Wonder", "diam": 25.0, "size": "S", "height": 20.6, "color": (176, 146, 92)}
TAGS = {"category": "monster", "race": "sphinx of wonder", "creature_type": "celestial", "role": "guardian of lore",
        "armor": "none", "weapons": ["claws"], "gear": ["books", "armillary sphere", "scroll", "candle", "beaded collar", "circlet", "headcloth", "quill", "inkwell"],
        "features": ["feathered wings", "large ears", "tufted tail", "star circlet", "mouse"],
        "pose": "sitting on a stack of books, head cocked, one paw on an armillary sphere, wings half raised"}
INFO = {}


def build():
    return rustmodel.build("sphinx_of_wonder", INFO)  # dnd-models/src/models/sphinx_of_wonder.rs


def measure_height(m):
    """Tip of the ear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sphinx_of_wonder.py",
#  "items": [
#   {"id": "detail:sphinx_of_wonder", "name": "Sphinx of Wonder", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.6, "hp": 24, "armor_class": 13, "challenge": 1.0, "stat_block": "Sphinx of Wonder (SRD 5.2)", "engraved": "HP 24",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["radiant", "slashing"],
#     "environment": ["desert", "laboratory", "ruins"],
#     "features": ["feathered wings", "large ears", "mouse", "star circlet", "tufted tail"],
#     "gear": ["armillary sphere", "beaded collar", "books", "candle", "circlet", "headcloth", "inkwell", "quill", "scroll"],
#     "pose": ["sitting on a stack of books, head cocked, one paw on an armillary sphere, wings half raised"],
#     "race": ["sphinx of wonder"],
#     "resistance": ["necrotic", "psychic", "radiant"],
#     "role": ["guardian of lore"],
#     "weapons": ["claws"]}}
#  ]}
# ///
