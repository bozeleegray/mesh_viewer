"""Thri-kreen: insectoid nomads: a mantis-like head (a triangular chitin head, large faceted compound eyes,
mandibles closing over the mouth, two long segmented antennae swept back), chitin plates on the bare limbs,
and a second pair of arms below the first, folded at the waist with clawed three-fingered hands."""
from heroes.core import RaceKit


class ThriKreen(RaceKit):
    KEY = "thri_kreen"
    NAME = "Thri-kreen"
    RUST = True  # dnd-models/src/heroes/races/thri_kreen.rs
    TAGS = {"race": "thri-kreen", "creature_type": "monstrosity", "features": ["four arms", "compound eyes", "mandibles", "antennae", "chitin"]}
    COLOR = (132, 136, 118)


KIT = ThriKreen()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/thri_kreen.py", "race": {"key": "thri_kreen", "name": "Thri-kreen"}}
# ///
