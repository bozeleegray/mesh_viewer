"""Hone-onna, Medium, 25 mm base: the bone woman of Japanese folklore (the Botan Doro peony-lantern tale), the ghost
of a woman who returns each night to her lover, who sees a beautiful woman; anyone else sees only a skeleton in a fine
kimono.

Second detail pass, sculpted from scratch:
- Pose: stepping down from her own grave, lantern held out before her in the right hand, the left stretched out palm up
  to beckon the next lover.
- Body: the kimono has slipped off her left shoulder and shows the ribs, breastbone, collarbones, spine and shoulder
  blade; the skirt falls open over the shin bones and a bony foot on a high clog.
- Head: a skull with deep sockets, cheekbones and parted teeth under a full court hairdo of combed strands, with a comb,
  peony pins and locks that have come loose.
- Dress: a long-sleeved kimono with doubled collars, deep folds, peonies on skirt and sleeves, a broad obi with a cord,
  a great bow behind and a train that spills off the grave.
- Lantern: a ribbed paper lantern crowned with a peony, with two paper streamers.
- Base: the stone grave platform with a cracked, leaning headstone, three grave tablets, an incense bowl and fallen
  peonies. Her last lover, already bones, claws out of the earth and holds on to her hem.
In FDM there are fewer, thicker ribs, fingers and strands, and the small relief is left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Hone-onna", "diam": 25.0, "size": "M", "height": 27.7, "color": (200, 190, 175)}
TAGS = {"category": "monster", "race": "hone_onna", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["peony lantern", "geta"], "armor": "none",
        "features": ["skeleton", "bare ribs", "fine kimono", "hair ornaments", "peony lantern", "gravestone", "clutching skeleton"],
        "pose": "stepping down from her grave, lantern held out, one bony hand beckoning"}
INFO = {}


def build():
    return rustmodel.build("hone_onna", INFO)  # dnd-models/src/models/hone_onna.rs


def measure_height(m):
    """Top of the hairdo above the base top (pins and lantern pole excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hone_onna.py",
#  "items": [
#   {"id": "detail:hone_onna", "name": "Hone-onna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.7, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["bare ribs", "clutching skeleton", "fine kimono", "gravestone", "hair ornaments", "peony lantern", "skeleton"],
#     "gear": ["geta", "peony lantern"],
#     "origin": ["japanese"],
#     "pose": ["stepping down from her grave, lantern held out, one bony hand beckoning"],
#     "race": ["hone_onna"],
#     "role": ["ghost"]}}
#  ]}
# ///
