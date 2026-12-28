"""Crocodile (new monster), Large, 50 mm base: a big river crocodile crawling up a muddy bank, its
body swinging in an S-curve, the head turned toward the viewer and the tail sweeping round behind.

Body: one seamless form swept along a Catmull-Rom spline with a flattened section that changes
along it: a long tapering snout, a broad flat skull with raised eye sockets and slit-pupilled eyes
on top, a nostril dome at the tip, a thick neck, a broad belly-low body, heavy hips and a tail
that is taller than wide toward its tip. Jaws: open, with teeth along both edges (detail pass 2). Back: rows of raised oval osteoderms (scutes) in a grid over the
neck and back, two keeled rows down the tail that merge into a single crest of triangular plates.

Legs: splayed sprawling legs, each an upper leg held out sideways, an elbow or knee bent down, a
short lower leg and a webbed foot flat on the mud with clawed toes (five front, four rear).

Base (packed earth, a riverbank): a pool of still water at the front, a clump of reeds, a broken
spear shaft and pebbles.

Detail pass (#56, Personal#650): the tail crest is now upright, laterally flat plates, each a keel plate
rising to a blunt, back-raked point, taller toward the hips, so it reads in profile; the reeds are
curved stems rooted in muddy tussocks, every other one with a cattail head and spike; the broken spear
has a socket, a two-turn binding, a leaf-shaped blade with a midrib and a splintered break. The lateral
fold now sits inside the flank (it barely touched it and left hairline tunnels under it), and the belly
panel scores are shallower (they cut under the fold and left a thin flap).

Detail pass 2 (#56): the jaws gape. The skull and upper jaw are lifted 18 degrees about a hinge at the
back of the skull, the lower jaw rests its chin on the mud, conical teeth line both jaw edges, and the
mouth floor has a shallow trough with a tongue pad. The elbows and knees sit lower.

Engraved HP 19 (SRD 5.1 Crocodile).

Conventions: millimetres, Z up, the crocodile faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Crocodile", "diam": 50.0, "size": "L", "height": 10.0, "color": (118, 128, 96)}
TAGS = {"category": "monster", "race": "crocodile", "creature_type": "beast", "role": "ambusher",
        "weapons": ["bite"], "gear": ["spear"], "armor": "none",
        "features": ["scutes", "teeth", "tail crest", "slit pupils", "sprawling legs"], "pose": "crawling"}
INFO = {}


def build():
    return rustmodel.build("crocodile", INFO)  # dnd-models/src/models/crocodile.rs


def measure_height(m):
    """Top of the back above the base top (reeds excluded)."""
    return INFO["body_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/crocodile.py",
#  "items": [
#   {"id": "detail:crocodile", "name": "Crocodile", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 10.0, "preview": "dnd-minis/previews/detail/crocodile.jpg", "hp": 19, "armor_class": 12, "challenge": 0.5, "stat_block": "Crocodile (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["swamp", "urban", "water"],
#     "features": ["scutes", "slit pupils", "sprawling legs", "tail crest", "teeth"],
#     "gear": ["spear"],
#     "pose": ["crawling"],
#     "race": ["crocodile"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///
