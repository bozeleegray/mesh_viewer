"""Deep Gnome (svirfneblin): Small and wiry, a big hairless head with a craggy, stone-like skin, a large
hooked nose, deep-set eyes under a heavy brow, broad pointed ears swept back and a sharp chin."""
from heroes.core import RaceKit


class DeepGnome(RaceKit):
    KEY = "deep_gnome"
    NAME = "Deep Gnome"
    RUST = True  # dnd-models/src/heroes/races/deep_gnome.rs
    BODY = {"size": "S"}
    TAGS = {"race": "deep gnome", "creature_type": "humanoid", "features": ["bald", "big nose", "pointed ears", "stony skin"]}
    COLOR = (128, 126, 122)


KIT = DeepGnome()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/deep_gnome.py", "race": {"key": "deep_gnome", "name": "Deep Gnome"}}
# ///
