"""Astral Elf: elves of the Astral Sea. Elven build and features; a faceted star-gem set in the brow; lines
of engraved starlight points (constellations) running from the temples down over the cheekbones; long hair
held back by a flat band."""
from heroes.core import RaceKit


class AstralElf(RaceKit):
    KEY = "astral_elf"
    NAME = "Astral Elf"
    RUST = True  # dnd-models/src/heroes/races/astral_elf.rs
    TAGS = {"race": "astral elf", "creature_type": "humanoid", "features": ["pointed ears", "star gem", "starlight markings"]}
    COLOR = (138, 136, 146)


KIT = AstralElf()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/astral_elf.py", "race": {"key": "astral_elf", "name": "Astral Elf"}}
# ///
