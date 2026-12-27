"""Tofu-kozo, Small, 25 mm base: the tofu boy of Japanese folklore, a small child under an enormous straw
hat who appears on rainy nights carrying a tray with a block of tofu stamped with a maple leaf, and trots
along behind travellers offering it; he is harmless, though in some tellings the tofu grows mould on
whoever eats it. He stands on a wet stone path in a short kimono and geta, holding his tray out in both
hands, the big hat tipped back to show a round, shy face.

Built directly as one signed-distance field in the 25 mm frame: geta and bare feet, a short kimono with a
sash, arms forward holding a lacquered tray with a block of tofu (a maple-leaf stamp pressed into its top),
a round child's head with a shy smile and big eyes, a wide conical straw hat with plaited rings and a chin
cord; puddles and a dropped umbrella on the path.

Base (flagstone): a wet stone path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tofu-kozo", "diam": 25.0, "size": "S", "height": 15.0, "color": (200, 160, 120)}
TAGS = {"category": "monster", "race": "tofu-kozo", "creature_type": "fey", "role": "harmless follower",
        "weapons": [], "gear": ["straw hat", "tofu tray", "geta"], "armor": "none",
        "features": ["child", "huge straw hat", "tofu with a maple-leaf stamp"],
        "pose": "standing on a wet path, offering a tray of tofu"}
INFO = {}


def build():
    return rustmodel.build("tofu_kozo", INFO)  # dnd-models/src/models/tofu_kozo.rs


def measure_height(m):
    """Top of the straw hat's crown above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tofu_kozo.py",
#  "items": [
#   {"id": "detail:tofu_kozo", "name": "Tofu-kozo", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/tofu_kozo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["child", "huge straw hat", "tofu with a maple-leaf stamp"],
#     "gear": ["geta", "straw hat", "tofu tray"],
#     "origin": ["japanese"],
#     "pose": ["standing on a wet path, offering a tray of tofu"],
#     "race": ["tofu-kozo"],
#     "role": ["harmless follower"]}}
#  ]}
# ///
