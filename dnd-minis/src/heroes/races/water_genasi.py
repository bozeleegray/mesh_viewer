"""Water Genasi: born of the Elemental Plane of Water: lithe human proportions, smooth skin with fine ripple
lines over the cheeks and brow, and hair of flowing water: heavy, wave-crested locks falling over the back
and shoulders, with droplets beading along them."""
from heroes.core import RaceKit


class WaterGenasi(RaceKit):
    KEY = "water_genasi"
    NAME = "Water Genasi"
    RUST = True  # dnd-models/src/heroes/races/water_genasi.rs
    TAGS = {"race": "water genasi", "creature_type": "humanoid", "features": ["water hair", "ripples", "elemental"]}
    COLOR = (124, 138, 146)


KIT = WaterGenasi()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/water_genasi.py", "race": {"key": "water_genasi", "name": "Water Genasi"}}
# ///
