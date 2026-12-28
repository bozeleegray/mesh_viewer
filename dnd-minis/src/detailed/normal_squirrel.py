"""Normal Squirrel, Tiny, 25 mm base: a perfectly ordinary garden squirrel on the ridge of the bird feeder it was never supposed to reach, one arm round an acorn and the other hand putting one more seed into a cheek that is already full. Everything the homeowner has tried so far lies around it in pieces, and there is a second squirrel in the feeder.

Built here:
- Squirrel: sitting on its folded hind legs, long hind feet clamped to both slopes of the roof; arched back, wedge of a
  head cocked and turned to its left, large dark eyes, tufted ears, cheeks stuffed unequally. The coat is laid in
  overlapping locks that follow the body, longer on the chest.
- Tail: a plume of about 170 long locks, in an S up behind the back with the tip curled over; an arrow has gone right
  through it without being noticed.
- Bird feeder: gabled house of boards, knocked off its chain and down at one corner, uneven shingles with a few missing.
  A young squirrel looks out of the entrance hole, its cheeks too full to go back in.
- What did not work: a sword snapped across the blade (slashing), arrows (piercing), a wizard's hat with a bite out of the
  brim (psychic), a horn split at the bell (thunder).

Base (earth): lawn with grass tufts, spilled seed, acorns and the end of the feeder's chain.

Comic outlier, no published statistics: hit points, armor class, challenge rating and bite are those of the SRD 5.1
Weasel; the immunities and resistances are the joke and stand in dnd/other_stat_blocks.json.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Normal Squirrel", "diam": 25.0, "size": "S", "height": 23.0, "color": (196, 138, 92)}
TAGS = {"category": "monster", "race": "squirrel", "creature_type": "beast", "role": "garden pest",
        "weapons": ["bite"], "gear": ["acorn"], "armor": "none",
        "features": ["squirrel", "bushy tail", "ear tufts", "stuffed cheeks", "acorn", "bird feeder", "broken sword",
                     "arrow through the tail", "snapped arrow", "chewed wizard hat", "split horn", "young squirrel"],
        "pose": "sitting on a wrecked bird feeder, hugging an acorn and stuffing its cheek"}
INFO = {}


def build():
    return rustmodel.build("normal_squirrel", INFO)  # dnd-models/src/models/normal_squirrel.rs


def measure_height(m):
    """Highest point (tail or ear tufts) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/normal_squirrel.py",
#  "items": [
#   {"id": "detail:normal_squirrel", "name": "Normal Squirrel", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/normal_squirrel.jpg", "hp": 1, "armor_class": 13, "challenge": 0.0, "stat_block": "Normal Squirrel (Homebrew)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "urban"],
#     "features": ["acorn", "arrow through the tail", "bird feeder", "broken sword", "bushy tail", "chewed wizard hat", "ear tufts", "snapped arrow", "split horn", "squirrel", "stuffed cheeks", "young squirrel"],
#     "gear": ["acorn"],
#     "immunity": ["piercing", "psychic", "slashing", "thunder"],
#     "pose": ["sitting on a wrecked bird feeder, hugging an acorn and stuffing its cheek"],
#     "race": ["squirrel"],
#     "resistance": ["acid", "cold", "fire", "force", "lightning", "necrotic", "poison", "radiant"],
#     "role": ["garden pest"],
#     "weapons": ["bite"]}}
#  ]}
# ///
