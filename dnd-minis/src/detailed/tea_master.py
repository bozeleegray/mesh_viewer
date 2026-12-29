"""Tea Master (#1704), Medium NPC, 25 mm base: on her knees she whisks a bowl of tea, and nothing will hurry her,
not even that the kettle has grown a raccoon dog's head, paws and tail to get off the coals and see what keeps the tea.

- Pose: kneeling upright, the bowl cradled in the left hand, the bamboo whisk in the right.
- Clothes: plain robe over an under-robe, wide sash with a drum knot, the folded tea cloth tucked into it; hair pinned up,
  wrinkles.
- Base: straw mats with a cloth border; sunken hearth with the kettle, its lid for a hat; tea caddy with the scoop, a second
  folded cloth, a flower in a narrow vase.

Townsfolk NPC of the Teahouse (`village:jp_teahouse`); the SRD has no tea master, so the base carries the Commoner
stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Tea Master", "diam": 25.0, "size": "M", "height": 16.3, "color": (128, 140, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "tea master", "armor": "none",
        "weapons": [],
        "gear": ["tea bowl", "bamboo whisk", "folded cloth", "tea caddy", "tea scoop", "iron kettle", "flower vase"],
        "features": ["pinned-up hair", "wide sash", "wrinkles", "raccoon dog kettle", "sunken hearth", "straw mat"],
        "pose": "kneeling, whisking a bowl of tea"}
INFO = {}


def build():
    return rustmodel.build("tea_master", INFO)  # dnd-models/src/models/tea_master.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tea_master.py",
#  "items": [
#   {"id": "detail:tea_master", "name": "Tea Master", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 16.3, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["pinned-up hair", "raccoon dog kettle", "straw mat", "sunken hearth", "wide sash", "wrinkles"],
#     "gear": ["bamboo whisk", "flower vase", "folded cloth", "iron kettle", "tea bowl", "tea caddy", "tea scoop"],
#     "pose": ["kneeling, whisking a bowl of tea"],
#     "race": ["human"],
#     "role": ["tea master"]}}
#  ]}
# ///
