"""Flumph, Small, 25 mm base: a gentle, floating aberration of the Underdark, a pale saucer of flesh some 0.6 m
(2 ft) across that drifts on jets of its own breath. This one has found a miner's lantern and lights the way with it,
hung from the hook of a raised tentacle, while another tentacle holds a little one close.

Body: a domed shell of two rings of rounded plates round the pursed mouth it draws breath through; a thin frill that ripples and droops; nozzles beneath (resin). Two eyes on folded stalks, each in a hood of skin that
leaves an almond open: ringed iris, drilled pupil. Twelve tapering tentacles: one with the lantern, one round the little
one, two wound round the pillar, eight in the drift with curled ends (suckers and spines on resin).

Base (rocky): the fluted flowstone pillar that carries the print, three smaller dripstones, gilled mushrooms, stones and
the pickaxe of whoever carried the lantern before.

No SRD stat block, so the base is engraved with the name only. Size and hover are from the stat block summary at
https://www.aidedd.org/monster/flumph; the shape (saucer, crown mouth, eyestalks, spiked tentacle tips) follows
the survey of editions at https://www.enworld.org/threads/monster-encyclopedia-flumph.662715/.

Conventions: millimetres, Z up, it looks toward -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Flumph", "diam": 25.0, "size": "S", "height": 23.5, "color": (206, 196, 176)}
TAGS = {"category": "monster", "race": "flumph", "creature_type": "aberration", "role": "wanderer",
        "weapons": ["tentacles"], "gear": ["lantern", "pickaxe"], "armor": "none",
        "features": ["saucer body", "eyestalks", "tentacles", "young", "cave base", "mushrooms"], "pose": "hovering"}
INFO = {}


def build():
    return rustmodel.build("flumph", INFO)  # dnd-models/src/models/flumph.rs


def measure_height(m):
    """Top of the higher eye above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flumph.py",
#  "items": [
#   {"id": "detail:flumph", "name": "Flumph", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.5, "preview": "dnd-minis/previews/detail/flumph.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave base", "eyestalks", "mushrooms", "saucer body", "tentacles", "young"],
#     "gear": ["lantern", "pickaxe"],
#     "pose": ["hovering"],
#     "race": ["flumph"],
#     "role": ["wanderer"],
#     "weapons": ["tentacles"]}}
#  ]}
# ///
