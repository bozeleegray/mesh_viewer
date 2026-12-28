"""Onamazu, Medium, 25 mm base: the earthquake catfish of Japanese folklore. It lies under the islands and shakes them
when it thrashes, unless the god of Kashima holds it down with the keystone (kaname-ishi). Here, after the
namazu-e prints of 1855, it has broken up through a town: the body curls round the base, the tail lashes over the
roofs, and the god Takemikazuchi stands on the keystone on its neck, sword planted.

Built here (detail pass):
- Body: one swept form from the skull to the tail (`Body`), broad and round behind the head, flat-sided toward the
  tail, with a lateral line, skin folds in the bends, slimy blotches, and a long, low, rayed fin.
- Head: broad and flat, with a gaping mouth, rolled lips, bands of small teeth, a tongue, small lidded eyes, gill
  covers, two long whisker barbels and two on the chin.
- Keystone: a worn boulder with a twisted shimenawa and folded paper shide.
- God: wide stance, hakama, lamellar cuirass, broad sleeves, beard and looped hair, both hands on the pommel.
- Ground: plates of earth split by fissures and tipped up where the fish pushes through; two tiled houses thrown out
  of true, and a leaning torii.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Onamazu", "diam": 25.0, "size": "M", "height": 15.7, "color": (104, 118, 112)}
TAGS = {"category": "monster", "race": "onamazu", "creature_type": "monstrosity", "role": "earthquake bringer",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant catfish", "barbels", "keystone", "cracked earth", "kashima god", "ruined houses", "torii"],
        "pose": "bursting up through a town, pinned by the keystone, tail lashing"}
INFO = {}


def build():
    return rustmodel.build("onamazu", INFO)  # dnd-models/src/models/onamazu.rs


def measure_height(m):
    """Top of the god's topknot above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/onamazu.py",
#  "items": [
#   {"id": "detail:onamazu", "name": "Onamazu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.7, "preview": "dnd-minis/previews/detail/onamazu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "water"],
#     "features": ["barbels", "cracked earth", "giant catfish", "kashima god", "keystone", "ruined houses", "torii"],
#     "origin": ["japanese"],
#     "pose": ["bursting up through a town, pinned by the keystone, tail lashing"],
#     "race": ["onamazu"],
#     "role": ["earthquake bringer"]}}
#  ]}
# ///
