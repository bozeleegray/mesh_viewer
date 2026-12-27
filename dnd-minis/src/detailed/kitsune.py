"""Kitsune, Small, 25 mm base: the nine-tailed fox spirit of Japanese folklore sitting on a shrine
rock, chest out, its head turned with a sly half-open mouth, one fore paw laid on its star ball
(hoshi no tama), and its nine tails fanned behind it in two ranks, the tips curling like flames.

The fox is sculpted for this figure: folded haunches with the long hind paws forward, a deep chest
with a bib of pointed locks, straight slender forelegs, a long fine muzzle under slanted eyes, cheek
ruffs, tall cupped ears and a raised jewel mark on the brow. Fur is grooved along the body, the legs
and each tail; the grooves stop short of every tail's smooth pale tip. FDM keeps the tails smooth, closes the
mouth and blinds the lantern windows.

Base (earth): the shrine rock; a stone lantern (toro) with foxfire burning in its fire box; the skull a
fox sets on its head to take human shape, with the leaf it uses for the same trick; wisps of kitsune-bi
and pebbles.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kitsune", "diam": 25.0, "size": "S", "height": 22.0, "color": (210, 150, 84)}
TAGS = {"category": "monster", "race": "kitsune", "creature_type": "fey", "role": "trickster",
        "weapons": ["bite", "foxfire"], "gear": ["star ball"], "armor": "none",
        "features": ["nine tails", "pointed ears", "foxfire", "open jaws", "claws"],
        "pose": "sitting, paw on the star ball, tails fanned"}
INFO = {}


def build():
    return rustmodel.build("kitsune", INFO)  # dnd-models/src/models/kitsune.rs


def measure_height(m):
    """Top of the skull above the base top (ears and tails excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kitsune.py",
#  "items": [
#   {"id": "detail:kitsune", "name": "Kitsune", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 22.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "temple"],
#     "features": ["claws", "foxfire", "nine tails", "open jaws", "pointed ears"],
#     "gear": ["star ball"],
#     "origin": ["japanese"],
#     "pose": ["sitting, paw on the star ball, tails fanned"],
#     "race": ["kitsune"],
#     "role": ["trickster"],
#     "weapons": ["bite", "foxfire"]}}
#  ]}
# ///
