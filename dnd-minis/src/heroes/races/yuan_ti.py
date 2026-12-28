"""Yuan-ti: serpent-blooded humanoids: human proportions and the naturalistic head with serpentine traits:
a smooth, hairless scalp covered in fine scales that also run down the cheeks, the jaw and the neck, narrow
slit-pupilled eyes under a hooded brow, a flat nose with slit nostrils, and a cobra-like hood of scales
flaring behind the neck."""
from heroes.core import RaceKit


class YuanTi(RaceKit):
    KEY = "yuan_ti"
    NAME = "Yuan-ti"
    RUST = True  # dnd-models/src/heroes/races/yuan_ti.rs
    TAGS = {"race": "yuan-ti", "creature_type": "humanoid", "features": ["scales", "slit pupils", "hood", "hairless"]}
    COLOR = (130, 134, 120)


KIT = YuanTi()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/yuan_ti.py", "race": {"key": "yuan_ti", "name": "Yuan-ti"}}
# ///
