"""Gnome: Small (19 mm to the crown) with a very big head. The naturalistic head given gnomish features: a
big round nose with nostril wings, round rosy cheeks, raised arched brows, laugh lines at the eyes, a wide
upturned smile and small pointed ears; a short rounded beard with a curled, upturned moustache (some
characters are clean-shaven); short tousled hair when the head is bare."""
from heroes.core import RaceKit


class Gnome(RaceKit):
    KEY = "gnome"
    NAME = "Gnome"
    RUST = True  # dnd-models/src/heroes/races/gnome.rs
    BODY = {"size": "S"}
    TAGS = {"race": "gnome", "creature_type": "humanoid", "features": ["big nose", "pointed ears"]}
    COLOR = (146, 130, 120)


KIT = Gnome()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/gnome.py", "race": {"key": "gnome", "name": "Gnome"}}
# ///
