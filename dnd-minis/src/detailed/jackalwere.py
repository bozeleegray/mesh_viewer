"""Jackalwere (hybrid form), Medium, 25 mm base: a lean, jackal-headed shapechanger prowling through
desert ruins, scimitar drawn low and back in the right hand, the clawed left hand reaching out, its long
muzzle lifted to scent the wind and its tall ears pricked.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), slender and long-limbed,
crouched in a forward prowl. Head: a narrow jackal skull, built here: a domed cranium, a long, tapering
muzzle with a black nose pad, a lower jaw parted to show fangs, almond eyes under a sharp brow, and two
tall pointed ears with cupped fronts. A ruff of fur at the throat. Hands: long clawed fingers
(`ghoul._hand`). Feet: digitigrade, padded toes with claws.

Gear: a pleated linen kilt (`Skirt` shell) under a sash belt, a broad beaded collar, and a scimitar
(a curved blade on a wrapped grip with a small guard).

Base (earth): desert sand with a toppled, broken obelisk block carved with glyph bands and a
half-buried urn.

Engraved HP 18 (SRD 5.1 Jackalwere).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jackalwere", "diam": 25.0, "size": "M", "height": 22.0, "color": (170, 136, 92)}
TAGS = {"category": "monster", "race": "jackalwere", "creature_type": "humanoid", "role": "skirmisher",
        "weapons": ["scimitar", "bite"], "gear": ["kilt", "beaded collar", "sash"], "armor": "none",
        "features": ["jackal head", "tall ears", "fangs", "claws", "fur", "shapechanger"], "pose": "prowling, scimitar low"}
INFO = {}


def build():
    return rustmodel.build("jackalwere", INFO)  # dnd-models/src/models/jackalwere.rs


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jackalwere.py",
#  "items": [
#   {"id": "detail:jackalwere", "name": "Jackalwere", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/jackalwere.jpg", "hp": 18, "armor_class": 12, "challenge": 0.5, "stat_block": "Jackalwere (Monster Manual 2014)", "engraved": "HP 18",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["desert", "ruins"],
#     "features": ["claws", "fangs", "fur", "jackal head", "shapechanger", "tall ears"],
#     "gear": ["beaded collar", "kilt", "sash"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["prowling, scimitar low"],
#     "race": ["jackalwere"],
#     "role": ["skirmisher"],
#     "weapons": ["bite", "scimitar"]}}
#  ]}
# ///
