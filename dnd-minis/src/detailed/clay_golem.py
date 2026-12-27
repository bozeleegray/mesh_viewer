"""Clay Golem, Large, 50 mm base: a hulking, hand-shaped figure of river clay lumbering forward, both
fists raised together over its head to bring them crashing down, its crude face pressed with deep
thumb-gouged eyes and a slot of a mouth, a sigil tablet pressed into its brow and chest, on a floor of
cracked, drying mud strewn with clay shards.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) blown up into heavy,
rounded masses: a barrel chest, a short neck sunk between hunched shoulders, thick club arms, and heavy,
slumped legs whose clay bellies out at the thighs and calves, folds at the knees (soft rolls in front,
creases behind) and sags over the ankles in two creased rolls onto broad, toeless feet. Fists: two
clasped fists, each with four curled, jointed fingers of slightly different lengths, creases between
them, a knuckle row and a thumb laid across the top. Surface: lumpy hand-worked clay, deep thumb gouges
with the clay they pushed up, loop-tool drag strokes that follow the surface with the raked grooves of
the tool's tines beside them, zig-zag drying cracks, and slumped, dripping lumps. Face: a heavy brow
ledge, deep thumb-pressed eye sockets, cheek lumps, a pinched nose with nostrils, a deep mouth slot over
a lower-lip ridge. Sigils: a raised, rimmed oval tablet on the brow and a round plate on the chest, each
with a recessed field pressed with incised marks.

Base (rocky): a slab of drying mud broken into polygonal cracks (Voronoi cell edges), a puddle inside a
heaped rim, two of the golem's footprints with the mud squeezed up around them, and lumpy, tilted clay
chunks fallen from it, their corners snapped off and a thumb print on each.

FDM: no tine grooves, finger or ankle creases, or pushed-up lumps; wider, softer strokes, cracks and
incisions.

Engraved HP 133 (SRD 5.1 Clay Golem).

Conventions: millimetres, Z up, the golem faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Clay Golem", "diam": 50.0, "size": "L", "height": 50.0, "color": (168, 112, 80)}
TAGS = {"category": "monster", "race": "clay golem", "creature_type": "construct", "role": "brute",
        "weapons": ["fists"], "gear": [], "armor": "none",
        "features": ["clay body", "thumb gouges", "cracks", "sigil tablets", "crude face"], "pose": "double-fist overhead slam"}
INFO = {}


def build():
    return rustmodel.build("clay_golem", INFO)  # dnd-models/src/models/clay_golem.rs


def measure_height(m):
    """Crown of the head above the base top (raised fists excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/clay_golem.py",
#  "items": [
#   {"id": "detail:clay_golem", "name": "Clay Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 133, "armor_class": 14, "challenge": 9.0, "stat_block": "Clay Golem (SRD 5.1)", "engraved": "HP 133",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["any"],
#     "features": ["clay body", "cracks", "crude face", "sigil tablets", "thumb gouges"],
#     "immunity": ["acid", "bludgeoning", "piercing", "poison", "psychic", "slashing"],
#     "pose": ["double-fist overhead slam"],
#     "race": ["clay golem"],
#     "role": ["brute"],
#     "weapons": ["fists"]}}
#  ]}
# ///
