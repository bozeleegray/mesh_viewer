"""Rimekin: the ice-cold kin of Lorwyn's flamekin: gaunt and frost-bitten, a hollow-cheeked face of cracked
ice, a crown of jagged ice crystals rising from the scalp, frost crystals on the shoulders and short icicles
hanging from the brow and jaw."""
from heroes.core import RaceKit


class Rimekin(RaceKit):
    KEY = "rimekin"
    NAME = "Rimekin"
    RUST = True  # dnd-models/src/heroes/races/rimekin.rs
    TAGS = {"race": "rimekin", "creature_type": "humanoid", "features": ["ice crown", "icicles", "frost skin", "elemental"]}
    COLOR = (136, 142, 150)


KIT = Rimekin()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/rimekin.py", "race": {"key": "rimekin", "name": "Rimekin"}}
# ///
