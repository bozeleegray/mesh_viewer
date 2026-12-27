"""Gem Cutter (#1700), Small gnome on a 25 mm base, a new NPC: the stone of a lifetime, held up to the light.

A master cutter has climbed on a crate, up on the toes of one boot, and turns a big cut stone on his fingertips under
the loupe strapped over his left eye. The other eye is screwed shut and the mustache is on end. In his right hand the
tweezers still hold the chip that came off it. Behind his back a jackdaw helps itself from the tray.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no gem cutter.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gem Cutter", "diam": 25.0, "size": "S", "height": 20.3, "color": (150, 112, 84)}
TAGS = {"category": "npc", "race": "gnome", "creature_type": "humanoid", "role": "gem cutter", "armor": "none",
        "weapons": ["none"], "gear": ["cut stone", "loupe", "tweezers", "cutting wheel", "casket", "gem tray"],
        "features": ["wild eyebrows", "curled mustache", "pointed ears", "waistcoat with six pockets", "watch chain",
                     "thieving jackdaw", "rough crystals"],
        "pose": "on tiptoe on a crate, holding a big cut stone up under his loupe"}


def build():
    return rustmodel.build("gem_cutter")  # dnd-models/src/models/gem_cutter.rs
