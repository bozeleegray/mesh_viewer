"""Boggart: the small, squat goblinfolk of Lorwyn-Shadowmoor: Small and stocky (16 mm to the crown), short
bowed legs and big bare feet, a wide goblin head with heavy brows and big ears, one torn and one drooping;
they go barefoot."""
from heroes.core import RaceKit


class Boggart(RaceKit):
    KEY = "boggart"
    NAME = "Boggart"
    RUST = True  # dnd-models/src/heroes/races/boggart.rs
    BODY = {"size": "S"}
    TAGS = {"race": "boggart", "creature_type": "humanoid", "features": ["big ears", "torn ear", "bare feet", "squat"]}
    COLOR = (130, 128, 112)


KIT = Boggart()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/boggart.py", "race": {"key": "boggart", "name": "Boggart"}}
# ///
