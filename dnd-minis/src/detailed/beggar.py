"""Beggar (#50), Medium, 25 mm base: a hunched, gaunt old beggar shuffling forward, leaning on a shepherd's
crook in the right hand and holding a wooden begging bowl out in the left.

Head: the naturalistic face of the bandit kit, aged and starved: sunken cheeks under sharp cheekbones,
hollow temples, bags under the eyes, crow's feet, three furrows across the brow and a frown crease, the
corners of the mouth turned down, coarse stubble on the jaw, chin and upper lip. The chin is lifted toward
the passer-by from a loose hood drawn forward round the face: a soft point that sags down the back, sides
that fall to the shoulders and end at the jaw in front, leaving the scrawny throat bare, drape grooves running from the
opening back over the crown and hanging from the point, a frayed, bitten edge round the face and a rip in
the side. Layered rags: a long under-robe to mid-calf with tubular folds and a frayed, notched hem with a
few hanging threads; a shorter over-tunic to the hips with its own ragged hem; a flat wool shawl lying
close over the hunched back and shoulders, with fold grooves radiating from the neck, a frayed zig-zag
edge and a woven darn; wide sleeves with torn cuffs over bony wrists (wrist knob and tendons); a rope belt
knotted at the hip; stitched patches on the robe, tunic and shawl. A lumpy sack, cinched at the neck,
rides on the back from a rope slung over the right shoulder; a dented tin cup hangs by its handle from the
belt on the right hip. Thin shins wrapped in bands of cloth; bare feet bound in cloth wrappings with the
toes poking out. Crook: a knotted staff with a rag tied under a hook that curls forward, gripped by a
knuckled hand with raised tendons. Bowl: a turned wooden bowl with a rolled rim and two coins in it,
resting on the upturned palm with the fingers curled up its side.

Base (cobblestone): the crook planted in a rain puddle, a crust of bread broken off a loaf, two dropped
coins and tufts of scattered straw.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Beggar", "diam": 25.0, "size": "M", "height": 31.0, "color": (150, 138, 120)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "beggar", "weapons": [],
        "gear": ["crook", "bowl", "coins", "rope", "sack", "tin cup"], "armor": "none",
        "features": ["hood", "rags", "hunched", "barefoot", "stubble", "patches", "bread", "straw", "puddle"],
        "pose": "shuffling"}
INFO = {}


def build():
    return rustmodel.build("beggar", INFO)  # dnd-models/src/models/beggar.rs


def measure_height(m):
    """Crown of the head (under the hood) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beggar.py",
#  "items": [
#   {"id": "detail:beggar", "name": "Beggar", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/beggar.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["barefoot", "bread", "hood", "hunched", "patches", "puddle", "rags", "straw", "stubble"],
#     "gear": ["bowl", "coins", "crook", "rope", "sack", "tin cup"],
#     "pose": ["shuffling"],
#     "race": ["human"],
#     "role": ["beggar"]}}
#  ]}
# ///
