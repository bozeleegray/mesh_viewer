"""Water Elemental (new monster, #661), Large, 50 mm base. A great surge of living water rising out
of a pool: a column of water twists up from the pool, narrowing above the surface and swelling
into a broad chest and shoulders. At the top the water rolls up and forward into a breaking crest
that curls over the face like a hood, its lip throwing spray. Beneath the crest, a face: hollow
eyes and a wide mouth in the smooth water. Two arms of water reach forward, the right a heavy fist
of water, the left an open hand that breaks into spray. Swirl lines run up the body, with bubbles
rising inside the surface. Base: a pool with ripple rings, two wet stones and a fish leaping from
the water. Engraved HP 114 (SRD 5.1 Water Elemental).

Detail pass: the crest drops further toward the sides (resin), its even tread of grooves replaced by
three irregular flow lines drifting sideways and streaming ripples drawn out along the curl; the foam
fingers curl down and back under the lip at uneven lengths; the jets end in droplets on longer
stalks, clearly separated; surges of water swell along both arms; the fist's splash crown is a
coronet, a flaring wall breaking into short points instead of ball-tipped fingers; fewer, smaller,
half-sunk bubbles; smoother (finer-segmented) current and flow grooves."""
from detailkit.bases import base_dims
from detailkit import rustmodel

META = {"name": "Water Elemental", "diam": 50.0, "size": "L", "height": 43.0, "color": (150, 176, 196)}
TAGS = {"category": "monster", "race": "water elemental", "creature_type": "elemental", "role": "brute",
        "weapons": ["fists"], "gear": [], "armor": "none",
        "features": ["water body", "wave crest", "spray", "bubbles", "no legs"], "pose": "surging"}


def build():
    return rustmodel.build("water_elemental")  # dnd-models/src/models/water_elemental.rs


def measure_height(m):
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/water_elemental.py",
#  "items": [
#   {"id": "detail:water_elemental", "name": "Water Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 43.0, "preview": "dnd-minis/previews/detail/water_elemental.jpg", "hp": 114, "armor_class": 14, "challenge": 5.0, "stat_block": "Water Elemental (SRD 5.1)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "desert", "laboratory", "plane-of-water", "swamp", "water"],
#     "features": ["bubbles", "no legs", "spray", "water body", "wave crest"],
#     "immunity": ["poison"],
#     "origin": ["germanic"],
#     "pose": ["surging"],
#     "race": ["water elemental"],
#     "resistance": ["acid", "bludgeoning", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["fists"]}}
#  ]}
# ///
