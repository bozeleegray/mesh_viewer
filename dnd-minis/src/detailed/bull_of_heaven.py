"""Bull of Heaven (Gugalanna), Large, 50 mm base: the bull that Ishtar led down against Uruk in the Epic of Gilgamesh.
At its snort the ground split open and a hundred men of the city fell in.

Detail pass: sculpted from scratch (it was the Gorgon's kit on stacked-ball legs, beside a small crater).
- Body: a fighting bull, all hump and forequarter, on braced hind legs with the left forehoof raised to stamp;
  shoulder, triceps, haunch and gaskin muscles, dewlap, tendons, cloven hooves with dewclaws, a lashing tail.
- Coat: Mesopotamian spiral curls over the poll, neck, hump and chest, as on Assyrian gate bulls; combed hair behind.
- Head: lowered and turned to its left, bellowing, with long ringed horns and the eight-pointed star of Ishtar.
- Base: the brick paving of Uruk torn open by the steam from its nostrils, which rolls up out of the chasm in scrolls; the pavement heaves and tilts along the
  chasm, two men hang from its edge and a third falls in head first. Behind stands a broken length of the city wall, with stepped
  merlons and cone mosaic. The city is at a smaller scale than the bull: it is the size of the myth.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bull of Heaven", "diam": 50.0, "size": "L", "height": 31.0, "color": (150, 104, 72)}
TAGS = {"category": "monster", "race": "bull of heaven", "creature_type": "celestial", "role": "brute",
        "weapons": ["gore", "hooves", "breath"], "gear": [], "armor": "none",
        "features": ["horns", "hump", "curled coat", "cloven hooves", "tail tuft", "breath", "chasm", "city wall"],
        "pose": "stamping, head lowered, snorting a chasm open"}
INFO = {}


def build():
    return rustmodel.build("bull_of_heaven", INFO)  # dnd-models/src/models/bull_of_heaven.rs


def measure_height(m):
    """Top of the hump above the base top (horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bull_of_heaven.py",
#  "items": [
#   {"id": "detail:bull_of_heaven", "name": "Bull of Heaven", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/bull_of_heaven.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["urban"],
#     "features": ["breath", "chasm", "city wall", "cloven hooves", "curled coat", "horns", "hump", "tail tuft"],
#     "origin": ["mesopotamian"],
#     "pose": ["stamping, head lowered, snorting a chasm open"],
#     "race": ["bull of heaven"],
#     "role": ["brute"],
#     "weapons": ["breath", "gore", "hooves"]}}
#  ]}
# ///
