"""Violet Fungus Necrohulk (#1055), Large plant on a 50 mm base: a colony of violet fungi that walks in a heap of rot.

A club of fused skulls is raised for a slam, the other arm knuckles over the cavern floor on root fingers. An adventurer
is grafted to its chest up to the waist, one arm free, screaming. It has no head, only one great cap.

No SRD stat block, so the base is engraved with the name only. The shape is this repository's own reading of the name
and of what the published entry says it does: rotting slams, and a victim held fast to its body.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Violet Fungus Necrohulk", "diam": 50.0, "size": "L", "height": 53.1, "color": (122, 84, 140)}
TAGS = {"category": "monster", "race": "violet fungus", "creature_type": "plant", "role": "brute", "armor": "none",
        "weapons": ["skull club", "root fist", "tendrils"], "gear": ["sword", "round shield", "torch"],
        "features": ["toadstool colony", "great cap for a head", "grafted adventurer", "beast ribcage", "ox skull",
                     "bracket fungi", "matted roots", "mycelium"],
        "pose": "stooped, a club of fused skulls raised for a slam, an adventurer screaming from its chest"}


def build():
    return rustmodel.build("violet_fungus_necrohulk")  # dnd-models/src/models/violet_fungus_necrohulk.rs
