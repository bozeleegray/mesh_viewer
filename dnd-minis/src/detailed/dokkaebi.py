"""Dokkaebi (#2769), Medium, 25 mm base: the goblin of Korean folklore, which grows out of a worn-out broom or other old household things,
loves wrestling, rice wine and buckwheat jelly, and owns a club that brings whatever it calls for. The club makes nothing: it fetches
what belongs to somebody else. This one has called for one more bowl of jelly, and the dog that was guarding it came along.

- Dokkaebi: a face like the demon on a roof tile, brows and beard of straw, and a topknot that is still the end of the broom. Bare belly
  in an open coat, baggy trousers with a sash, straw shoes. Knotty club over the right shoulder, the bowl on the left hand; it has eyes
  only for the jelly, and its tongue is already on the way. No horns: those come from pictures of the Japanese oni.
- Dog: forelegs braced, tail curled over its back, its teeth in the trousers. It has brought its rope and the stake it was tied to.
- Base: soil with what the club fetched before: a lidded jar, a stack of empty bowls, a tipped one. Stones.

FDM: thicker straws, fingers, teeth, rope and tips, fewer of them, larger pupils and grooves.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y; the dokkaebi stands at -X, the dog pulls toward +X.
"""
from detailkit import rustmodel

META = {"name": "Dokkaebi", "diam": 25.0, "size": "M", "height": 26.6, "color": (96, 122, 150)}
TAGS = {"category": "monster", "race": "dokkaebi", "creature_type": "fey", "role": "prankster", "armor": "none",
        "weapons": ["club"], "gear": ["club", "bowl of jelly", "jar", "sash", "straw shoes"],
        "features": ["broom for a topknot", "straw beard", "bulging eyes", "bare belly", "tongue out", "dog at its trousers"],
        "pose": "club over the shoulder, raising a bowl, a dog pulling at its trousers"}
INFO = {}


def build():
    return rustmodel.build("dokkaebi", INFO)  # dnd-models/src/models/dokkaebi.rs


def measure_height(m):
    """Tip of the highest straw of the topknot above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dokkaebi.py",
#  "items": [
#   {"id": "detail:dokkaebi", "name": "Dokkaebi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.6, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "hills", "urban"],
#     "features": ["bare belly", "broom for a topknot", "bulging eyes", "dog at its trousers", "straw beard", "tongue out"],
#     "gear": ["bowl of jelly", "club", "jar", "sash", "straw shoes"],
#     "origin": ["korean"],
#     "pose": ["club over the shoulder, raising a bowl, a dog pulling at its trousers"],
#     "race": ["dokkaebi"],
#     "role": ["prankster"],
#     "weapons": ["club"]}}
#  ]}
# ///
