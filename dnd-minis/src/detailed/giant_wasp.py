"""Giant Wasp, Medium, 25 mm base: a dog-sized wasp crouched on its own nest, which has come down and split open.
The wings are raised in a V, the mandibles spread, the gaster arched over the back of the nest with the sting out.

Head: kidney-shaped faceted eyes, clypeus, three ocelli, hooked mandibles with teeth, elbowed antennae with a ringed
flagellum. Thorax: furred, with a collar, a smooth plate with two furrows, scutellum and metanotum. Gaster: six plates
that lap over each other, each with a raised pale band (notch and two spots, as a yellowjacket's). Legs: coxa,
trochanter, thick femur, tibia with two spurs, five-part tarsus with two claws, the feet set on the nest's surface.
Wings: broad fore and hind pairs of constant thickness with closed vein cells, joined by the row of hamuli.

Base (rocky): the nest lies on its side, the torn mouth of its scalloped paper envelope to the front, so that both combs
show their cells: open, capped, one with a grub looking out. A broken piece of comb, a fallen grub, stones.

Engraved HP 13 (SRD 5.1 Giant Wasp).

Conventions: millimetres, Z up, the wasp faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Giant Wasp", "diam": 25.0, "size": "M", "height": 19.4, "color": (176, 150, 92)}
TAGS = {"category": "monster", "race": "giant wasp", "creature_type": "beast", "role": "flyer",
        "weapons": ["sting"], "gear": ["nest fragment"], "armor": "none",
        "features": ["wings", "compound eyes", "antennae", "mandibles", "sting", "banded abdomen", "six legs"],
        "pose": "perched, wings raised"}


def build():
    return rustmodel.build("giant_wasp")  # dnd-models/src/models/giant_wasp.rs


def measure_height(m):
    """Top of the raised wings above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_wasp.py",
#  "items": [
#   {"id": "detail:giant_wasp", "name": "Giant Wasp", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.4, "preview": "dnd-minis/previews/detail/giant_wasp.jpg", "hp": 13, "armor_class": 12, "challenge": 0.5, "stat_block": "Giant Wasp (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "hills", "jungle", "urban"],
#     "features": ["antennae", "banded abdomen", "compound eyes", "mandibles", "six legs", "sting", "wings"],
#     "gear": ["nest fragment"],
#     "pose": ["perched, wings raised"],
#     "race": ["giant wasp"],
#     "role": ["flyer"],
#     "weapons": ["sting"]}}
#  ]}
# ///
