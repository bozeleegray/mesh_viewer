"""Ghast, Medium, 25 mm base: a bloated, rotting ghoul-lord loping on all fours over the floor of a
charnel pit beside a half-eaten corpse, its swollen belly sagging nearly to the ground, a long, flat tongue
lolling from a lipless snarl of fangs, both long-clawed hands splayed on the bones as it lunges, the reek
of the grave pooled round its feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) in a crouched,
four-limbed lope: the arms planted forward, the legs bent under it. Gaunt limbs with a grossly distended,
sagging belly marked with stretch marks, and a hunched, knobbly spine. Hands and feet: long, hooked claws
(`ghoul._hand`, longer talons). Head: low and thrust forward, ghoulish and elongated, with the muzzle and
jaw drawn forward, deep sunken sockets with pinpoint eyes, sunken cheeks, nasal slits, long pointed ears,
and a lipless snarl of long jagged fangs round a gaping mouth. A long, flat, prehensile tongue lolls out
and curls. Hide: blotchy, sloughing noise with large open sores, eaten back to raw, striated muscle inside
puffy, ragged rims.

Base (rocky): a charnel pit floor with a broken rim of heaped stones along the back. A half-eaten corpse
(gnawed ribs, spine, pelvis, a severed arm, a skull) lies in a spreading pool of gore with clots. Low grave
mist is pooled round the ghast's hands and feet, among skulls and long bones.

Engraved HP 36 (SRD 5.1 Ghast).

Conventions: millimetres, Z up, the ghast faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ghast", "diam": 25.0, "size": "M", "height": 16.0, "color": (150, 156, 128)}
TAGS = {"category": "monster", "race": "ghast", "creature_type": "undead", "role": "ghoul-lord",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["bloated belly", "long tongue", "fangs", "claws", "sores"], "pose": "loping on all fours"}
INFO = {}


def build():
    return rustmodel.build("ghast", INFO)  # dnd-models/src/models/ghast.rs


def measure_height(m):
    """Top of the head above the base top (stench wisps excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ghast.py",
#  "items": [
#   {"id": "detail:ghast", "name": "Ghast", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/ghast.jpg", "hp": 36, "armor_class": 13, "challenge": 2.0, "stat_block": "Ghast (SRD 5.1)", "engraved": "HP 36",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss", "arctic", "caves", "desert", "forest", "grassland", "hills", "mountain", "ruins", "sewer", "shadowfell", "swamp", "temple", "tomb", "underdark", "urban"],
#     "features": ["bloated belly", "claws", "fangs", "long tongue", "sores"],
#     "immunity": ["poison"],
#     "pose": ["loping on all fours"],
#     "race": ["ghast"],
#     "resistance": ["necrotic"],
#     "role": ["ghoul-lord"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
