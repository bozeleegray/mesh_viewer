"""Kraken, Large, 50 mm base: the giant sea monster of Norse (Scandinavian) folklore, told of off the coasts of
Norway and Greenland, whose surfaced back looks like a cluster of skerries covered with swaying, seaweed-like
growths and whose shining arms rise as high as a ship's mast to drag ships down. Here a vast octopus-like kraken
surfaces, its weed-hung back breaking the water like rocks, two arms rearing high and crushing the hull of a
small longship between them while the other arms thrash the sea.

Built here:
- Mantle, head, eyes and sucker cups after the Giant Octopus (`giant_octopus.py`, whose spline is reused), half
  submerged; the back roughened into rock-like lumps draped with seaweed fronds.
- Two raised arms that each coil more than once round the longship; five more arms arching through the sea, tips curled.
- Longship: double-ended hull with keel and strakes, curled prow knob, tall stern post, shields, one mast with
  yard and furled sail, tilted, sagging and cracked across.
- Sea from `jormungandr.py` (after the Bakunawa), with foam rings and splashes where the arms enter it.

Base (rocky): the swapped-in 50 mm ground, under the sea.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kraken", "diam": 50.0, "size": "L", "height": 32.0, "color": (122, 84, 92)}
TAGS = {"category": "monster", "race": "kraken", "creature_type": "monstrosity", "role": "ship-sinker of the deep",
        "weapons": ["tentacles", "beak"], "gear": [], "armor": "hide",
        "features": ["giant octopus", "skerry-like back", "seaweed growths", "tentacles raised high",
                     "crushed longship", "waves", "suckers"],
        "pose": "surfacing and crushing a longship in two raised arms"}
INFO = {}


def build():
    return rustmodel.build("kraken", INFO)  # dnd-models/src/models/kraken.rs


def measure_height(m):
    """Top of the highest raised arm above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kraken.py",
#  "items": [
#   {"id": "detail:kraken", "name": "Kraken", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/kraken.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["crushed longship", "giant octopus", "seaweed growths", "skerry-like back", "suckers", "tentacles raised high", "waves"],
#     "origin": ["norse"],
#     "pose": ["surfacing and crushing a longship in two raised arms"],
#     "race": ["kraken"],
#     "role": ["ship-sinker of the deep"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///
