"""Hydra, Large (on a 50 mm base), a squat, heavy reptile wading out of a marsh on four sprawling legs,
five serpentine necks rising from its shoulders and fanning out, each ending in a snapping dragon head:
the centre head high and roaring, two lunging low to either side, two craning back; the thick tail
drags behind through the reeds.

Body: the Giant Lizard's technique (`giant_lizard`): a seamless form swept along a Catmull-Rom spline
with a changing section, here short and barrel-bodied, with beaded scales in rows that follow the
body (`spinefur.spine_coords`), a low ridge of knobbed scutes down the spine and four short,
muscled, sprawling legs with five clawed toes. Necks: thick Bezier tubes from a heavy shoulder
collar, ringed with scale bands. Heads: the Young Dragon's (`young_dragon.head_ops` with its eye
details), built once in its own field in the kit's orientation, grown by 0.35 mm (final size) so the
teeth and frills stay printable at this scale, then posed as meshes (yawed, pitched, scaled 0.6) onto
each neck. The growth keeps the horn tips attached; the head keeps its largest component as a safeguard.

Detail pass (#746): the heads vary: jaw angles per head (roaring, snapping, hissing), three healed claw
scars cut across one cheek after the growth step so they stay crisp, and the fifth neck cut short in a
cauterised stump (a charred, puckered cap) with two small heads budding from it. Necks of varied
thickness with irregular scale bands and belly plates; a sagging belly; sealed pin-hole voids under the
hide filled (`_fill_voids`); a gentler FDM skin grain (the old one raised flakes over the soft flanks).

Base (earth): marsh mud with a still pool (a slumped mud bank round it, notched lily pads), reeds and cattails, a half-sunk shield and a skull.

Engraved HP 172 (SRD 5.1 Hydra).

Conventions: millimetres, Z up, the hydra faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hydra", "diam": 50.0, "size": "L", "height": 34.0, "color": (92, 112, 96)}
TAGS = {"category": "monster", "race": "hydra", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["bites"], "gear": ["sunken shield", "skull"], "armor": "none",
        "features": ["five heads", "serpentine necks", "beaded scales", "claws", "tail", "marsh base"],
        "pose": "wading forward, heads fanned out"}
INFO = {}


def build():
    return rustmodel.build("hydra", INFO)  # dnd-models/src/models/hydra.rs


def measure_height(m):
    """Top of the back above the base top (necks and heads excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hydra.py",
#  "items": [
#   {"id": "detail:hydra", "name": "Hydra", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/hydra.jpg", "hp": 172, "armor_class": 15, "challenge": 8.0, "stat_block": "Hydra (SRD 5.1)", "engraved": "HP 172",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["caves", "plane-of-water", "swamp", "water"],
#     "features": ["beaded scales", "claws", "five heads", "marsh base", "serpentine necks", "tail"],
#     "gear": ["skull", "sunken shield"],
#     "origin": ["greek", "roman"],
#     "pose": ["wading forward, heads fanned out"],
#     "race": ["hydra"],
#     "role": ["brute"],
#     "weapons": ["bites"]}}
#  ]}
# ///
