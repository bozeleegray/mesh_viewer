"""Fire Genasi: born of the Elemental Plane of Fire: human proportions, sharp features, hair of living flame
(twisting tongues rising from the scalp, tallest at the crown) and fine ember cracks over the skin of the
head."""
from heroes.core import RaceKit


class FireGenasi(RaceKit):
    KEY = "fire_genasi"
    NAME = "Fire Genasi"
    RUST = True  # dnd-models/src/heroes/races/fire_genasi.rs
    TAGS = {"race": "fire genasi", "creature_type": "humanoid", "features": ["flame hair", "ember skin", "elemental"]}
    COLOR = (150, 126, 110)


KIT = FireGenasi()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/fire_genasi.py", "race": {"key": "fire_genasi", "name": "Fire Genasi"}}
# ///
