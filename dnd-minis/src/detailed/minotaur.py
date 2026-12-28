"""Minotaur, Large, 50 mm base: a bull-headed brute standing its ground in the labyrinth, head lowered
and horns forward, bellowing, its right fist round the haft of a great double-bitted axe planted on
the floor beside it and its left fist raised in a guard beside the head, elbow flung out and back.

Body (on the Ogre kit's limbs: `ogre.arm_ops`, `ogre.leg_ops2`, `ogre.grip_ops`, `ogre.fist_ops`) but
lean and heavily muscled instead of fat: a V-shaped torso with broad slab pectorals, a six-pack of
rectus segments between the obliques and serratus, lats flaring under the arms and a huge trapezius
hump rising into the bull neck. Thighs carved with the grooves between the quadriceps, the vastus
medialis teardrop, the IT band and the hamstrings, the calf split between its two heads, and coarse
hide hair over thighs, shins, hips and buttocks. Legs end in shaggy fetlocks over big cloven hooves
(scaled to carry the mass) with dewclaws behind.
Head: a broad bull skull lowered on the neck, a flat poll with a tangle of curls between the horn
roots, a short deep muzzle to a wide moist nose pad with flared nostrils and a ring through the septum,
side-set eyes under heavy brows, the lower jaw dropped in a bellow with a lip rim and the tongue lying
in the floor of the mouth, horizontal ears and thick horns of oval (flattened) section sweeping out,
forward and up to sharp tips, with raised growth ridges near the roots and lengthwise grain beyond.
Hide: faint large-scale variation; coarse hair on the chest, down the belly and on the forearms; a
bull's tail with a tuft.
Gear: a wrap of overlapping hide strips hung all round a thick belt (seamed edges, notched ragged hems,
ending above the knee) with a bronze disc buckle; a greataxe with a wrapped haft, a bronze butt cap and
two crescent bits bevelled to their edges.

Base (flagstone): the labyrinth floor with a broken stretch of block wall behind, its courses bedded
in recessed mortar, the blocks chipped at their edges and pitted, one fallen from the top course lying
tilted on the floor; rubble and a skull.

Engraved HP 76 (SRD 5.1 Minotaur).

Conventions: millimetres, Z up, the minotaur faces -Y, x > 0 is its left side.
"""


from detailkit import rustmodel

META = {"name": "Minotaur", "diam": 50.0, "size": "L", "height": 52.0, "color": (132, 98, 74)}
TAGS = {"category": "monster", "race": "minotaur", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["greataxe"], "gear": ["belt", "hide kilt", "nose ring"], "armor": "none",
        "features": ["bull head", "horns", "hooves", "tail", "muscular", "nose ring"],
        "pose": "standing its ground, bellowing, axe planted"}
INFO = {}


def build():
    return rustmodel.build("minotaur", INFO)  # dnd-models/src/models/minotaur.rs


def measure_height(m):
    """Top of the poll above the base top (horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/minotaur.py",
#  "items": [
#   {"id": "detail:minotaur", "name": "Minotaur", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 52.0, "hp": 76, "armor_class": 14, "challenge": 3.0, "stat_block": "Minotaur (SRD 5.1)", "engraved": "HP 76",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss", "caves", "plane-of-earth", "underdark"],
#     "features": ["bull head", "hooves", "horns", "muscular", "nose ring", "tail"],
#     "gear": ["belt", "hide kilt", "nose ring"],
#     "origin": ["greek", "roman"],
#     "pose": ["standing its ground, bellowing, axe planted"],
#     "race": ["minotaur"],
#     "role": ["brute"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
