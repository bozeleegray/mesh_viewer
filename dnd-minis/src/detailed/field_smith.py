"""Field Smith (#1853), Medium NPC, 25 mm base: a dwarf shoes a horse that would rather not. The horse stands behind the felt
wind screen of the forge; what comes through is the hind leg, held in his lap with the sole up, and the tail, which has
knocked off his cap and lies across his bald head like a wig.

- Pose: knees bent, his back to the horse, the hoof between his knees; the left hand holds the nail on the shoe, the right
  one has the hammer up; his eyes are turned up to the tail.
- Clothes: shirt with the sleeves tied up, leather apron with straps crossed on the back, leather leggings with buckles,
  hoof knives in the belt.
- Face: beard cropped short, mustache, nails between his teeth.
- Base: grass, the wind screen on three poles with scrolls on both sides, a small anvil on a stump with a finished shoe over
  its horn, a coal pan with a shoe in the heat, his cap and dropped nails.

The issue asks for the horse's lower leg alone; the screen hides where it ends.

Townsfolk NPC of the Field Forge (`village:steppe_field_forge`); the SRD has no field smith, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Field Smith", "diam": 25.0, "size": "M", "height": 15.9, "color": (140, 92, 62)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "field smith", "armor": "none",
        "weapons": [], "gear": ["farrier's hammer", "horseshoe", "nails", "leather apron", "leather leggings", "hoof knife", "anvil", "coal pan"],
        "features": ["short beard", "nails in the mouth", "horse's hind leg", "horse tail across the head", "bald", "felt wind screen", "fallen cap"],
        "pose": "shoeing a hoof held between his knees, hammer up, eyes on the tail that has hit him"}
INFO = {}


def build():
    return rustmodel.build("field_smith", INFO)  # dnd-models/src/models/field_smith.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/field_smith.py",
#  "items": [
#   {"id": "detail:field_smith", "name": "Field Smith", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 15.9, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["bald", "fallen cap", "felt wind screen", "horse tail across the head", "horse's hind leg", "nails in the mouth", "short beard"],
#     "gear": ["anvil", "coal pan", "farrier's hammer", "hoof knife", "horseshoe", "leather apron", "leather leggings", "nails"],
#     "pose": ["shoeing a hoof held between his knees, hammer up, eyes on the tail that has hit him"],
#     "race": ["dwarf"],
#     "role": ["field smith"]}}
#  ]}
# ///
