"""Jawbreaker Beetle, Large, 50 mm base: a rhinoceros beetle under a wing case of boiled sugar, laid down coat upon coat
for a hundred years. A goblin wanted to know what is at the center. Its pickaxe bent, its chisel went blunt, its hammer
broke, so now it lies on top and licks its way in, eyes crossed on its own tongue, the snapped haft still in its fist.
The beetle is chewing up the hammer's head and paws the air with one foreleg.

Detail pass, sculpted from scratch (thorax and head were plain balls, the legs smooth sticks, the crater a dent):
- the crater steps down through five coats of sugar, with cracks running out of it, syrup over its lower rim and three
  star-shaped dents where the hammer struck; specks of color in the outer coat, a turned-up margin
- a beetle's anatomy: neck shield with rims, pits and horns; forked horn, eyes half divided by a ridge, palps, antennae
  with a fan of three leaves, toothed jaws; shins with spines and spurs, feet of beads with two claws
- the goblin: long furrowed tongue, a few teeth left, ear rings, ribs and backbone, ragged tunic, a patched sack with a
  candy cane

Base: piped frosting with sprinkles, splinters of the case with the coats showing, the bent pickaxe, the chisel. Original
design. Stand-in stat block: Ankheg.

FDM: fewer and thicker fingers, thicker claws, teeth and rags; no pits, facets or stitches.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jawbreaker Beetle", "diam": 50.0, "size": "L", "height": 30.0, "color": (112, 156, 188)}
TAGS = {"category": "monster", "race": "jawbreaker beetle", "creature_type": "beast", "role": "armored brute",
        "weapons": ["mandibles", "horn"], "gear": ["broken hammer", "bent pickaxe", "chisel", "shell shards"], "armor": "none",
        "features": ["layered sugar shell", "crater", "horn", "six legs", "goblin rider"],
        "pose": "chewing up a hammer while a goblin licks its shell"}


def build():
    return rustmodel.build("candy_jawbreaker_beetle")  # dnd-models/src/models/candy_jawbreaker_beetle.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_jawbreaker_beetle.py",
#  "items": [
#   {"id": "detail:candy_jawbreaker_beetle", "name": "Jawbreaker Beetle", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "hp": 39, "armor_class": 14, "challenge": 2.0, "stat_block": "Ankheg (SRD 5.1)", "engraved": "HP 39 (Ankheg)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["acid", "slashing"],
#     "environment": ["caves", "feywild", "hills"],
#     "features": ["crater", "goblin rider", "horn", "layered sugar shell", "six legs"],
#     "gear": ["bent pickaxe", "broken hammer", "chisel", "shell shards"],
#     "pose": ["chewing up a hammer while a goblin licks its shell"],
#     "race": ["jawbreaker beetle"],
#     "role": ["armored brute"],
#     "theme": ["candy"],
#     "weapons": ["horn", "mandibles"]}}
#  ]}
# ///
