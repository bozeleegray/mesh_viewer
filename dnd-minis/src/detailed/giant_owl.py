"""Giant Owl, Large, 50 mm base: the great, silent hunting owl of old forests, wise enough to speak
Sylvan and to choose its own friends. It crouches on a broken, dead tree stump over the giant rat it
has just taken, mantling: both wings spread wide and swept down and forward like a cloak, so the
outer primaries touch the forest floor on either side. Its round head is turned toward the viewer.

Built in the 25 mm frame and scaled x1.85 onto the 50 mm base (as the Axe Beak is):
- Body: a broad, barrel-chested owl body leaning forward over its catch, with fine feather-tip scallops
  on the back and arm coverts, smooth flight-feather vanes, and soft, broken barring across the breast.
- Head: a large round head turned 28 degrees to its right, with a dished facial disc (one shallow bowl
  round each eye) framed by a continuous raised ruff with radiating disc feathers, a central ridge between the eyes, big round eyes with a
  sunken pupil under heavy brows, a small hooked beak, and two feathered ear tufts.
- Wings: mantling. Each arm (shoulder, elbow, wrist, hand) is raised and swept out and forward; seven
  secondaries hang from the forearm and nine primaries fan from the hand down to the ground, under
  two rows of coverts.
- Tail: a short fan of tail feathers pressed down over the back edge of the stump.
- Legs: feathered "trousers" down to the toes; each foot has two forward toes, an outer toe and a
  hind toe, all ending in long hooked talons sunk into the rat and the bark.
- Prey: a limp giant rat lying across the front of the stump, its head hanging over the edge and its
  long tail draped down the bark.
- Stump: a broken, hollow-topped dead trunk with spreading roots, deep vertical bark furrows, splintered
  spikes at the back of the break, a snapped branch stub and two bracket fungi.

Base (earth): a forest floor with fallen leaves and a few pebbles.

SRD 5.1 stat block: Giant Owl, HP 19.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Owl", "diam": 50.0, "size": "L", "height": 32.0, "color": (128, 104, 78)}
TAGS = {"category": "monster", "race": "giant owl", "creature_type": "beast", "role": "beast",
        "weapons": ["talons", "beak"], "gear": [], "armor": "none",
        "features": ["giant owl", "feathered wings", "facial disc", "ear tufts", "talons", "prey",
                     "tree stump", "bracket fungus", "leaves"],
        "pose": "mantling over its prey on a stump, wings spread down to the ground, head turned"}
INFO = {}


def build():
    return rustmodel.build("giant_owl", INFO)  # dnd-models/src/models/giant_owl.rs


def measure_height(m):
    """Top of the ear tufts above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_owl.py",
#  "items": [
#   {"id": "detail:giant_owl", "name": "Giant Owl", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "hp": 19, "armor_class": 12, "challenge": 0.25, "stat_block": "Giant Owl (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest"],
#     "features": ["bracket fungus", "ear tufts", "facial disc", "feathered wings", "giant owl", "leaves", "prey", "talons", "tree stump"],
#     "pose": ["mantling over its prey on a stump, wings spread down to the ground, head turned"],
#     "race": ["giant owl"],
#     "role": ["beast"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
