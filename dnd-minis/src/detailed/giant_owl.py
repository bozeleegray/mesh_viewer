"""Giant Owl, Large, 50 mm base: the great hunting owl of old forests, wise enough to speak Sylvan, and a mother.
A giant rat has stolen an egg out of her nest in a broken tree stump. She comes down on the rim with both wings
raised, one foot on the wood, and with the other pins the thief by the tail. Her owlet looks on from between her feet.

- Head: turned and bent toward the thief. A deep facial disc, one bowl round each eye with radiating disc feathers, framed
  by a double ruff; big eyes with iris ring and pupil under a scowl of brow feathers, a hooked bill half open, two
  ear tufts of three feathers each.
- Wings: raised. 21 flight feathers on each fan round from the hand to the elbow; each is a separate cupped vane with a
  shaft, slanting barbs and faint cross bars. Three rows of coverts on both faces, a feathered arm, an alula.
- Body: overlapping feathers in rings from the rump to the neck, down over the thighs and shanks to the scaled toes; a
  tail of nine feathers spread over the back of the stump.
- Thief: a giant rat up on its hind legs in mid-stride, the egg in its arms, screaming; its tail is taut up to the talons
  and curls free behind them.
- Nest: twigs woven round the front of the hollow, one egg left, and an owlet in down with its bill open.
- Stump: furrowed bark, splinters standing up at the back of the break, six roots, bracket fungi.

Base: leaf mold with fallen leaves, toadstools, stones and an owl pellet with a small skull and bones in it.
On FDM the feathers are thicker and without barbs, the splinters lower, the rat has no whiskers.

SRD 5.1 stat block: Giant Owl, HP 19.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Owl", "diam": 50.0, "size": "L", "height": 36.0, "color": (128, 104, 78)}
TAGS = {"category": "monster", "race": "giant owl", "creature_type": "beast", "role": "beast",
        "weapons": ["talons", "beak"], "gear": [], "armor": "none",
        "features": ["giant owl", "feathered wings", "facial disc", "ear tufts", "talons", "owlet", "nest", "egg",
                     "giant rat", "tree stump", "bracket fungus", "toadstools", "owl pellet", "leaves"],
        "pose": "landing on a stump with raised wings, pinning a giant rat by the tail"}
INFO = {}


def build():
    return rustmodel.build("giant_owl", INFO)  # dnd-models/src/models/giant_owl.rs


def measure_height(m):
    """Top of the ear tufts above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_owl.py",
#  "items": [
#   {"id": "detail:giant_owl", "name": "Giant Owl", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "hp": 19, "armor_class": 12, "challenge": 0.25, "stat_block": "Giant Owl (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest"],
#     "features": ["bracket fungus", "ear tufts", "egg", "facial disc", "feathered wings", "giant owl", "giant rat", "leaves", "nest", "owl pellet", "owlet", "talons", "toadstools", "tree stump"],
#     "pose": ["landing on a stump with raised wings, pinning a giant rat by the tail"],
#     "race": ["giant owl"],
#     "role": ["beast"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
