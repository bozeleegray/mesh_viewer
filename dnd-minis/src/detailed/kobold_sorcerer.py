"""Kobold Sorcerer, Small, 25 mm base: a kobold dragon-blooded spellcaster in a crouch, leaning on a
gnarled staff crowned with a dragon-tooth crystal, its other claw raised with a crackling ball of
sorcerous fire. A ragged hide mantle hangs over its shoulders, and it wears a necklace of bones and
a hide loincloth on a rope belt.

Body, head, scales, claws, crest and tail from the shared kobold kit (`kobold.py`) in the Kobold
(spear) guard pose (`kobold_spear.pose`). Gear in place of the spear:
- Staff: a gnarled, knotted shaft gripped in the right claw (`kobold.wrap_grip`), crowned with three
  curled claw-prongs clasping a long six-sided crystal, with charms hung from cords below.
- Spell: a ball of fire licking up from the raised left claw (`kobold.alert_claw`, `imp._flame_ops`).
- Mantle: a ragged hide cape over the shoulders and back with a fang clasp.
- A bone necklace (`kobold.bone_necklace`) and a loincloth (`kobold.loincloth`).

Earth base.

Generic kobold spellcaster (no SRD statistics).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kobold Sorcerer", "diam": 25.0, "size": "S", "height": 18.0, "color": (170, 84, 60)}
TAGS = {"category": "monster", "race": "kobold", "creature_type": "humanoid", "role": "caster",
        "weapons": ["staff", "fire"], "gear": ["crystal staff", "mantle", "bone necklace", "rope belt"], "armor": "none",
        "features": ["scales", "claws", "tail", "digitigrade", "horns", "spines", "flames"], "pose": "crouched, staff planted, spell raised"}
INFO = {}


def build():
    return rustmodel.build("kobold_sorcerer", INFO)  # dnd-models/src/models/kobold_sorcerer.rs


def measure_height(m):
    """Crown of the head (horns excluded) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kobold_sorcerer.py",
#  "items": [
#   {"id": "detail:kobold_sorcerer", "name": "Kobold Sorcerer", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/kobold_sorcerer.jpg", "hp_note": "Kobold caster", "engraved": "Kobold caster",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "flames", "horns", "scales", "spines", "tail"],
#     "gear": ["bone necklace", "crystal staff", "mantle", "rope belt"],
#     "origin": ["germanic"],
#     "pose": ["crouched, staff planted, spell raised"],
#     "race": ["kobold"],
#     "role": ["caster"],
#     "weapons": ["fire", "staff"]}}
#  ]}
# ///
