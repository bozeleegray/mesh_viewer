"""Headless Horseman, Large, 50 mm base: the Hessian of Sleepy Hollow at the bridge, his black horse rearing where he may not cross,
the burning pumpkin drawn back to be thrown at whoever is on the other side.

Detail pass, sculpted from scratch (the Horse kit and the human kit are no longer used for the bodies):
- Horse: a gaunt stallion up on its hind legs, one foreleg folded, the other striking out. Trunk and neck are lofted skins
  (`kelpie.Loft`) in a frame of their own (`HS`) that is tipped back as a whole; the neighing head is the Hippocampus's
  (`hippocampus.head_ops`), turned aside so that the rider shows. Mane and tail are blown back in locks; the tail reaches the
  road and carries the figure as a third leg.
- Tack: shabrack, saddle, girth, breast strap, bridle, stirrups, and the reins let go over the neck.
- Rider: a cavalry coat with frogging, belt, cuffs and skirts flying over the croup, tall boots with spurs, a torn cape, and a
  high collar standing open round the stump of the neck. A flaming jack-o'-lantern in the right hand, a sabre swept out in the left.
- Base: the end of the churchyard road and the plank bridge over the brook, one rail smashed. On the planks lie Ichabod Crane's
  hat and the pumpkin of the last throw. Behind: a headstone with a winged skull and pumpkins on the vine.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Headless Horseman", "diam": 50.0, "size": "L", "height": 43.9, "color": (92, 88, 96)}
TAGS = {"category": "monster", "race": "headless horseman", "creature_type": "undead", "role": "rider",
        "weapons": ["sabre", "jack-o'-lantern"], "gear": ["horse", "saddle", "cape", "coat"], "armor": "none",
        "features": ["headless", "mounted", "jack-o'-lantern", "plank bridge", "headstone"],
        "pose": "horse rearing at the bridge, burning pumpkin drawn back to throw, sabre swept out"}
INFO = {}


def build():
    return rustmodel.build("headless_horseman", INFO)  # dnd-models/src/models/headless_horseman.rs


def measure_height(m):
    """Top of the coat collar above the base top (pumpkin, flames and sabre excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/headless_horseman.py",
#  "items": [
#   {"id": "detail:headless_horseman", "name": "Headless Horseman", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 43.9, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["headless", "headstone", "jack-o'-lantern", "mounted", "plank bridge"],
#     "gear": ["cape", "coat", "horse", "saddle"],
#     "origin": ["germanic", "irish", "scottish"],
#     "pose": ["horse rearing at the bridge, burning pumpkin drawn back to throw, sabre swept out"],
#     "race": ["headless horseman"],
#     "role": ["rider"],
#     "weapons": ["jack-o'-lantern", "sabre"]}}
#  ]}
# ///
