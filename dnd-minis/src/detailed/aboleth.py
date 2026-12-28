"""Aboleth, Large, 50 mm base: an ancient, eel-bodied aberration heaving itself up out of a flooded ruin,
its blunt head reared high with a vertical row of three great eyes, four long tentacles lashing
forward and coiling on the stones, a ridged dorsal fin down its back and a finned tail curling through
the water behind it, slime streaming off it.

Body: a single tapering spine curve (cubic) laid as overlapping cones, thick at the reared head and
shoulders, pinched at the neck, tapering to the tail; lateral line grooves down both flanks and
transverse belly plates. Head: blunt, wide and fish-like, with a flat front, heavy brow ridges and a gill
collar fold at the neck; the three eyes in sockets with heavy lids stacked up the front of the head, a
wide, drooping mouth fringed with uneven, curling tendrils, gill slits behind. Fins (`_fin`): rays with
a membrane of even thickness between them that stops short of the tips, so the edges are scalloped:
two pectoral fans, a dorsal fin of spined rays down the back, and a forked tail fluke. Tentacles: four
tapering tubes from behind the head, two planted on the floor for support, two raised and curling
differently, ending in flattened sucker paddles, each with sucker bumps along the underside. Slime:
drips under the jaw. Skin: low, smooth noise with furrows.

Base (flagstone): a flooded ruin: a pooled water surface with ripples spreading from the body and rings
round the planted tentacles, broken column drums cushioned with moss, rubble, and slime trails leading
away from the pool.

Engraved HP 135 (SRD 5.1 Aboleth).

Conventions: millimetres, Z up, the aboleth faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Aboleth", "diam": 50.0, "size": "L", "height": 50.0, "color": (96, 120, 110)}
TAGS = {"category": "monster", "race": "aboleth", "creature_type": "aberration", "role": "mastermind",
        "weapons": ["tentacles", "tail"], "gear": [], "armor": "none",
        "features": ["three eyes", "tentacles", "eel body", "fins", "slime", "gills"], "pose": "reared from a pool, tentacles lashing"}
INFO = {}


def build():
    return rustmodel.build("aboleth", INFO)  # dnd-models/src/models/aboleth.rs


def measure_height(m):
    """Top of the reared head above the base top (raised tentacles excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/aboleth.py",
#  "items": [
#   {"id": "detail:aboleth", "name": "Aboleth", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 135, "armor_class": 17, "challenge": 10.0, "stat_block": "Aboleth (SRD 5.1)", "engraved": "HP 135",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["acid", "bludgeoning", "psychic"],
#     "environment": ["caves", "plane-of-water", "sewer", "underdark", "water"],
#     "features": ["eel body", "fins", "gills", "slime", "tentacles", "three eyes"],
#     "pose": ["reared from a pool, tentacles lashing"],
#     "race": ["aboleth"],
#     "role": ["mastermind"],
#     "weapons": ["tail", "tentacles"]}}
#  ]}
# ///
