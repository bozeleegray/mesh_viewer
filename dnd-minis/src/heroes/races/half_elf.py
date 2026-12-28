"""Half-Elf (with the Khoravar of Eberron): human proportions and the naturalistic head with softened elven
traits: straight brows, defined cheekbones, a narrower chin and short pointed ears whose tops extend up and
back; medium strand-clump hair over the brow."""
from heroes.core import RaceKit


class HalfElf(RaceKit):
    KEY = "half_elf"
    NAME = "Half-Elf"
    RUST = True  # dnd-models/src/heroes/races/half_elf.rs
    TAGS = {"race": "half-elf", "creature_type": "humanoid", "features": ["pointed ears"]}
    COLOR = (142, 136, 128)


KIT = HalfElf()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/half_elf.py", "race": {"key": "half_elf", "name": "Half-Elf"}}
# ///
