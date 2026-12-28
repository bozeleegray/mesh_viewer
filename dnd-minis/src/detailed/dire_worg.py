"""Dire Worg, Huge, on the 50 mm Large base like the other Huge figures: the giant forebear of the worgs, up on a crag
over a wrecked war wagon, head swung round and jaws open at whoever comes next.

Kept distinct from the Worg (a harnessed goblin mount, stalking) and the Dire Wolf: half as large again, bare of any
harness, reared up with both forepaws on the rock, narrow-eyed under a heavy scowl, with a mane like a lion's.

Body: the Black Shuck's lofted kit (`loft.Loft`, `muscle`, `lock`; `black_shuck._head`, `_paw`) in a new pose, with
heavier shoulders, a short thick neck, and lids and brows built over the saucer eyes until only a slit is left. The face
is meshed on a finer grid than the rest and set into it. Three old claw scars cross the left haunch.
Coat: flat, S-curved locks: a deep mane from the skull to behind the shoulders, bristling hackles down the spine,
breeches, belly fringe and a brush held out behind.

Base: a split crag (`thunderbird._shard`), a wagon wheel broken against it, a snapped axle, a spear driven into the
ground, a dented helmet and the skull of the last owner.

No SRD stat block, so the base carries the name only. The size (Huge) is as listed on aidedd.org for
the 2024 rules; it was not checked against the book.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Dire Worg", "diam": 50.0, "size": "L", "height": 36.0, "color": (118, 104, 92)}
TAGS = {"category": "monster", "race": "worg", "creature_type": "fey", "role": "pack lord",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["heavy mane", "raised hackles", "narrow eyes", "bared fangs", "scars", "crag", "broken wagon wheel",
                     "spear", "helmet", "skull"],
        "pose": "forepaws up on a crag, head turned, jaws open"}
INFO = {}


def build():
    return rustmodel.build("dire_worg", INFO)  # dnd-models/src/models/dire_worg.rs


def measure_height(m):
    """Top of the skull above the base top (ears and hackles excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dire_worg.py",
#  "items": [
#   {"id": "detail:dire_worg", "name": "Dire Worg", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/dire_worg.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "grassland", "hills"],
#     "features": ["bared fangs", "broken wagon wheel", "crag", "heavy mane", "helmet", "narrow eyes", "raised hackles", "scars", "skull", "spear"],
#     "pose": ["forepaws up on a crag, head turned, jaws open"],
#     "race": ["worg"],
#     "role": ["pack lord"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
