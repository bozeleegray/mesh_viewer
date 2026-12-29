"""Great Khan (#1843), human, Medium NPC, 25 mm base: he leans toward an envoy and listens, one hand on the saber. The other
has forgotten the cup, which runs over; and he could not rise if he wanted to, because the cat has gone to sleep on his boot.

- Pose: seated, bent forward, the right foot on a stool and the right elbow on that knee; the left hand with a ring lies on
  the saber, which stands on its tip beside the throne. Lips pushed forward, one eyebrow up.
- Clothes: coat of brocade with a collar of fur, wide belt with plaques, helmet with a rim of fur, a point and a plume of
  horsehair; drooping mustache, plaited chin beard.
- Base: carved throne with horse heads and scrolls, the hide of a snow leopard, a horsetail standard.

NPC of the Khan's Great Tent (`village:steppe_great_tent`); the SRD has no great khan, so the base carries the Noble
stand-in (HP 9).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Great Khan", "diam": 25.0, "size": "M", "height": 19.8, "color": (150, 40, 44)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "khan", "armor": "none",
        "weapons": ["saber"], "gear": ["scabbard", "cup", "ring", "brocade coat",
                                         "wide belt", "fur-rimmed helmet"],
        "features": ["carved throne", "snow leopard hide", "sleeping cat",
                     "horsetail standard", "drooping mustache", "plaited beard", "horsehair plume"],
        "pose": "seated on a throne, leaning forward to listen, one hand on the saber"}
INFO = {}


def build():
    return rustmodel.build("great_khan", INFO)  # dnd-models/src/models/great_khan.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/great_khan.py",
#  "items": [
#   {"id": "detail:great_khan", "name": "Great Khan", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.8, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["grassland"],
#     "features": ["carved throne", "drooping mustache", "horsehair plume", "horsetail standard", "plaited beard", "sleeping cat", "snow leopard hide"],
#     "gear": ["brocade coat", "cup", "fur-rimmed helmet", "ring", "scabbard", "wide belt"],
#     "pose": ["seated on a throne, leaning forward to listen, one hand on the saber"],
#     "race": ["human"],
#     "role": ["khan"],
#     "weapons": ["saber"]}}
#  ]}
# ///
