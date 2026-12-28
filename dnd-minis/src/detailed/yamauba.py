"""Yamauba, Medium, 25 mm base: the mountain hag of Japanese folklore, who feeds lost travellers at her lonely hut and then eats
them. This is the hag of the tale "The Ox-driver and the Yamauba": on the pass she demands his salted mackerel, one after
another, then the ox, and then the driver.

Second detail pass, sculpted from scratch:
- Pose: the fish are nearly gone. She squats on a crag with one foot on the skull of the ox, a hatchet-bladed knife cocked
  over her shoulder, a bitten mackerel by the tail in the other fist, leaning out to see who else is coming up the path.
- Head: sunken eyes under a knotted brow, a hooked nose, a mouth split to the ears with stray fangs and a lolling tongue,
  hanging ears.
- Hair: a white mane standing on end, three of its locks ending in the heads of snakes.
- Body: bony arms and shanks, a ragged kimono hitched over the knees, a straw-rope sash with a gourd.
- Base: split crag on the pass, the ox's skull, the driver's upset fish basket with a mackerel spilling out, a picked
  fishbone, his broken lead rope and nose ring.
In FDM the fingers, hair and teeth are thicker and fewer, and the nails, fish markings and wrinkles are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Yamauba", "diam": 25.0, "size": "M", "height": 19.0, "color": (190, 185, 170)}
TAGS = {"category": "monster", "race": "yamauba", "creature_type": "fey", "role": "mountain hag",
        "weapons": ["carving knife"], "gear": ["mackerel", "gourd", "fish basket"], "armor": "none",
        "features": ["wild white hair", "snake-headed locks", "ragged kimono", "splitting grin", "clawed hands"],
        "pose": "squatting on a crag, knife cocked, a bitten mackerel in her fist"}
INFO = {}


def build():
    return rustmodel.build("yamauba", INFO)  # dnd-models/src/models/yamauba.rs


def measure_height(m):
    """Crown of the head above the base top (standing hair and knife excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yamauba.py",
#  "items": [
#   {"id": "detail:yamauba", "name": "Yamauba", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["clawed hands", "ragged kimono", "snake-headed locks", "splitting grin", "wild white hair"],
#     "gear": ["fish basket", "gourd", "mackerel"],
#     "origin": ["japanese"],
#     "pose": ["squatting on a crag, knife cocked, a bitten mackerel in her fist"],
#     "race": ["yamauba"],
#     "role": ["mountain hag"],
#     "weapons": ["carving knife"]}}
#  ]}
# ///
