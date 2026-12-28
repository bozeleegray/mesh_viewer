"""Air Elemental (new monster, #661), Large, 50 mm base. A living whirlwind: a funnel of wind that
rises from a skirt of whirling dust, narrow at the ground and widening upward, leaning a little
forward and to its left. Seven wind bands spiral up its surface, twisting faster near the ground.
The open crown is hollowed into the calm eye of the storm. A face shows in the front of the funnel:
deep-set eye hollows under a heavy brow of wind and a wide howling mouth, with the bands parting
round it. Two gust arms curl out of the upper funnel, one reaching forward to its right, one
sweeping back to its left, each ending in a tight curl. Debris caught in the wind: pebbles, leaves
and a snapped branch carried round in the bands. Base: rocky ground with spiral dust ridges and
pebbles. Engraved HP 90 (SRD 5.1 Air Elemental).

Detail pass (#61, Personal#679): most of the issue (the sculpted face with brow, sockets and howling
mouth, breath ribbons, the spiralling crown lip with streaks, the shield and cart-wheel debris) was
already in place. The gust arms are now flat sheets of wind (half-thickness 0.62 mm, was 1.0) that thin
toward the curl, and they fray into five flat streaks each (were three round tubes) peeling off their
edges. Voxel 0.14 -> 0.145 (891k triangles, near the 900k cap), and the body is clipped to the base
footprint."""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Air Elemental", "diam": 50.0, "size": "L", "height": 44.0, "color": (184, 192, 200)}
TAGS = {"category": "monster", "race": "air elemental", "creature_type": "elemental", "role": "brute",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["whirlwind", "face", "debris", "no legs"], "pose": "whirling"}


def build():
    return rustmodel.build("air_elemental")  # dnd-models/src/models/air_elemental.rs


def measure_height(m):
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/air_elemental.py",
#  "items": [
#   {"id": "detail:air_elemental", "name": "Air Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/air_elemental.jpg", "hp": 90, "armor_class": 15, "challenge": 5.0, "stat_block": "Air Elemental (SRD 5.1)", "engraved": "HP 90",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["laboratory", "mountain", "plane-of-air"],
#     "features": ["debris", "face", "no legs", "whirlwind"],
#     "immunity": ["poison"],
#     "origin": ["germanic"],
#     "pose": ["whirling"],
#     "race": ["air elemental"],
#     "resistance": ["bludgeoning", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["brute"]}}
#  ]}
# ///
