"""Stablehand (#1718), Medium NPC, 25 mm base: she carries a saddle past the stall of a pony that would rather eat. It has the
end of her scarf between its teeth; she pushes its nose away without putting the saddle down.

- Pose: in mid step, leaning away from the pull, the left hand flat against the pony's nose, the saddle over the right forearm,
  the bridle in the right fist.
- Clothes: laced jerkin over a shirt with tied-up sleeves, breeches, tall boots with turned tops, long knitted scarf, cropped
  hair with a straw in it; hoof pick at the left hip, brush under the belt behind.
- Base: earth and straw; a boarded stall front between two posts, one corner chewed, the pony's head and neck over it and its
  forehand behind it (cut off at the edge of the base); a heap of straw with a pitchfork that leans on the post.

NPC of the Stable (`village:rustic_stable`); the SRD has no stablehand, so the base carries the Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Stablehand", "diam": 25.0, "size": "M", "height": 21.3, "color": (142, 104, 72)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "stablehand", "armor": "none",
        "weapons": [],
        "gear": ["saddle", "bridle", "hoof pick", "brush", "pitchfork", "scarf", "tall boots", "stall post"],
        "features": ["cropped hair", "pony with the scarf in its teeth", "straw"],
        "pose": "in mid step with a saddle over the right arm, the left hand pushing a pony's nose away"}
INFO = {}


def build():
    return rustmodel.build("stablehand", INFO)  # dnd-models/src/models/stablehand.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/stablehand.py",
#  "items": [
#   {"id": "detail:stablehand", "name": "Stablehand", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 21.3, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cropped hair", "pony with the scarf in its teeth", "straw"],
#     "gear": ["bridle", "brush", "hoof pick", "pitchfork", "saddle", "scarf", "stall post", "tall boots"],
#     "pose": ["in mid step with a saddle over the right arm, the left hand pushing a pony's nose away"],
#     "race": ["human"],
#     "role": ["stablehand"]}}
#  ]}
# ///
