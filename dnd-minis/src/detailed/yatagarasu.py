"""Yatagarasu, Medium, 25 mm base: the three-legged crow of Japanese myth, the sun's messenger sent by the
gods to guide the first emperor through the mountains of Kumano. It perches on a crag, three legs gripping
the rock, wings half-raised, beak open in a cry, against a great sun disc with rays, a sacred rope with paper
streamers tied round the crag below.

Built directly as one signed-distance field in the 25 mm frame: a rocky crag; a crow with a deep breast,
layered feathers on the body (rows of overlapping scale-like feather tips), wings half-raised with primary
feathers fanned as separate blades, a fanned tail, a heavy beak with an open gape, a bright eye, and three
scaly legs with taloned feet on the rock; a sun disc with a rim and alternating rays behind it; a twisted
shimenawa rope with zigzag paper streamers.

Base (rocky): a mountain crag.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Yatagarasu", "diam": 25.0, "size": "M", "height": 20.0, "color": (40, 40, 50)}
TAGS = {"category": "monster", "race": "yatagarasu", "creature_type": "celestial", "role": "guide",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["three legs", "crow", "sun disc", "sacred rope"],
        "pose": "perched on a crag crying out, wings half-raised before the sun"}
INFO = {}


def build():
    return rustmodel.build("yatagarasu", INFO)  # dnd-models/src/models/yatagarasu.rs


def measure_height(m):
    """Top of the sun disc's rays above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yatagarasu.py",
#  "items": [
#   {"id": "detail:yatagarasu", "name": "Yatagarasu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/yatagarasu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["mountain"],
#     "features": ["crow", "sacred rope", "sun disc", "three legs"],
#     "origin": ["japanese"],
#     "pose": ["perched on a crag crying out, wings half-raised before the sun"],
#     "race": ["yatagarasu"],
#     "role": ["guide"]}}
#  ]}
# ///
