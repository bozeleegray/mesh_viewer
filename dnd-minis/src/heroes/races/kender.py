"""Kender: Small, wiry folk of Krynn (21 mm to the crown) with a youthful face, slightly pointed ears and a
long topknot: the hair drawn up through a band on the crown and falling down the back as a tail."""
from heroes.core import RaceKit


class Kender(RaceKit):
    KEY = "kender"
    NAME = "Kender"
    RUST = True  # dnd-models/src/heroes/races/kender.rs
    BODY = {"size": "S"}
    TAGS = {"race": "kender", "creature_type": "humanoid", "features": ["topknot", "pointed ears"]}
    COLOR = (142, 132, 122)


KIT = Kender()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/kender.py", "race": {"key": "kender", "name": "Kender"}}
# ///
