"""Dwarf: stout and broad (23 mm to the crown): short legs and arms, a long torso, wide shoulders, a deep
chest and a big head. The naturalistic head given dwarven features (a broad fleshy nose, a heavy brow,
deep-set eyes, broad cheeks, bushy strand-drawn brows and a line of concentration); a full beard over the
cheeks and jaw with a parted, drooping moustache and strand grooves, flowing down the chest into two
ring-bound three-strand plaits (casters and musicians, whose hands work in front of the chest, wear it
shorter and forked); short strand-clump hair when the head is bare."""
from heroes.core import RaceKit


class Dwarf(RaceKit):
    KEY = "dwarf"
    NAME = "Dwarf"
    RUST = True  # dnd-models/src/heroes/races/dwarf.rs
    TAGS = {"race": "dwarf", "creature_type": "humanoid", "features": ["beard", "braids", "stout"]}
    COLOR = (140, 130, 120)


KIT = Dwarf()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/dwarf.py", "race": {"key": "dwarf", "name": "Dwarf"}}
# ///
