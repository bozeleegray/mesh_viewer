"""Blink Dog, Medium, 25 mm base: a lean, long-legged fey hound standing alert on a mossy stone,
head raised and turned, tall pricked ears, caught in the moment of blinking in: its hindquarters and
tail are still wrapped in the teleport, a spiral of three shimmering ribbons that rises from the ground,
winds round the haunches and flicks off the tail tip, strewn with four-point star sparkles.

Built on the Wolf kit (`wolf.py`: legs, paws, head) but lighter and finer-boned: a slim deep chest,
long legs set close, a fine tapering muzzle (w 0.85, mouth closed to a pant, jaw 8 degrees) and
large upright ears (cupped FlatCones with guard-hair ridges). Short sleek lock fur (`bugbear.LockFur`,
`canine.fur_pass`); only a light neck ruff and a slim feathered tail.

Base (earth): a flat mossy stone under the fore paws, short grass tufts and fallen star motes.

Engraved HP 22 (SRD 5.1 Blink Dog).

Detail pass: the teleport ribbons are flat bands (membrane sheets) twisting as they climb instead of
round cords; a flat-topped stone with chipped edges standing clear of the earth, the fore legs lifted
onto it; rounded ear tips; the lips barely parted so the small teeth do not read blocky; stray flecks
dropped from the mesh.

Conventions: millimetres, Z up, the dog faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Blink Dog", "diam": 25.0, "size": "M", "height": 19.0, "color": (176, 150, 112)}
TAGS = {"category": "monster", "race": "blink dog", "creature_type": "fey", "role": "teleporting hound",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["pricked ears", "teleport swirl", "sparkles", "fur", "tail", "claws"],
        "pose": "standing alert, head raised, blinking in"}
INFO = {}


def build():
    return rustmodel.build("blink_dog", INFO)  # dnd-models/src/models/blink_dog.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blink_dog.py",
#  "items": [
#   {"id": "detail:blink_dog", "name": "Blink Dog", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "hp": 22, "armor_class": 13, "challenge": 0.25, "stat_block": "Blink Dog (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "forest", "grassland", "jungle"],
#     "features": ["claws", "fur", "pricked ears", "sparkles", "tail", "teleport swirl"],
#     "pose": ["standing alert, head raised, blinking in"],
#     "race": ["blink dog"],
#     "role": ["teleporting hound"]}}
#  ]}
# ///
