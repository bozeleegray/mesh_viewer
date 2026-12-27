"""Oboroguruma, Medium, 25 mm base: the hazy-moon ox-cart of Japanese folklore, the resentment of a noblewoman
who lost her place in a crowded festival cart-jam, returned as a phantom ox-cart (gissha) that creaks through
Kyoto's streets on misty, moonlit nights with a huge, grotesque, glaring face filling the front of its cab where
the blinds should be. It rolls on its great spoked wheels out of a bank of mist, with no ox between its shafts.

One signed-distance field in the 25 mm frame: a lacquered gissha cab with panelled sides, a
curved, overhanging roof with upturned eaves and a ridge, a rear blind; two great spoked wheels with hubs and
rims; long shafts with a crossbar resting on a stand; and in the front opening an enormous face: a furrowed
brow, glaring eyes, a broad nose, puffed cheeks, a snarling mouth with teeth and blackened (ohaguro) brows, its
long hair streaming back over the roof; a bank of mist billowing under and behind the cart.

Base (cobblestone): a Kyoto street.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Oboroguruma", "diam": 25.0, "size": "M", "height": 16.0, "color": (60, 45, 40)}
TAGS = {"category": "monster", "race": "oboroguruma", "creature_type": "undead", "role": "phantom cart",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["ox-cart", "giant face", "spoked wheels", "mist"],
        "pose": "rolling out of the mist, face glaring from the cab"}
INFO = {}


def build():
    return rustmodel.build("oboroguruma", INFO)  # dnd-models/src/models/oboroguruma.rs


def measure_height(m):
    """Top of the roof ridge above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/oboroguruma.py",
#  "items": [
#   {"id": "detail:oboroguruma", "name": "Oboroguruma", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/oboroguruma.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["giant face", "mist", "ox-cart", "spoked wheels"],
#     "origin": ["japanese"],
#     "pose": ["rolling out of the mist, face glaring from the cab"],
#     "race": ["oboroguruma"],
#     "role": ["phantom cart"]}}
#  ]}
# ///
