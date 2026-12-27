"""Mind Flayer, Medium, 25 mm base: a tall, gaunt aberration in layered robes stands over the remains of an
Underdark adventurer, its left hand thrust up and forward, long fingers splayed, loosing a coiling psionic
vortex from the palm, its right hand cradling the skull of its last meal, the crown sawn away; the four tentacles of its
face writhe over its chest.

Body on the human kit (`human.solve_pose`, `arm_ops`): a long, lean frame, slightly stooped, the head pitched
forward toward its target. Head: a swollen, bulbous cranium elongated up and back, veined with raised,
branching vessels and furrowed over the crown and occiput with brain-like sulci (resin); a narrow face with
no nose, a median forehead ridge, two large, pupil-less almond eyes set wide in deep sockets under heavy brow
ridges with lower-lid folds; a lamprey mouth (a lipped ring of inward-hooked teeth) in the hub of four
tentacles: the inner pair hanging down over the chest and curling at the tips, the outer pair flaring out and
coiling, one reaching toward the raised hand; each tentacle is one seamless tapering tube with a row of
suckers on its concave face (resin). A thin neck with throat tendons.

Hands: long, three-fingered with an opposed thumb, swollen knuckles and short pointed nails. Garments: a tall
flared collar of eleven curved ribs standing behind the head, webbed between and edged with a rolled hem, the
rib tips running on as spikes; layered, chitin-like shoulder lames (three overlapping plates a side); a
fitted bodice with a high neckline and drape folds; a girdle with a round brooch bearing an eye-and-tentacle
sigil; a long robe in pipe folds pooling on the ground, with a front tabard panel bordered by a raised band and
an embroidered band of glyphs round the skirt; bell sleeves ending in a cuff band over bare forearms. The
forward foot's three long toes show under the hem. A cloak falls from under the collar down the back in
nine deep pipe folds to a trailing hem. The psionic blast: a double helix coiling out of the
palm and widening forward, with sparks at its front.

Base (rocky): an Underdark cave floor with three dripstone stalagmites with growth rings, a cluster of cave
mushrooms, a cluster of angular crystals, and a fallen adventurer's remains: a skull with its crown broken
away over a shallow, emptied brain pan, the broken skull cap beside it, scattered long bones and a dropped shortsword.

Engraved name only: no Mind Flayer stat block exists in SRD 5.1 or SRD 5.2 (5e-bits/5e-database,
src/2014/en/5e-SRD-Monsters.json and src/2024/en/5e-SRD-Monsters.json, checked 2026-12-23).

Conventions: millimetres, Z up, the mind flayer faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mind Flayer", "diam": 25.0, "size": "M", "height": 27.0, "color": (150, 120, 160)}
TAGS = {"category": "monster", "race": "mind flayer", "creature_type": "aberration", "role": "spellcaster",
        "weapons": ["psionics", "tentacles"], "gear": ["robes", "collar", "brooch", "skull"], "armor": "none",
        "features": ["face tentacles", "bulbous cranium", "pupil-less eyes", "veined skin", "high collar",
                     "three-fingered hands", "psionic blast", "victim remains"],
        "pose": "standing, psionic blast from the raised hand, skull cradled in the other"}
INFO = {}


def build():
    return rustmodel.build("mind_flayer", INFO)  # dnd-models/src/models/mind_flayer.rs


def measure_height(m):
    """Crown of the cranium above the base top (collar spikes and the psionic helix excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mind_flayer.py",
#  "items": [
#   {"id": "detail:mind_flayer", "name": "Mind Flayer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["bulbous cranium", "face tentacles", "high collar", "psionic blast", "pupil-less eyes", "three-fingered hands", "veined skin", "victim remains"],
#     "gear": ["brooch", "collar", "robes", "skull"],
#     "pose": ["standing, psionic blast from the raised hand, skull cradled in the other"],
#     "race": ["mind flayer"],
#     "role": ["spellcaster"],
#     "weapons": ["psionics", "tentacles"]}}
#  ]}
# ///
