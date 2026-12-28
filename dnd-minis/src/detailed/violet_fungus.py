"""Violet Fungus, Medium, 25 mm base: a man-high toadstool that shuffles across the cave floor on its root
mat and lashes at prey with rotting tendrils.

Pose: the fungus leans a little toward the viewer, its broad cap tipped forward and to its right. Four
tendrils sprout from the stalk below the ring. The front-right tendril rears up and forward in an S with a
hooked, curling tip, ready to strike; the left one sweeps out sideways with its tip drooping; the rear one
hangs and trails back over the floor; the front-left one creeps low along the ground and coils round the
skull of an earlier victim.

Body: a thick fibrous stalk, swollen in the middle, rising from a flared foot that splits into a mat of
lumpy rootlets spreading over the floor. Fibrous striations of uneven length wander and twist up the stalk.
Two thirds of the way up hangs the annulus, a thin membranous skirt in soft pleats with a ragged, torn hem. The cap is a broad, lumpy, slightly lopsided
dome, an even shell with a wavy flat-cut rim and a straight inner rim wall (no thin wedge at the lip); its
top is studded with flat, irregular veil patches (the violet blotches of the creature), and its underside is hollow
with radial gill grooves round the stalk apex. FDM mode drops the stalk fibre grooves and blister pits.

Tendrils (realism pass): each one seamless tube tapering from 0.85 mm to the feature minimum, swelling and
pinching irregularly along its length, with sunken rot blisters (some burst), the tips curled.

Base (earth): a half-buried skull with a rusted, dented open helm beside it, a long bone, a clump of young
button mushrooms (the fungus's spawn) at the back, rot patches of fungal growth on the soil, and pebbles.

Conventions: millimetres, Z up, the fungus faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Violet Fungus", "diam": 25.0, "size": "M", "height": 22.0, "color": (146, 112, 168)}
TAGS = {"category": "monster", "race": "violet fungus", "creature_type": "plant", "role": "monster",
        "weapons": [], "gear": ["skull", "rusted helm", "bone"], "armor": "none", "features": ["mushroom cap",
        "stalk", "tendrils"], "pose": "leaning"}
INFO = {}


def build():
    return rustmodel.build("violet_fungus", INFO)  # dnd-models/src/models/violet_fungus.rs


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/violet_fungus.py",
#  "items": [
#   {"id": "detail:violet_fungus", "name": "Violet Fungus", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/violet_fungus.jpg", "hp": 18, "armor_class": 5, "challenge": 0.25, "stat_block": "Violet Fungus (SRD 5.1)", "engraved": "HP 18",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["necrotic"],
#     "environment": ["caves", "forest", "swamp", "underdark"],
#     "features": ["mushroom cap", "stalk", "tendrils"],
#     "gear": ["bone", "rusted helm", "skull"],
#     "pose": ["leaning"],
#     "race": ["violet fungus"],
#     "role": ["monster"],
#     "theme": ["mushroom"]}}
#  ]}
# ///
