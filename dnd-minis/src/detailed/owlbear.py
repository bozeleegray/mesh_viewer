"""Owlbear (#73), Large, 50 mm base: reared up on its hind legs to threaten, the right forelimb
raised high and the left swiping forward with the claws spread, the head thrust forward and the
beak gaping in a roar.

Realism pass: a grizzly build rather than a plush toy. A long torso leaning forward from heavy
haunches: a tucked abdomen (no pot belly), a deep ribcage and broad chest, and the grizzly's big
shoulder hump of muscle rising behind the neck. Heavy forelimbs without joint balls: a deltoid and
triceps mass on the upper arm, a point of the elbow, a thick forearm with its muscle belly high on the
extensor side and a mass of long hanging fur behind. Bear forepaws: a broad flat paw with five short
toes in a shallow arc, long, curved, tapering claws spread in a swipe, digital, metacarpal and carpal
pads. Powerful hind legs: one thigh mass over the hamstrings and rump, a kneecap, a calf with an
Achilles tendon to the heel, and long plantigrade feet flat on the ground with five toes and short
claws.
Great-horned-owl head: a broad, flat-faced skull; a facial disc of two dishes with radiating
feather grooves, framed by a rim of two staggered rows of short pointed feathers; deep-set, forward
eyes with large pupils sunk in sockets under a heavy feathered brow ridge that drops in a V-shaped
scowl to the beak; a strongly hooked, laterally compressed raptor beak (cere with nostrils, the
culmen curving down to a sharp hook, the lower mandible dropped for an open gape whose corners run
back under the facial feathers); bristle feathers over the base of the beak; ear tufts of three
layers of curved, graded feathers rising from the outer ends of the brows.
Feathers and fur: carved overlapping feather rows (FeatherFur, scalloped tips staggered row to row)
on the crown, nape, throat and breast, small on the head and larger on the breast, grading into
directional lock fur (bugbear.LockFur) on the body: short on the paws and feet, long on the hump,
flanks, forearm backs and breeches.
Packed-earth base with a few stones.

Second realism pass: the ear tufts no longer fan out into eight separate feathers (they read as antlers
or fingers); the feathers lie bundled in one tapering tuft that sweeps back and out, only the tips
parting into feathered ends. The stub tail is smaller and tucked into the rump fur instead of standing
out as a ball, and the palm's metacarpal pad on the raised paw is a broad low bar instead of a lip.

Conventions: millimetres, Z up, the owlbear faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Owlbear", "diam": 50.0, "size": "L", "height": 45.0, "color": (150, 128, 104)}
TAGS = {"category": "monster", "race": "owlbear", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": [], "armor": "none", "features": ["open mouth", "fur", "feathers", "claws", "beak"], "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("owlbear", INFO)  # dnd-models/src/models/owlbear.rs


def measure_height(m):
    """Crown of the head above the base top (ear tufts excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/owlbear.py",
#  "items": [
#   {"id": "detail:owlbear", "name": "Owlbear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "hp": 59, "armor_class": 13, "challenge": 3.0, "stat_block": "Owlbear (SRD 5.1)", "engraved": "HP 59",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest", "hills", "jungle", "mountain"],
#     "features": ["beak", "claws", "feathers", "fur", "open mouth"],
#     "pose": ["rearing"],
#     "race": ["owlbear"],
#     "role": ["monster"]}}
#  ]}
# ///
