"""Huli jing, Medium, 25 mm base: the fox spirit of Chinese mythology, a shapeshifter that may be benevolent or
malevolent. The Shanhaijing tells of a fox with nine tails; older depictions branch the other eight tails out
of the main one. A Tang story says a fox could become human by wearing a skull and worshipping the Big Dipper,
trying skull after skull until one fitted without falling off. Here a nine-tailed fox stands up on its hind
legs in a graveyard, a human skull balanced on its head, its forepaws pressed together and its face raised to
the sky; two skulls that did not fit lie at its feet, and the seven stars of the Dipper are cut on a grave stele.

Body on the Wolf kit (`wolf.py`: legs, paws and head, as for the Kitsune), stood upright: the hind legs bent
under a vertical trunk, the forelegs raised with the paws together before the chest, the head tipped back.
- Head: the narrow fox head of the Kitsune (`wolf.head_ops` with a short, light muzzle), the ears laid back
  under the skull. The skull (`_skull`) sits over the crown like a cap, its face turned up with the fox's.
- Tails: one thick main tail from the croup down to the ground, with the other eight branching out of it in
  pairs and fanning across the back of the base, each a bushy brush with a swollen tip.
- Coat: directional lock fur (`bugbear.LockFur` through `canine.fur_pass`), a ruff on the chest.

Ground (earth): a grave stele with a rounded head and the Big Dipper's seven stars (raised studs joined by cut
lines), two fallen skulls (one with its jaw), pebbles and grass tufts.

FDM: shallower fur tiers, no star lines on the stele.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Huli jing", "diam": 25.0, "size": "M", "height": 18.0, "color": (208, 146, 82)}
TAGS = {"category": "monster", "race": "huli jing", "creature_type": "fey", "role": "shapeshifter",
        "weapons": ["bite", "claws"], "gear": ["skull"], "armor": "none",
        "features": ["nine tails", "branching tails", "fox", "skull", "pointed ears", "grave stele", "big dipper"],
        "pose": "standing on hind legs, skull on head, paws together, face to the sky"}
INFO = {}


def build():
    return rustmodel.build("huli_jing", INFO)  # dnd-models/src/models/huli_jing.rs


def measure_height(m):
    """Top of the worn skull above the base top (the tails excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/huli_jing.py",
#  "items": [
#   {"id": "detail:huli_jing", "name": "Huli jing", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["tomb"],
#     "features": ["big dipper", "branching tails", "fox", "grave stele", "nine tails", "pointed ears", "skull"],
#     "gear": ["skull"],
#     "origin": ["chinese"],
#     "pose": ["standing on hind legs, skull on head, paws together, face to the sky"],
#     "race": ["huli jing"],
#     "role": ["shapeshifter"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
