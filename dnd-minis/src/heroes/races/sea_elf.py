"""Sea Elf: an elf of the deep water. Slender elven build and fine features; in place of leaf ears, finned
ears (a fan of four spines webbed between them, swept back); three gill slits down each side of the neck;
long hair swept back in heavy wet locks; webbing between the fingers of a gripping hand."""
from heroes.core import RaceKit


class SeaElf(RaceKit):
    KEY = "sea_elf"
    NAME = "Sea Elf"
    RUST = True  # dnd-models/src/heroes/races/sea_elf.rs
    TAGS = {"race": "sea elf", "creature_type": "humanoid", "features": ["finned ears", "gills", "webbed hands"]}
    COLOR = (128, 140, 140)


KIT = SeaElf()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/sea_elf.py", "race": {"key": "sea_elf", "name": "Sea Elf"}}
# ///
