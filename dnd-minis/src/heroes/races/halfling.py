"""Halfling: Small (20 mm to the crown), a big head, slightly short limbs. The naturalistic head given
halfling features: soft round cheeks, a rounded nose tip, leaf-pointed ear tips and a sly half-smile with a
crease and a dimple; a mop of short curls with tight ringlets at the brow and temples. Big bare feet with
hairy tufts on top (worn bare whatever the class)."""
from heroes.core import RaceKit


class Halfling(RaceKit):
    KEY = "halfling"
    NAME = "Halfling"
    RUST = True  # dnd-models/src/heroes/races/halfling.rs
    BODY = {"size": "S"}
    TAGS = {"race": "halfling", "creature_type": "humanoid", "features": ["curly hair", "bare feet", "hairy feet"]}
    COLOR = (140, 130, 116)


KIT = Halfling()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/halfling.py", "race": {"key": "halfling", "name": "Halfling"}}
# ///
