"""Grung: small, poisonous frog-folk: Small (14 mm to the crown) with a big, wide, flat frog head (a broad
mouth line from cheek to cheek, bulging eyes high on the head with lids, nostril bumps, a throat pouch),
smooth skin with a few glands, long thin limbs, sticky toe pads on the fingers' backs, and long webbed frog
feet."""
from heroes.core import RaceKit


class Grung(RaceKit):
    KEY = "grung"
    NAME = "Grung"
    RUST = True  # dnd-models/src/heroes/races/grung.rs
    BODY = {"size": "S"}
    TAGS = {"race": "grung", "creature_type": "humanoid", "features": ["frog head", "bulging eyes", "webbed feet", "smooth skin"]}
    COLOR = (122, 138, 120)


KIT = Grung()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/grung.py", "race": {"key": "grung", "name": "Grung"}}
# ///
