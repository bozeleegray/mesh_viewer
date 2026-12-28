"""Wolf (#67), Medium, 25 mm base: a lean grey wolf stalking with its left fore paw raised (pads
showing) and the right hind leg pushing off, head low and level with the shoulders, snarling.

Realism pass: lean grey-wolf build with a deep, laterally narrow keel chest down to the elbows, a
sharp tuck-up into a slim loin and a sloping croup; long legs set close under the narrow chest.
Canine legs without joint balls: point of shoulder, upper arm, point of elbow, a forearm with its
muscle belly on the upper front, flat carpus with the carpal pad behind, a short sloping pastern and
compact oval paws (four arched toes, claws, dewclaw, digital and metacarpal pads); hindquarters as
one smooth thigh mass, gaskin with its muscle belly, an Achilles tendon to the point of the hock and a
long, near-vertical metatarsus. Long wedge head (a copy of the canine kit's head, stretched): flat
forehead dropping in a defined stop to a long, tapering muzzle, nose leather with comma nostrils and
a philtrum, transverse snarl wrinkles across the nose bridge and side wrinkles, the upper lip curled
off the canines, almond eyes under a furrowed brow. Short, broad-based triangular ears with rounded
tips, a deep inner cup and guard-hair tufts, set back for the snarl. Directional lock fur
(bugbear.LockFur) graded by region, carved into the coat rather than stuck on: velvet on the muzzle,
short and close on the face and lower legs, medium on the body (the saddle uses the body's pattern,
only deeper, so there is no seam along the back), the coat carried down over the upper legs, longer
hanging feathering behind the forearms (over a feathering volume) and on the breeches, long tiers in
the neck ruff, chest bib and swept-back cheek ruff. A bushy, straight-hanging tail brush reaching the
hocks, its long locks parted by shallow V grooves that twist slightly down the tail and converge on
the pointed tip. Earth-and-pebble base with grass tufts."""

from detailkit import rustmodel

META = {"name": "Wolf", "diam": 25.0, "size": "M", "height": 19.0, "color": (162, 156, 146)}
TAGS = {"category": "monster", "race": "wolf", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": [], "armor": "none", "features": ["snarl", "fur", "claws", "tail"],
        "pose": "stalking"}
INFO = {}


def build():
    return rustmodel.build("wolf", INFO)  # dnd-models/src/models/wolf.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wolf.py",
#  "items": [
#   {"id": "detail:wolf", "name": "Wolf", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "hp": 11, "armor_class": 13, "challenge": 0.25, "stat_block": "Wolf (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "forest", "grassland", "hills"],
#     "features": ["claws", "fur", "snarl", "tail"],
#     "pose": ["stalking"],
#     "race": ["wolf"],
#     "role": ["animal"]}}
#  ]}
# ///
