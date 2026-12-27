"""Ushi-oni, Large, 50 mm base: the ox demon of western Japan's coasts, a bull-headed, fanged giant on the body of a
spider, that comes out of the surf to take fishermen.

Second detail pass, sculpted from scratch:
- Pose: it hauls itself over the tide rocks, forequarters high, bellowing, both forelegs thrown up to strike and one of
  the second pair crushing the bow of a fishing boat.
- Head: much larger than before. Wide, sweeping, ridged horns, a furrowed brow over bulging eyes, flared
  nostrils with a ring, a gaping mouth with ox teeth, tusks above and below, tongue and strings of spittle; a shaggy
  mane and beard.
- Body: a high spider's abdomen in bands of fur locks with bald, ringed skin between, on a furred thorax; eight jointed
  legs with muscle, joint collars, combs of bristles and a great hooked claw each.
- Base: bedded shore rocks in a running swell, the broken bow with its split planks and frames, an oar, a straw hat, a
  basket with its catch spilled, kelp, barnacles and limpets.
In FDM the bristles, claws and kelp are thicker, and the fine fur, wood grain, barnacle pits and small teeth are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Ushi-oni", "diam": 50.0, "size": "L", "height": 32.9, "color": (92, 74, 64)}
TAGS = {"category": "monster", "race": "ushi-oni", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["horns", "claws", "bite"], "gear": [], "armor": "none",
        "features": ["ox head", "spider body", "eight legs", "horns", "fangs", "hair ruff", "broken boat", "shore rocks"],
        "pose": "hauling itself over the shore rocks, bellowing, forelegs raised, a claw through a fishing boat"}


def build():
    return rustmodel.build("ushi_oni")  # dnd-models/src/models/ushi_oni.rs


def measure_height(m):
    """Highest point above the base top (the horns)."""
    return m.bounding_box()[5] - base_dims(META["diam"])[1]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ushi_oni.py",
#  "items": [
#   {"id": "detail:ushi_oni", "name": "Ushi-oni", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.9, "preview": "dnd-minis/previews/detail/ushi_oni.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["broken boat", "eight legs", "fangs", "hair ruff", "horns", "ox head", "shore rocks", "spider body"],
#     "pose": ["hauling itself over the shore rocks, bellowing, forelegs raised, a claw through a fishing boat"],
#     "race": ["ushi-oni"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws", "horns"]}}
#  ]}
# ///
