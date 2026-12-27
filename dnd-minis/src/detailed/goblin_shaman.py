"""Goblin Shaman, Small, 25 mm base: a wizened, hunched goblin witch-doctor capering beside a smoking
ritual cauldron, a gnarled staff topped with a horned animal skull, feathers and dangling charms thrust up
in its right hand, and the left hand flung out with a lick of witch-fire dancing on the palm.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) at goblin proportions
(scale 0.7, big head, long arms, bandy legs). Head, built here: a large bald cranium, long drooping
pointed ears, a long hooked nose, a wide fanged grin, heavy brow and beady eyes, warts. Hands: long
clawed fingers (`ghoul._hand`) and a fist round the staff. Bare, long-toed feet.

Gear: a mantle of layered feathers over the shoulders, a necklace of finger bones and teeth, a ragged
hide loincloth, bone bracelets; the staff (a crooked shaft wound with cord) topped with a horned skull,
two feathers and three dangling bone charms. Fire: the Imp's licking flame (`imp._flame_ops`).

Base (rocky): a small three-legged cauldron over a ring of fire stones with a curl of smoke, a fallen
feather, and pebbles.

Generic goblin spellcaster (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Goblin Shaman", "diam": 25.0, "size": "S", "height": 17.0, "color": (108, 124, 76)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "caster",
        "weapons": ["staff", "witch-fire"], "gear": ["feather mantle", "bone necklace", "loincloth", "cauldron"], "armor": "hide",
        "features": ["pointed ears", "hooked nose", "fangs", "warts", "claws", "flames"], "pose": "capering, staff raised"}
INFO = {}


def build():
    return rustmodel.build("goblin_shaman", INFO)  # dnd-models/src/models/goblin_shaman.rs


def measure_height(m):
    """Top of the head above the base top (ears and the staff excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_shaman.py",
#  "items": [
#   {"id": "detail:goblin_shaman", "name": "Goblin Shaman", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/goblin_shaman.jpg", "hp_note": "Goblin caster", "engraved": "Goblin caster",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["claws", "fangs", "flames", "hooked nose", "pointed ears", "warts"],
#     "gear": ["bone necklace", "cauldron", "feather mantle", "loincloth"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["capering, staff raised"],
#     "race": ["goblin"],
#     "role": ["caster"],
#     "weapons": ["staff", "witch-fire"]}}
#  ]}
# ///
