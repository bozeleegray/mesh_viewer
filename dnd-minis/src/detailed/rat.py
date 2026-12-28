"""Giant Rat (#66), Small, 25 mm base: a brown (sewer) rat scaled up, crouched low on all fours with the
head lowered and turned a little to its right, sniffing and snarling; the long tail lies on the sewer
cobbles around its left side.

Realism pass: long, low body with an arched back rising to a heavy rump, haunches over plantigrade hind
feet (long soles, five toes, the middle three longest, claws); slim forelimbs on small planted hands
(four splayed fingers and a thumb nub, claws). Long tapering head: a wedge from the cranium to a pointed
muzzle with puffy whisker pads (staggered rows of whisker-follicle dimples: free whiskers at the minimum
feature size read as tusks), a small rhinarium with nostril slits over a split upper lip, the lip lifted
off a pair of yellow chisel incisors with the longer lower pair behind (mouth a little open); small dark
almond eyes set in shallow sockets; smaller rounded ears set low on the back of the skull,
half-ellipsoid cupped shells with a rolled rim and an ear-canal hollow at the base of the concha. Coarse
directional lock fur flowing back from the nose over the body: short and close on the face and legs,
coarser along the back, longest (guard hairs) over the rump. The tail tapers strongly from a thick root
to a fine tip, with fine shallow scale rings (staggered tiles on resin; smooth where it leaves a furred
sheath at the root) and sparse short hairs lying along it (resin).

Conventions: millimetres, Z up, the rat faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Rat", "diam": 25.0, "size": "S", "height": 9.0, "color": (150, 138, 128)}
TAGS = {"category": "monster", "race": "giant rat", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": [], "armor": "none", "features": ["snarl", "whiskers", "fur", "claws", "tail"], "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("giant_rat", INFO)  # dnd-models/src/models/giant_rat.rs


def measure_height(m):
    """Highest point of the head or the arched back above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rat.py",
#  "items": [
#   {"id": "detail:giant_rat", "name": "Giant Rat", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 9.0, "preview": "dnd-minis/previews/detail/giant_rat.jpg", "hp": 7, "armor_class": 12, "challenge": 0.125, "stat_block": "Giant Rat (SRD 5.1)", "engraved": "HP 7",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["claws", "fur", "snarl", "tail", "whiskers"],
#     "pose": ["crouching"],
#     "race": ["giant rat"],
#     "role": ["animal"]}}
#  ]}
# ///
