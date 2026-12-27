"""Amanojaku, Small, 25 mm base: the contrary imp of Japanese folklore, a small oni that reads people's hidden
desires and goads them into doing the opposite, the eternal troublemaker; in Buddhist art it is the squirming little
demon trodden underfoot by the guardian kings (Bishamonten and the Shitenno). Here, on a temple plinth, the great
armoured foot of a guardian statue pins the amanojaku flat on its belly, and the imp squirms and grins up
defiantly, one clawed hand reaching for a dropped mallet, its tongue stuck out.

Built directly as one signed-distance field in the 25 mm frame: a stone plinth carved with two staggered rings of
lotus petals (V-cut outlines and midribs) and upturned petals round its drum; the guardian's great armoured boot with
instep lames, a calf of overlapping lamellar plates under a splinted shin guard and knee cop, the lower hem of its
robe hanging in folds, a flared kusazuri armour skirt of six laced panels of stepped lames, and the tip of its sword
planted on the plinth; the other foot's toe beside it; the amanojaku (enlarged) sprawled under it: a squat body
pinned at the back, kicking legs, arms splayed, a big head lifted with stubby horns, pointed ears, slanted brows,
bulging eyes, a wide open grin with fangs, a long grooved tongue stuck out and wild hair; a dropped mallet.

Base (flagstone): a temple floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Amanojaku", "diam": 25.0, "size": "S", "height": 14.0, "color": (110, 120, 100)}
TAGS = {"category": "monster", "race": "amanojaku", "creature_type": "fiend", "role": "contrary imp",
        "weapons": ["mallet"], "gear": [], "armor": "none",
        "features": ["small oni", "pinned underfoot", "stuck-out tongue", "fangs", "lamellar greave", "shin guard",
                     "kusazuri armour skirt", "guardian's robe hem", "guardian's sword tip", "carved lotus plinth"],
        "pose": "pinned under a guardian's armoured foot, squirming"}
INFO = {}


def build():
    return rustmodel.build("amanojaku", INFO)  # dnd-models/src/models/amanojaku.rs


def measure_height(m):
    """Top of the guardian's greave above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/amanojaku.py",
#  "items": [
#   {"id": "detail:amanojaku", "name": "Amanojaku", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/amanojaku.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["temple"],
#     "features": ["carved lotus plinth", "fangs", "guardian's robe hem", "guardian's sword tip", "kusazuri armour skirt", "lamellar greave", "pinned underfoot", "shin guard", "small oni", "stuck-out tongue"],
#     "origin": ["japanese"],
#     "pose": ["pinned under a guardian's armoured foot, squirming"],
#     "race": ["amanojaku"],
#     "role": ["contrary imp"],
#     "weapons": ["mallet"]}}
#  ]}
# ///
