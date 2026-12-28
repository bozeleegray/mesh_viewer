"""Kalashtar: humans joined to dream spirits; human proportions, a little taller and more slender, with fine,
symmetrical, serene features (calm brows, high smooth cheekbones), a shaved scalp with a long topknot
bound by two rings, and a small raised crystal set at the centre of the brow."""
from heroes.core import RaceKit


class Kalashtar(RaceKit):
    KEY = "kalashtar"
    NAME = "Kalashtar"
    RUST = True  # dnd-models/src/heroes/races/kalashtar.rs
    TAGS = {"race": "kalashtar", "creature_type": "humanoid", "features": ["topknot", "brow crystal"]}
    COLOR = (140, 134, 130)


KIT = Kalashtar()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/kalashtar.py", "race": {"key": "kalashtar", "name": "Kalashtar"}}
# ///
