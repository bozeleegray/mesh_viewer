"""Simic Hybrid: humans altered with animal traits by the Simic Combine: a ridged carapace grown over the
shoulders and the back of the skull, a fin crest from the brow over the crown, gill slits on the neck and
thin manta-like gliding flaps along the forearms."""
from heroes.core import RaceKit


class SimicHybrid(RaceKit):
    KEY = "simic_hybrid"
    NAME = "Simic Hybrid"
    RUST = True  # dnd-models/src/heroes/races/simic_hybrid.rs
    TAGS = {"race": "simic hybrid", "creature_type": "humanoid", "features": ["carapace", "fin crest", "gills", "gliding flaps"]}
    COLOR = (128, 136, 132)


KIT = SimicHybrid()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/simic_hybrid.py", "race": {"key": "simic_hybrid", "name": "Simic Hybrid"}}
# ///
