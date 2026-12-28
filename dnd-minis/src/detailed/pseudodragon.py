"""Pseudodragon, Tiny, 25 mm base: a cat-sized little dragon perched with its forefeet up on a weathered
stone, neck raised in a curious S-curve and head cocked to its left, wings half raised behind it, its
long tail sweeping round the right side of the base to a scorpion-like stinger lifted at the front.

Body: a spine-swept trunk (one tapering tube from the back of the skull to the stinger, with chest,
belly and hip masses blended in); overlapping scales over the hide, finer on the head and limbs, and
small transverse belly plates down the throat, chest and belly (the Young Green Dragon's scale pass,
`young_dragon.scale_pass`, at half pitch; resin only); a row of small fins from the crown down the neck to
the hips, thin, long-based and raked well back to a point (not square tabs).

Limbs (on the Imp's realism kit, `imp.py`: swept elliptical limb sections `_Limb`, digitigrade feet
`_foot`): crouched hind legs with heavy haunches, kneecaps, a calf belly and a heel point, the feet
flat on the ground with three hooked toes and a dewclaw; slim forelegs with the elbows tucked back,
the forefeet planted on top of the stone with the claws hooked over it.

Wings: two bat-style dragon wings (`imp._wing`: muscled humerus, bowed forearm, knobbly wrist, a clawed
thumb on the leading edge, four tapering finger bones with knuckles and talons; scalloped, hemmed
membranes with tension ridges in resin), rooted on the shoulder blades and joined to the flanks at the
hips, half raised behind the back.

Head: a short, rounded dragon head with a big cranium and a short snout: two large eyes with slit
pupils under heavy brow ridges, nostrils at the snout tip, a closed mouth with a smiling lip line and
two small fangs over the lower lip, two swept-back horns with growth rings, a fan frill of three webbed
spines behind each cheek, and a short crest down the skull.

Base (rocky): a weathered stone under the forefeet, a cut gemstone and a spill of coins at the front
left (a pseudodragon's hoard), two toadstools and pebbles.

Engraved HP 7 (SRD 5.1 Pseudodragon).

Conventions: millimetres, Z up, the pseudodragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Pseudodragon", "diam": 25.0, "size": "S", "height": 15.0, "color": (150, 96, 70)}
TAGS = {"category": "monster", "race": "pseudodragon", "creature_type": "dragon", "role": "familiar",
        "weapons": [], "gear": ["stone", "gemstone", "coins"], "armor": "none",
        "features": ["wings", "scales", "horns", "frill", "claws", "fangs", "tail", "stinger", "spines", "digitigrade"],
        "pose": "perched, forefeet on a stone, head cocked"}
INFO = {}


def build():
    return rustmodel.build("pseudodragon", INFO)  # dnd-models/src/models/pseudodragon.rs


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pseudodragon.py",
#  "items": [
#   {"id": "detail:pseudodragon", "name": "Pseudodragon", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "hp": 7, "armor_class": 13, "challenge": 0.25, "stat_block": "Pseudodragon (SRD 5.1)", "engraved": "HP 7",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "forest", "hills", "jungle", "mountain", "swamp", "urban"],
#     "features": ["claws", "digitigrade", "fangs", "frill", "horns", "scales", "spines", "stinger", "tail", "wings"],
#     "gear": ["coins", "gemstone", "stone"],
#     "pose": ["perched, forefeet on a stone, head cocked"],
#     "race": ["pseudodragon"],
#     "role": ["familiar"]}}
#  ]}
# ///
