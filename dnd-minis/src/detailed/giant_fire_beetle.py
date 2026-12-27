"""Giant Fire Beetle (new monster), Small, 25 mm base: it has taken a miner's lantern for a mate. Reared up on its hind
legs with the wing cases thrown open and the hind wings unfolding, it hugs the lantern that hangs from a mine prop, its
jaws round the ring and its antennae bent to a heart.

Three glowing glands, two above the eyes and one on the abdomen, are domes cut to flat facets in a raised rim. The miner
has left without his boot, his helmet (the candle still on it) and his pick.

Engraved HP 4 (SRD 5.1 Giant Fire Beetle). Modeled in Rust: `dnd-models/src/models/giant_fire_beetle.rs`.
"""
from detailkit import rustmodel

META = {"name": "Giant Fire Beetle", "diam": 25.0, "size": "M", "height": 16.0, "color": (122, 96, 80)}
TAGS = {"category": "monster", "race": "giant fire beetle", "creature_type": "beast", "role": "vermin",
        "weapons": ["mandibles"], "gear": ["lantern", "mine prop", "boot", "helmet", "candle", "pick", "ore", "mushrooms"],
        "armor": "none", "features": ["glowing glands", "open elytra", "wings", "mandibles", "antennae", "six legs"],
        "pose": "reared up, hugging a miner's lantern"}
INFO = {}


def build():
    return rustmodel.build("giant_fire_beetle", INFO)  # dnd-models/src/models/giant_fire_beetle.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_fire_beetle.py",
#  "items": [
#   {"id": "detail:giant_fire_beetle", "name": "Giant Fire Beetle", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 8.0, "preview": "dnd-minis/previews/detail/giant_fire_beetle.jpg", "hp": 4, "armor_class": 13, "challenge": 0.0, "stat_block": "Giant Fire Beetle (SRD 5.1)", "engraved": "HP 4",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["caves", "underdark"],
#     "features": ["antennae", "elytra", "glowing glands", "mandibles", "six legs"],
#     "gear": ["candle", "cart wheel", "helmet", "ore", "pick head", "rail"],
#     "pose": ["crawling"],
#     "race": ["giant fire beetle"],
#     "role": ["vermin"],
#     "weapons": ["mandibles"]}}
#  ]}
# ///
