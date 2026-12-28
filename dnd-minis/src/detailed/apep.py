"""Apep (Apophis), Large, 50 mm base: the serpent of chaos of Egyptian myth, risen from the waters of the underworld to
swallow the sun. One coil has caught the barque of Ra by the stern; Set stands at the prow and drives his spear up
into its jaw, as he does every night.

Detail pass: sculpted from scratch in place of the enlarged Giant Poisonous Snake with knives in it.
- Body: one long, tapering serpent (`_Serpent`): tail curling out of the water, a coil over the stern, a hump behind and
  a tall neck. Overlapping scales, a raised row along the back and broad belly plates are measured in the frame of the
  spine (`_skin`), so the rows follow every bend.
- Head: heavy jaws open wide, swept brow horns, slit eyes, folds of skin at the corners of the mouth, fangs and teeth,
  forked tongue, plated skin (`_plates`).
- Knives: three, sunk in its back, as the temple texts show it.
- Barque: planked hull with papyrus-flower stem and stern, tilted by the weight of the coil (`_hull`), a shrine with Ra
  in the doorway and the sun disc between two cobras on its roof, a steering oar.
- Water: one height field; rings spread from wherever the body or the hull breaks the surface (`_water`). Lotus.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Apep", "diam": 50.0, "size": "L", "height": 40.5, "color": (134, 122, 88)}
TAGS = {"category": "monster", "race": "apep", "creature_type": "monstrosity", "role": "serpent of chaos",
        "weapons": ["bite"], "gear": ["solar barque", "knives", "spear"], "armor": "scale",
        "features": ["serpent", "coils", "fangs", "open mouth", "horns", "stabbed with knives", "god with a spear", "water"],
        "pose": "rearing over the barque it has caught"}
INFO = {}


def build():
    return rustmodel.build("apep", INFO)  # dnd-models/src/models/apep.rs


def measure_height(m):
    """Top of the reared head above the base top."""
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/apep.py",
#  "items": [
#   {"id": "detail:apep", "name": "Apep", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.5, "preview": "dnd-minis/previews/detail/apep.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert"],
#     "features": ["coils", "fangs", "god with a spear", "horns", "open mouth", "serpent", "stabbed with knives", "water"],
#     "gear": ["knives", "solar barque", "spear"],
#     "origin": ["egyptian"],
#     "pose": ["rearing over the barque it has caught"],
#     "race": ["apep"],
#     "role": ["serpent of chaos"],
#     "weapons": ["bite"]}}
#  ]}
# ///
