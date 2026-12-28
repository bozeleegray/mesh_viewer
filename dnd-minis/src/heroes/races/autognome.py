"""Autognome: a mechanical gnome: Small (17 mm to the crown) with a big round metal head (riveted seams, two
round glass eyes in rimmed sockets, a grille mouth, a dome cap with a small exhaust stack and a tuning
key), riveted plates over the joints, and a winding key on the back."""
from heroes.core import RaceKit


class Autognome(RaceKit):
    KEY = "autognome"
    NAME = "Autognome"
    RUST = True  # dnd-models/src/heroes/races/autognome.rs
    BODY = {"size": "S"}
    TAGS = {"race": "autognome", "creature_type": "construct", "features": ["construct", "rivets", "glass eyes", "winding key"]}
    COLOR = (132, 128, 122)


KIT = Autognome()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/autognome.py", "race": {"key": "autognome", "name": "Autognome"}}
# ///
