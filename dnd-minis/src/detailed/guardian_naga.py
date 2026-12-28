"""Guardian Naga, Large, 50 mm base: a goblin has prised the jewel out of its lotus altar, and the guardian has him by the tail.

Detail pass, sculpted from scratch:
- Pose: one heavy coil round the altar, the forepart reared behind it in an S, the great hood spread; the calm, crowned
  human face is turned down on the thief, whom the tail holds wrapped and kicking in the air.
- Body: overlapping keeled scales that shrink with the girth, broad belly scutes, a groove between the two, and three
  temple bands with rows of beads.
- Hood: a curled blade with long ribs and belly scutes in front, scales and a cobra's roundel behind.
- Head: almond eyes under heavy lids, arched brows, lips parted over two fangs, long pierced ears, a tiered crown.
- Goblin: ears back, screaming, one hand shoving at the coil, the other holding the jewel as far away as it will go.
- Base: temple flags, a stepped altar with an open stone lotus and its empty socket, a fluted column stump with a
  creeper, oil lamps, and what the thief dropped: a dagger and a burst sack of coins.
In FDM the scales are larger and shallower, the hood and the goblin's limbs thicker.

Engraved HP 127 (SRD 5.1 Guardian Naga).

Conventions: millimetres, Z up, the naga faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel
from detailkit.bases import base_dims

META = {"name": "Guardian Naga", "diam": 50.0, "size": "L", "height": 41.4, "color": (200, 170, 90)}
TAGS = {"category": "monster", "race": "guardian naga", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bite", "spit poison"], "gear": ["crown"], "armor": "none",
        "features": ["serpent body", "cobra hood", "human face", "captured goblin", "lotus altar"],
        "pose": "coiled round an altar, reared, a goblin thief held up in its tail"}
D = META["diam"]


def build():
    return rustmodel.build("guardian_naga")  # dnd-models/src/models/guardian_naga.rs


def measure_height(m):
    """Top of the hood above the base top."""
    return m.bounding_box()[5] - base_dims(D)[1]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/guardian_naga.py",
#  "items": [
#   {"id": "detail:guardian_naga", "name": "Guardian Naga", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 41.4, "preview": "dnd-minis/previews/detail/guardian_naga.jpg", "hp": 127, "armor_class": 18, "challenge": 10.0, "stat_block": "Guardian Naga (SRD 5.1)", "engraved": "HP 127",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "desert", "forest", "jungle", "mountain", "ruins", "temple"],
#     "features": ["captured goblin", "cobra hood", "human face", "lotus altar", "serpent body"],
#     "gear": ["crown"],
#     "immunity": ["poison"],
#     "pose": ["coiled round an altar, reared, a goblin thief held up in its tail"],
#     "race": ["guardian naga"],
#     "role": ["guardian"],
#     "weapons": ["bite", "spit poison"]}}
#  ]}
# ///
