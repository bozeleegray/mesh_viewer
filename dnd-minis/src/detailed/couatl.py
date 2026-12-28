"""Couatl, Medium, 25 mm base: the feathered serpent, come home to find an imp at its egg.

Detail pass, sculpted from scratch:
- Pose: wound once and a half round a small step pyramid, reared up from its top with both wings thrown up and the neck
  bent over, hissing down at the thief it has caught in the end of its tail.
- Head: a broad serpent's head with the jaws wide open on folding fangs, a forked tongue, heavy brow scales and a
  ruff of plumes flared round the neck, as on the carved serpents of Teotihuacan.
- Body: keeled scales in staggered rows, belly scutes, and a mane of feathers down the spine that runs out on the coils.
- Wings: arm and hand under rows of lesser and greater coverts, long flight feathers with quills and barbs.
- Imp: squeezed round the waist and held off the ground, howling, a piece of eggshell still in its hand.
- Base: flagstones, the pyramid with its stairway, panelled tiers and a broken corner, and on top the egg, from which
  the hatchling already looks out; the imp's trident on the paving, marigolds left as an offering.
In FDM there are fewer and thicker feathers, and scales, barbs and the finest carving are left out.

Engraved HP 97 (SRD 5.1 Couatl).

Conventions: millimetres, Z up, the couatl faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Couatl", "diam": 25.0, "size": "M", "height": 25.0, "color": (90, 150, 120)}
TAGS = {"category": "monster", "race": "couatl", "creature_type": "celestial", "role": "guardian",
        "weapons": ["bite", "constrict"], "gear": [], "armor": "none",
        "features": ["feathered wings", "serpent body", "plume ruff", "fangs", "coils", "hatching egg", "captured imp", "step pyramid"],
        "pose": "reared from its coils round a step pyramid, wings raised, an imp squeezed in its tail"}
INFO = {}


def build():
    return rustmodel.build("couatl", INFO)  # dnd-models/src/models/couatl.rs


def measure_height(m):
    """Top of the skull above the base top (ruff and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/couatl.py",
#  "items": [
#   {"id": "detail:couatl", "name": "Couatl", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/couatl.jpg", "hp": 97, "armor_class": 19, "challenge": 4.0, "stat_block": "Couatl (SRD 5.1)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["astral-plane", "desert", "forest", "grassland", "jungle", "urban"],
#     "features": ["captured imp", "coils", "fangs", "feathered wings", "hatching egg", "plume ruff", "serpent body", "step pyramid"],
#     "immunity": ["bludgeoning", "piercing", "psychic", "slashing"],
#     "origin": ["latin american"],
#     "pose": ["reared from its coils round a step pyramid, wings raised, an imp squeezed in its tail"],
#     "race": ["couatl"],
#     "resistance": ["radiant"],
#     "role": ["guardian"],
#     "weapons": ["bite", "constrict"]}}
#  ]}
# ///
