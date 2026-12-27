"""Dobhar-chú, Large, 50 mm base: the "water hound" of Irish folklore, a huge otter-like beast of the
loughs, larger and fiercer than any otter, said to be the king of otters. In the best-known tale it
seized a woman who had gone down to wash at the shore of Glenade Lough in Co. Leitrim, and its mate rose
whistling out of the water after her husband. Here it heaves itself out of the lough onto a shore rock,
forepaws planted, head raised and jaws open, with the woman's washing left behind on the stones.

Body: one seamless form swept along a Catmull-Rom spline with a changing section (the Giant Weasel's
method, `giant_weasel.catmull`), at hound size and otter proportions: a broad, flat skull with small ears
set low, a blunt muzzle with whisker pads, a neck as thick as the head, a long, heavy body and a thick,
tapering rudder of a tail, flattened top to bottom. The coat is short, sleek and wet (`canine.fur_pass`),
lying back along the body.

Built here:
- Head: beady eyes with a highlight bump, small round ears, a nose pad, whisker pads with whiskers (resin),
  the jaws open on canines.
- Forelegs: short and thick, the forepaws planted on the rock, webbed between the toes, with claws.
  The hindquarters are under water; only the haunches break the surface.
- Base (rocky): the lough over the back of the base, with ripple rings where the body and tail break the
  surface and a clump of reeds; a shingle shore in front with the shore rock, and the washing left on a
  flat stone: a folded linen cloth and a wooden washing beetle (bat).

FDM: no whiskers, thicker reed blades, the cloth folds and the beetle handle thicker.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Dobhar-chu", "diam": 50.0, "size": "L", "height": 22.0, "color": (78, 62, 46)}
TAGS = {"category": "monster", "race": "dobhar-chu", "creature_type": "monstrosity", "role": "lake hunter",
        "weapons": ["bite", "claws"], "gear": ["washing beetle", "linen"], "armor": "none",
        "features": ["giant otter", "sleek wet fur", "whiskers", "webbed paws", "rudder tail", "fangs", "lough", "reeds"],
        "pose": "climbing out of the water onto a rock, head raised, jaws open"}
INFO = {}


def build():
    return rustmodel.build("dobhar_chu", INFO)  # dnd-models/src/models/dobhar_chu.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dobhar_chu.py",
#  "items": [
#   {"id": "detail:dobhar_chu", "name": "Dobhar-chu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/dobhar_chu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["hills", "water"],
#     "features": ["fangs", "giant otter", "lough", "reeds", "rudder tail", "sleek wet fur", "webbed paws", "whiskers"],
#     "gear": ["linen", "washing beetle"],
#     "origin": ["irish"],
#     "pose": ["climbing out of the water onto a rock, head raised, jaws open"],
#     "race": ["dobhar-chu"],
#     "role": ["lake hunter"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
