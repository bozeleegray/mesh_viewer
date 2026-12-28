"""Mountain Hermit (#1781), Medium NPC, 25 mm base: a hermit who has meditated so long that the snow has settled on him.

- Pose: cross-legged on a shrine step, back straight, eyes shut, open palms on his knees.
- Body: emaciated, with ribs, collarbones, hollow cheeks and knobbly joints; hair and beard have grown to his lap.
- Dress: a loincloth and one thin blanket over the shoulders.
- Snow: a pile on his head with a finch settled in it, more on the shoulders, knees, step and in one palm.
- Base: the worn step, two cairns of prayer stones, a carved prayer slab, a string of beads, an alms bowl full of snow.

No Mountain Hermit in the SRD: hit points of the Commoner, whose description names hermits.
Conventions: millimetres, Z up above the base top, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Mountain Hermit", "diam": 25.0, "size": "M", "height": 19.5, "color": (168, 164, 158)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "hermit",
        "weapons": [], "gear": ["prayer beads", "alms bowl", "blanket"], "armor": "none",
        "features": ["emaciated", "long beard", "long hair", "snow-covered", "finch on the head", "prayer stones", "shrine step"],
        "pose": "meditating cross-legged under a pile of snow, palms up"}
INFO = {}


def build():
    return rustmodel.build("mountain_hermit", INFO)  # dnd-models/src/models/mountain_hermit.rs


def measure_height(m):
    """Crown of the head above the base top (snow and finch excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mountain_hermit.py",
#  "items": [
#   {"id": "detail:mountain_hermit", "name": "Mountain Hermit", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["mountain", "temple"],
#     "features": ["emaciated", "finch on the head", "long beard", "long hair", "prayer stones", "shrine step", "snow-covered"],
#     "gear": ["alms bowl", "blanket", "prayer beads"],
#     "pose": ["meditating cross-legged under a pile of snow, palms up"],
#     "race": ["human"],
#     "role": ["hermit"]}}
#  ]}
# ///
