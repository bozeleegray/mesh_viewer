"""Troll Limb (#1169), Small, 25 mm base: a troll's severed right arm that has come back to life, dragging
itself across the rock on its claws.

SRD 5.2 (Troll Limb): Small giant, HP 14, Regeneration, Rend (slashing), and the trait Troll Spawn (within a
day it may grow into a whole troll). The figure shows those: the clawed hand digs into the ground in front, the
forearm rises to a knobbly elbow, and the upper arm falls back to the cut, where the regrowth has begun.

Arm: the build of the Troll (`troll.py`), at its scale: long and gaunt, with flexor and extensor bellies, tendons
to the wrist, biceps and triceps wasted to cords, a bony elbow, warts in clusters and a leathery skin texture.
Hand: `ghoul._hand`, long knuckled fingers with hooked talons, planted.

Cut end: a ragged lip of skin round a raw hollow, the snapped humerus standing out of it with a broken, cupped
end, and new flesh: sinews feeling their way down to the ground, where they prop the stump, budding lumps, and a
small new hand already opening on the upper side. Rocky base: a spatter pool under the cut, stones, claw
furrows behind the fingers.

Engraved HP 14 (SRD 5.2 Troll Limb).

Conventions: millimeters, Z up, the limb crawls toward -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Troll Limb", "diam": 25.0, "size": "S", "height": 17.4, "color": (104, 128, 92)}
TAGS = {"category": "monster", "race": "troll", "creature_type": "giant", "role": "brute",
        "weapons": ["claws"], "gear": [], "armor": "none",
        "features": ["severed arm", "regeneration", "warty hide", "regrowing hand"],
        "pose": "crawling on its claws"}


def build():
    return rustmodel.build("troll_limb")  # dnd-models/src/models/troll_limb.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/troll_limb.py",
#  "items": [
#   {"id": "detail:troll_limb", "name": "Troll Limb", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.4, "preview": "dnd-minis/previews/detail/troll_limb.jpg", "hp": 14, "armor_class": 13, "challenge": 0.5, "stat_block": "Troll Limb (SRD 5.2)", "engraved": "HP 14",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["slashing"],
#     "environment": ["arctic", "caves", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "swamp", "underdark"],
#     "features": ["regeneration", "regrowing hand", "severed arm", "warty hide"],
#     "pose": ["crawling on its claws"],
#     "race": ["troll"],
#     "role": ["brute"],
#     "weapons": ["claws"]}}
#  ]}
# ///
