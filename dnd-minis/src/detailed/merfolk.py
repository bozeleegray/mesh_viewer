"""Merfolk, Medium, 25 mm base: a merman warrior holding a sunken ship's anchor against a moray eel.
His tail winds once round the leaning shank; he twists out from it with a barbed trident in both hands, levelled past
his left shoulder at the moray that has shot up out of a broken amphora with its jaws wide open.

Sculpted from scratch (the Merfolk Wavebenders are his unarmed kin):
- Tail: a tube along one spline, wound round the shank and across the sand to a lifted, rayed fluke, with rows of
  overlapping scales that shrink toward the tip (`scales`), a dorsal fin and a pair of hip fins.
- Body: chest, belly and arm muscles built in a frame turned against the hips (`T`); a scallop pauldron on a strap, a girdle
  of kelp cord with hanging fronds and a bone knife, forearm fins, gill slits.
- Head: scowling over the left shoulder, a rayed crest from brow to nape, fin ears, a forked beard, wet locks behind.
- Anchor: shank, stock, one buried arm and one raised arm with its palm, ring and chain running off into the sand.

Base: rippled sea-bed sand, two reef rocks, the amphora with its broken side, coral, barnacles and a starfish.

Engraved HP 11 (SRD 5.1 Merfolk).

Conventions: millimetres, Z up, the base faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Merfolk", "diam": 25.0, "size": "M", "height": 23.4, "color": (96, 140, 150)}
TAGS = {"category": "monster", "race": "merfolk", "creature_type": "humanoid", "role": "warrior",
        "weapons": ["trident", "knife"], "gear": ["shell pauldron", "kelp girdle", "anchor", "broken amphora"], "armor": "none",
        "features": ["fish tail", "scales", "fluke", "fin ears", "crest fin", "forked beard", "long hair", "moray eel"],
        "pose": "tail wound round a sunken anchor, trident levelled at a moray eel"}
INFO = {}


def build():
    return rustmodel.build("merfolk", INFO)  # dnd-models/src/models/merfolk.rs


def measure_height(m):
    """Top of the skull above the base top (crest and trident excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merfolk.py",
#  "items": [
#   {"id": "detail:merfolk", "name": "Merfolk", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.4, "preview": "dnd-minis/previews/detail/merfolk.jpg", "hp": 11, "armor_class": 11, "challenge": 0.125, "stat_block": "Merfolk (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "water"],
#     "features": ["crest fin", "fin ears", "fish tail", "fluke", "forked beard", "long hair", "moray eel", "scales"],
#     "gear": ["anchor", "broken amphora", "kelp girdle", "shell pauldron"],
#     "origin": ["britannic", "germanic", "greek", "irish", "norse", "roman", "scottish"],
#     "pose": ["tail wound round a sunken anchor, trident levelled at a moray eel"],
#     "race": ["merfolk"],
#     "role": ["warrior"],
#     "weapons": ["knife", "trident"]}}
#  ]}
# ///
