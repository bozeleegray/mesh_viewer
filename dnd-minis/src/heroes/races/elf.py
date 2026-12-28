"""Elf: slender and tall (32 mm to the crown), a slightly smaller head; the naturalistic head given the elf
wizard's fine features (high cheekbones over soft hollows, a narrow pointed chin, a slim straight nose
bridge, finely arched brows) and long leaf-shaped ears swept up and back, with an inner fold. Long
strand-clump hair falling to the nape when the head is bare, shorter under a hat, none under a helm or
hood; the ears poke out through a hood that has ear openings and fold away under the others."""
from heroes.core import RaceKit


class Elf(RaceKit):
    KEY = "elf"
    NAME = "Elf"
    RUST = True  # dnd-models/src/heroes/races/elf.rs
    TAGS = {"race": "elf", "creature_type": "humanoid", "features": ["pointed ears"]}
    COLOR = (140, 138, 128)


KIT = Elf()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/elf.py", "race": {"key": "elf", "name": "Elf"}}
# ///
