"""Warhorse Skeleton, Large, 50 mm base: the bones of a knight's charger, still making the charge that killed it.

Detail pass, sculpted from scratch:
- Pose: rearing over a line of battlefield stakes. One foreleg is folded high, the other comes down on the barricade and snaps
  its beam. The stake it died on runs in through the breastbone and out beside the withers (and helps to carry the print).
- Skeleton: a horse's own anatomy: tall withers, a deep keeled rib cage, ridged shoulder blades, a flared pelvis, stifle,
  hock and splint bones, shod hooves. The long skull has ringed eye sockets, the nasal beak, cheek teeth, the toothless gap
  and incisors, the jaw wide open.
- Harness: a spiked chanfron, lames of the crinet, a war saddle with high pommel and cantle, reins blown back, and the rags
  of a caparison streaming from the croup.
- Rider: its knight, long dead, dragged by one foot caught in the stirrup, sword under his hand.
- Base: churned earth with hoof prints, the broken barricade, arrows and splinters.
In FDM the bones, teeth and cloth are thicker, and the ribs fewer.

Engraved HP 22 (SRD 5.1 Warhorse Skeleton).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Warhorse Skeleton", "diam": 50.0, "size": "L", "height": 36.7, "color": (214, 204, 178)}
TAGS = {"category": "monster", "race": "warhorse skeleton", "creature_type": "undead", "role": "mount",
        "weapons": ["hooves"], "gear": ["barding", "chanfron", "saddle"], "armor": "plate",
        "features": ["skeleton", "horse skull", "ribcage", "rusted barding", "dragged rider"],
        "pose": "rearing over a barricade, impaled on a stake"}
INFO = {}


def build():
    return rustmodel.build("warhorse_skeleton", INFO)  # dnd-models/src/models/warhorse_skeleton.rs


def measure_height(m):
    """Top of the skull above the base top (the spike of the chanfron excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/warhorse_skeleton.py",
#  "items": [
#   {"id": "detail:warhorse_skeleton", "name": "Warhorse Skeleton", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.7, "hp": 22, "armor_class": 13, "challenge": 0.5, "stat_block": "Warhorse Skeleton (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning"],
#     "environment": ["any"],
#     "features": ["dragged rider", "horse skull", "ribcage", "rusted barding", "skeleton"],
#     "gear": ["barding", "chanfron", "saddle"],
#     "immunity": ["poison"],
#     "pose": ["rearing over a barricade, impaled on a stake"],
#     "race": ["warhorse skeleton"],
#     "role": ["mount"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
