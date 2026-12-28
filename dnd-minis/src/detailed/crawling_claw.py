"""Crawling Claw (#1051), Tiny, 25 mm base: a hanged murderer's hand prowling over the desk of whoever woke it.

- Hand: a right hand standing on three hooked fingers and the thumb on a closed spellbook, forefinger lifted and feeling
  toward the viewer. Tendons and veins stand out over the back, the joints are creased, the nails have grown long, a
  sewn-up gash crosses the back of it, and a signet ring is still on the ring finger.
- Stump: a torn cuff of skin round the two bones of the forearm.
- Manacle: still riveted round the wrist, its broken chain trailing off the book and over the desk.
- Base: desk boards, the spellbook (raised bands, metal corners, clasps, page edges), a guttering candle, a spilt inkpot.

The hand is about three times life size, so that it fills a 25 mm base and every finger prints; the props are made to
its scale. The swarm (`swarm_of_crawling_claws`) shows the creature smaller. There is no SRD stat block. Original design.

Conventions: millimetres, Z up above the base top, the fingers point to -Y, the thumb is at +X.
"""
from detailkit import rustmodel

META = {"name": "Crawling Claw", "diam": 25.0, "size": "S", "height": 12.5, "color": (150, 160, 140)}
TAGS = {"category": "monster", "race": "crawling claw", "creature_type": "undead", "role": "necromancer's servant",
        "weapons": ["claws"], "gear": ["manacle", "signet ring", "spellbook", "candle", "inkpot"], "armor": "none",
        "features": ["severed hand", "wrist stump", "exposed bone", "stitched scar", "long nails", "broken chain"],
        "pose": "prowling over a spellbook on its fingertips, forefinger raised"}
INFO = {}


def build():
    return rustmodel.build("crawling_claw", INFO)  # dnd-models/src/models/crawling_claw.rs


def measure_height(m):
    """Top of the raised forefinger's knuckle above the base top (the candle excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/crawling_claw.py",
#  "items": [
#   {"id": "detail:crawling_claw", "name": "Crawling Claw", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.5, "preview": "dnd-minis/previews/detail/crawling_claw.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["laboratory", "ruins", "shadowfell", "tomb", "urban"],
#     "features": ["broken chain", "exposed bone", "long nails", "severed hand", "stitched scar", "wrist stump"],
#     "gear": ["candle", "inkpot", "manacle", "signet ring", "spellbook"],
#     "pose": ["prowling over a spellbook on its fingertips, forefinger raised"],
#     "race": ["crawling claw"],
#     "role": ["necromancer's servant"],
#     "weapons": ["claws"]}}
#  ]}
# ///
