"""Dhampir: living people with a vampiric curse: a gaunt, pale, sharp-featured face (hollow cheeks, high
cheekbones, a narrow pointed chin), two fangs showing below the upper lip, slightly pointed ears and long
swept-back hair with a widow's peak."""
from heroes.core import RaceKit


class Dhampir(RaceKit):
    KEY = "dhampir"
    NAME = "Dhampir"
    RUST = True  # dnd-models/src/heroes/races/dhampir.rs
    TAGS = {"race": "dhampir", "creature_type": "humanoid", "features": ["fangs", "pointed ears", "gaunt"]}
    COLOR = (138, 134, 140)


KIT = Dhampir()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/dhampir.py", "race": {"key": "dhampir", "name": "Dhampir"}}
# ///
