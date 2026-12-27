"""Sagari, Medium, 25 mm base: the hanging horse head of Japanese (Kyushu) folklore, the spirit of a horse that died
by the roadside, which hangs as a bare horse's head from the branches of an enoki tree, neighing and swinging down
at travellers who pass beneath at night, bringing fever to any who see it. A gnarled roadside hackberry leans over a
country path, and from a low branch the horse's head dangles by a tangle of its own mane, mouth open in a scream,
its eyes rolling; a toppled straw sandal and a broken rope halter lie on the path below.

Built directly as one signed-distance field in the 25 mm frame: a twisted enoki trunk with bark ridges, exposed
roots and two spreading limbs with leaf clusters; the horse's head hanging upside-down-ish from a limb on a twisted
rope of mane: a long skull with flared nostrils, a gaping mouth with teeth, a rolling eye, laid-back ears and a
ragged neck stump trailing tendrils of mane; a waraji sandal, a rope halter and a jizo-like roadside stone marker.

Base (earth): a country path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sagari", "diam": 25.0, "size": "M", "height": 19.0, "color": (110, 90, 70)}
TAGS = {"category": "monster", "race": "sagari", "creature_type": "undead", "role": "roadside spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["hanging horse head", "enoki tree", "screaming"],
        "pose": "dangling from a tree branch by its mane"}
INFO = {}


def build():
    return rustmodel.build("sagari", INFO)  # dnd-models/src/models/sagari.rs


def measure_height(m):
    """Top of the tree's canopy above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sagari.py",
#  "items": [
#   {"id": "detail:sagari", "name": "Sagari", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/sagari.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland"],
#     "features": ["enoki tree", "hanging horse head", "screaming"],
#     "origin": ["japanese"],
#     "pose": ["dangling from a tree branch by its mane"],
#     "race": ["sagari"],
#     "role": ["roadside spirit"]}}
#  ]}
# ///
