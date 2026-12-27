"""Shuten-doji, Medium, 25 mm base: the sake-drinking oni king of Mount Oe in Japanese legend, the most feared of the
oni, who with his band raided the capital until Minamoto no Raiko's band, disguised as mountain monks, plied him with
poisoned sake and beheaded him. He sits cross-legged on a bear-fur rug in his mountain fortress, a huge, red-faced
oni lord with long wild hair and five horns, wearing a rich robe open at the chest, lifting a huge sake dish in one
hand, a great iron kanabo club leaning beside him and a sake cask at his side.

Built directly as one signed-distance field in the 25 mm frame: a seated, burly oni with a muscular chest (pectorals,
ridged abdomen, deltoids) showing in the open V of a patterned robe (raised roundel crests, a collar band, a knotted
sash), wide hanging sleeves with deep folds, the robe skirt draped in folds over his crossed legs; a large head with a
heavy brow, bulging eyes, a broad nose, a grinning mouth with tusks, five curved horns of different lengths growing out
of the hairline and a mane of long wild hair; a sakazuki sake dish (a shallow bowl on a foot ring, brimming with sake,
a drip running over the rim) raised in his right hand; an octagonal iron kanabo with rows of pyramidal studs and an
iron collar, its round grip in his left hand; a bear-fur rug; a sake cask (taru) with hoops and a ladle; and the
helmet (kabuto) of a samurai he has defeated lying on the floor before him.

Base (rocky): a mountain fortress floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Shuten-doji", "diam": 25.0, "size": "M", "height": 17.0, "color": (170, 60, 50)}
TAGS = {"category": "monster", "race": "shuten_doji", "creature_type": "fiend", "role": "oni king",
        "weapons": ["kanabo"], "gear": ["sake dish", "sake cask", "samurai helmet"], "armor": "none",
        "features": ["oni king", "five horns", "curved horns", "red face", "patterned robe", "muscular chest",
                     "sake", "defeated samurai's kabuto"],
        "pose": "seated cross-legged, raising a sake dish"}
INFO = {}


def build():
    return rustmodel.build("shuten_doji", INFO)  # dnd-models/src/models/shuten_doji.rs


def measure_height(m):
    """Top of his horns above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shuten_doji.py",
#  "items": [
#   {"id": "detail:shuten_doji", "name": "Shuten-doji", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/shuten_doji.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["mountain"],
#     "features": ["curved horns", "defeated samurai's kabuto", "five horns", "muscular chest", "oni king", "patterned robe", "red face", "sake"],
#     "gear": ["sake cask", "sake dish", "samurai helmet"],
#     "origin": ["japanese"],
#     "pose": ["seated cross-legged, raising a sake dish"],
#     "race": ["shuten_doji"],
#     "role": ["oni king"],
#     "weapons": ["kanabo"]}}
#  ]}
# ///
