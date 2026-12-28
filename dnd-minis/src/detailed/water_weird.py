"""Water Weird, Large, 50 mm base: a serpent of living water rearing out of a sacred stone fountain, its
body a twisting column of rippling water that rises from the brimming basin, its head a blunt, eyeless
serpent's head of water with a gaping maw, spray fins streaming off its back, a second coil arching out
of the water, droplets and splashes flying from it.

Body: a single S-curved spine (cubic) laid as a tube of varied thickness (a swell low down, a pinch,
then the neck) from the water surface up to the head, wound with two spiralling current lines and
rolled with curling wave crests, and a ridge of spray fins down its back, each a wave crest breaking
forward over itself and flinging a droplet. A second, arching coil with its own current line dives back
into the pool. Head: a blunt serpent's head with a wide, gaping maw, hollow eye-dimples, water sluicing
back along it, a curling spray crest, and water streaming off the jaw in strands with drops gathering at
their ends. Splashes: crown splashes round where the body breaks the surface (a flaring wall of water,
its points flinging droplets) inside a ripple ring.

Base (flagstone): a temple floor with an octagonal stone fountain basin (a rim with carved panels, each
with a wave scroll and breaking-wave lines; chips knocked out of its top), its water surface level with
the rim. An overflow sheet with rolled edges spills over one side, down the wall, into a puddle. The
fountain's spout is a snapped-off stub of column jutting from the water, with a fallen chunk beside it.

Engraved HP 58 (SRD 5.1 Water Weird).

Conventions: millimetres, Z up, the weird faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Water Weird", "diam": 50.0, "size": "L", "height": 50.0, "color": (120, 170, 196)}
TAGS = {"category": "monster", "race": "water weird", "creature_type": "elemental", "role": "guardian",
        "weapons": ["constrict"], "gear": ["fountain"], "armor": "none",
        "features": ["water body", "serpent form", "spray fins", "fountain"], "pose": "rearing from a fountain"}
INFO = {}


def build():
    return rustmodel.build("water_weird", INFO)  # dnd-models/src/models/water_weird.rs


def measure_height(m):
    """Top of the reared head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/water_weird.py",
#  "items": [
#   {"id": "detail:water_weird", "name": "Water Weird", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 58, "armor_class": 13, "challenge": 3.0, "stat_block": "Water Weird (Monster Manual 2014)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["temple", "water"],
#     "features": ["fountain", "serpent form", "spray fins", "water body"],
#     "gear": ["fountain"],
#     "immunity": ["poison"],
#     "pose": ["rearing from a fountain"],
#     "race": ["water weird"],
#     "resistance": ["bludgeoning", "fire", "piercing", "slashing"],
#     "role": ["guardian"],
#     "weapons": ["constrict"]}}
#  ]}
# ///
