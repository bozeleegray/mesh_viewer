"""Efreeti, Large, 50 mm base: a towering genie of elemental fire, its muscled torso rising from a
roaring column of flame that licks down to a floor of cracked obsidian, the right fist raising a great
scimitar, the left palm cupping a ball of fire.

Body on the human kit (the Djinni's frame). Below the waist: a billowing, noise-displaced funnel of fire covered
in flame tongues (`flameskull.lick`) swirling up it and racing over the floor, smoke at its foot. Head: a cruel
bearded face (scowling brows, glowing orbs in deep sockets, a sneer baring fangs, a braided beard point), heavy
ridged horns hooking up at the tips, a bald crown with a crest of flames. Brass: three-ridged armlets with a boss
and stone, rimmed cuffs, a chain belt and a sun medallion on a chain. A swirling fireball over the left palm; a
broad curved scimitar.

Base: clusters of faceted obsidian shards, cracked obsidian slabs with lava seams, brass coins spilled from a
toppled brazier.

Engraved HP 200 (SRD 5.1 Efreeti).

Conventions: millimetres, Z up, the efreeti faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Efreeti", "diam": 50.0, "size": "L", "height": 50.0, "color": (190, 84, 52)}
TAGS = {"category": "monster", "race": "efreeti", "creature_type": "elemental", "role": "noble",
        "weapons": ["scimitar", "fireball"], "gear": ["scimitar", "arm bands", "chain belt", "coins", "brazier"],
        "armor": "none", "features": ["fire tail", "horns", "beard", "flame crest", "fangs"], "pose": "scimitar raised, fireball in hand"}
INFO = {}


def build():
    return rustmodel.build("efreeti", INFO)  # dnd-models/src/models/efreeti.rs


def measure_height(m):
    """Crown of the head above the base top (horns, flame crest and scimitar excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/efreeti.py",
#  "items": [
#   {"id": "detail:efreeti", "name": "Efreeti", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/efreeti.jpg", "hp": 200, "armor_class": 17, "challenge": 11.0, "stat_block": "Efreeti (SRD 5.1)", "engraved": "HP 200",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire", "slashing"],
#     "environment": ["desert", "mountain", "plane-of-fire"],
#     "features": ["beard", "fangs", "fire tail", "flame crest", "horns"],
#     "gear": ["arm bands", "brazier", "chain belt", "coins", "scimitar"],
#     "immunity": ["fire"],
#     "pose": ["scimitar raised, fireball in hand"],
#     "race": ["efreeti"],
#     "role": ["noble"],
#     "weapons": ["fireball", "scimitar"]}}
#  ]}
# ///
