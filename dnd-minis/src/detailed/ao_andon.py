"""Ao-andon, Medium, 25 mm base: the blue lantern spirit of Japanese folklore. At a gathering for a hundred ghost
stories (hyakumonogatari) a light is put out after each tale; when the last one goes dark, she comes out of the andon.

Second detail pass, sculpted from scratch:
- Pose: she pours out of the burst paper lamp as a twist of flame that becomes her kimono, looms forward over the
  floor and reaches down to pinch out the last candle, the other clawed hand raised.
- Head: a gaunt face with glaring eyes under knotted brows, smudged court eyebrows high on the forehead, a wide open
  mouth with two rows of (blackened) teeth, thick ringed oni horns, and hair that streams up and back like fire.
- Dress: a white kimono with doubled collars, folds that wind up out of the flame, a broad obi with a cord and
  streaming ends, and long sleeves with ragged, flame-like hems.
- Lamp: a wooden frame with a fine lattice over the paper, the front panel torn open on the oil dish, fire licking out
  of the top.
- Base: two tatami mats with cloth borders and a woven grain; a tall candlestick with the last light, dishes with
  snuffed stubs, and the cushion of a storyteller who has fled, the book of tales still open on it.
In FDM the strands, fingers and folds are fewer and thicker, and the finest relief is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Ao-andon", "diam": 25.0, "size": "M", "height": 27.9, "color": (170, 196, 214)}
TAGS = {"category": "monster", "race": "ao-andon", "creature_type": "undead", "role": "haunt",
        "weapons": [], "gear": ["andon lamp", "candles", "candlestick", "book"], "armor": "none",
        "features": ["horns", "blackened teeth", "long nails", "wild hair", "white kimono", "flame", "tatami"],
        "pose": "pouring out of a burst lamp as flame, pinching out the last candle, one clawed hand raised"}
INFO = {}


def build():
    return rustmodel.build("ao_andon", INFO)  # dnd-models/src/models/ao_andon.rs


def measure_height(m):
    """Top of the horns above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ao_andon.py",
#  "items": [
#   {"id": "detail:ao_andon", "name": "Ao-andon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.9, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["blackened teeth", "flame", "horns", "long nails", "tatami", "white kimono", "wild hair"],
#     "gear": ["andon lamp", "book", "candles", "candlestick"],
#     "origin": ["japanese"],
#     "pose": ["pouring out of a burst lamp as flame, pinching out the last candle, one clawed hand raised"],
#     "race": ["ao-andon"],
#     "role": ["haunt"]}}
#  ]}
# ///
