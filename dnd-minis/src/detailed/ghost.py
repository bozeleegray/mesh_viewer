"""Ghost (#65, realism pass), Medium, 25 mm base: a hooded spectre in a burial shroud gliding forward out
of a pool of grave mist, both clawed hands reaching out.

Body: a gaunt, stooped frame under the cloth, so the shroud hangs the way real cloth would: it tents over
the shoulder points and collarbones, sags between them, rides over the shoulder blades and the hunched upper
back, and gathers at a narrow waist.

Shroud: drape folds fall from the shoulder points to the waist in front and from the shoulder blades at
the back; below the waist the cloth hangs in deep pipe folds that widen toward the hem, the skirt trailing
behind as the ghost glides forward. The hem is torn: it rides higher in front and hangs lower at the fold
ridges in blunt tongues; on resin it is hollow just above the edge, so the edge shows the cloth thickness
(the FDM build is solid there). The four longest tongues continue as thin tatters that stream back onto the
floor. Under the skirt, three strands of mist twist round each other down to a low pool of mist on the
floor, swirled into spiral ridges; with the tatters they carry the figure.

Hood: a cowl shell with a soft brim and a rolled hem round the opening, a deep shadowed interior with a
skull-like face (hollow orbits with ember points, gaping jaw), and cloth bagging at the back of the head.
Catenary cowl folds hang across the chest below the face.

Sleeves: bell sleeves that hang open: the sleeve sags into a heavy droop under each forearm, the cuff is cut
across with a softly rounded edge and an open mouth, compression folds bunch at the elbow and a drape fold
runs along the forearm, and two tatters hang from the lowest point of each sleeve, drawn back a little. Bony hands with radius and ulna showing in the cuff, knuckled four-fingered hands with
the middle fingers longest and long hooked claws, splayed as if grasping.

Cloth surface: a soft crumple and a fine weave texture. Base: cracked flagstone (a crypt floor).

Conventions: millimetres, Z up, the ghost faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ghost", "diam": 25.0, "size": "M", "height": 33.0, "color": (168, 176, 182)}
TAGS = {"category": "monster", "race": "ghost", "creature_type": "undead", "role": "spirit", "weapons": [],
        "gear": [], "armor": "none", "features": ["hood", "eyes glowing", "shroud", "claws", "bones", "ethereal"],
        "pose": "gliding"}
INFO = {}


def build():
    return rustmodel.build("ghost", INFO)  # dnd-models/src/models/ghost.rs


def measure_height(m):
    """Crown of the hood above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ghost.py",
#  "items": [
#   {"id": "detail:ghost", "name": "Ghost", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "hp": 45, "armor_class": 11, "challenge": 4.0, "stat_block": "Ghost (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["arctic", "desert", "ethereal-plane", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "shadowfell", "swamp", "temple", "tomb", "underdark", "urban", "water"],
#     "features": ["bones", "claws", "ethereal", "eyes glowing", "hood", "shroud"],
#     "immunity": ["cold", "necrotic", "poison"],
#     "pose": ["gliding"],
#     "race": ["ghost"],
#     "resistance": ["acid", "bludgeoning", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["spirit"]}}
#  ]}
# ///
