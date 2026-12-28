"""Gnoll, Medium, 25 mm base: a hyena-headed raider stalking forward on digitigrade legs, head thrown
back in a cackle, a crude barbed spear gripped upright in the right fist and the clawed left hand raised
and spread beside the head.

Head (on the canine kit), pushed forward on a long, thick neck: a heavy hyena muzzle with the jaw
dropped open over blunt, robust bone-crusher teeth, a tongue lying low in the lower jaw, a sagittal
crest and masseters, and large, rounded, upright ears: thin cupped blades (`EarCup`: a flat-backed
leaf whose side edges curl forward, inside an oval outline) with hair lines fanning up the back, an inner ridge and tragus on a thickened base, added after the fur so the rims stay crisp.

Fur (realism pass): `HairFur`, a short coat drawn as hair. The Boar / Bugbear lock tiers are kept low
(a hint of overlapping tufts along the lie of the fur) and cut by fine V-groove strands drawn out along
the lie and gently waved, so the coat reads as short hair with the muscle masses showing through
instead of clay or wax drips; shortest on the muzzle and feet, a little longer on the chest, cheeks and
shoulders, with shallow recessed hyena spots. Mane: a low hair band along the spine from the back of
the skull to the withers (the hair lying up and back), with rows of two or three tapered locks rooted on
it that rise off the skin and sweep back, longest over the nape and withers. Short tail ending in a
bushy, pointed brush of long strands with a few short tufts at the tip.

Body: hunched hyena build with high, heavy forequarters (trapezius hump, deep chest, high withers) and a
back sloping to narrow hips. Lean, muscled arms; the right hand closes round the spear (a flat back of
the hand with a knuckle ridge, tapered three-segment fingers slanting across the haft, index thickest
and little finger smallest, a two-segment thumb wrapping the other way over the index finger, short
hooked claws); the raised left hand has knuckled three-segment fingers hooking toward the palm, a claw at
each tip. Digitigrade legs (thigh and hamstrings, forward knee, high hock with a tendon) on compact
four-toed clawed feet. Gear: a folded hide loincloth front and back with ragged hems under a knotted rope
belt, a strap across the chest and back, and a necklace of fangs on a twisted cord. Spear: a knobbly
haft with a rope binding below a jagged, barbed iron head. Earth base with a gnawed long bone, a
trophy skull and pebbles.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gnoll", "diam": 25.0, "size": "M", "height": 33.0, "color": (150, 128, 92)}
TAGS = {"category": "monster", "race": "gnoll", "creature_type": "humanoid", "role": "raider", "weapons": ["spear"],
        "gear": ["necklace", "skull", "bone", "rope"], "armor": "none", "features": ["open mouth", "loincloth",
        "tail", "claws", "fur", "mane", "spots", "digitigrade"], "pose": "stalking"}
INFO = {}


def build():
    return rustmodel.build("gnoll", INFO)  # dnd-models/src/models/gnoll.rs


def measure_height(m):
    """Crown of the head above the base top (ears and mane excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnoll.py",
#  "items": [
#   {"id": "detail:gnoll", "name": "Gnoll", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/gnoll.jpg", "hp": 22, "armor_class": 15, "challenge": 0.5, "stat_block": "Gnoll (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["abyss", "desert", "forest", "grassland", "hills", "jungle", "mountain", "urban"],
#     "features": ["claws", "digitigrade", "fur", "loincloth", "mane", "open mouth", "spots", "tail"],
#     "gear": ["bone", "necklace", "rope", "skull"],
#     "pose": ["stalking"],
#     "race": ["gnoll"],
#     "role": ["raider"],
#     "weapons": ["spear"]}}
#  ]}
# ///
