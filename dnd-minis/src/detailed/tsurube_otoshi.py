"""Tsurube-otoshi, Medium, 25 mm base: the well-bucket drop of Japanese folklore, a huge head that lurks in the crown of a
roadside pine and comes down on whoever walks beneath, as a bucket drops into a well. It has just landed one: the
traveller is in its mouth to the waist, one toe still scraping the road, the other leg kicking, one hand clawing at its cheek.

Third detail pass (modelled from scratch, an alternative to #1678; before the second pass it was a ball with a small face stuck on, hair like fingers and a lamp-post pine):
- Face: one sculpted form with a crescent mouth as wide as the head, lips, two rows of teeth closing on the traveller,
  a broad nose with wings and nostrils, glaring eyes with cut irises under slanted lids, brows that flare up like flames,
  creased forehead and cheeks, long-lobed ears.
- Hair: it hangs by it, so every strand is dragged up over the skull into a knot and on into the rope, a twist of five
  uneven locks wound round the branch. Loose locks at the temples, jaw and nape stream upward from the drop.
- Traveller: hitched-up kimono, sash, bare thighs, wrapped shins, straw sandals (one has come off).
- Pine: a leaning trunk in deep bark plates, a snag, roots gripping the bank, tiers of needle tufts.
- Road: the straw hat, the snapped staff, the well bucket with its rope, and the skull of an earlier traveller in the roots.

Base (earth): a forest road under the tree.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up (0 = base top while modelling), it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tsurube-otoshi", "diam": 25.0, "size": "M", "height": 19.6, "color": (150, 120, 96)}
TAGS = {"category": "monster", "race": "tsurube-otoshi", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["giant head", "hangs by its hair", "grinning teeth", "lurks in trees", "half-swallowed traveller",
                     "flaring brows", "gnarled pine", "well bucket", "straw hat", "skull"],
        "pose": "dropped from a pine branch on a rope of its own hair, a kicking traveller in its jaws"}
INFO = {}


def build():
    return rustmodel.build("tsurube_otoshi", INFO)  # dnd-models/src/models/tsurube_otoshi.rs


def measure_height(m):
    """Crown of the hanging head above the base top (the rope and the pine rise above it)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tsurube_otoshi.py",
#  "items": [
#   {"id": "detail:tsurube_otoshi", "name": "Tsurube-otoshi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.6, "preview": "dnd-minis/previews/detail/tsurube_otoshi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["flaring brows", "giant head", "gnarled pine", "grinning teeth", "half-swallowed traveller", "hangs by its hair", "lurks in trees", "skull", "straw hat", "well bucket"],
#     "origin": ["japanese"],
#     "pose": ["dropped from a pine branch on a rope of its own hair, a kicking traveller in its jaws"],
#     "race": ["tsurube-otoshi"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///
