"""Locathah: fish-folk: a fish head (a broad, rounded skull flowing into the neck, a wide mouth with thick
lips, round lidless eyes on the sides, a dorsal fin from the crown down the back of the neck, fanned cheek
fins), fine scales over the head and neck, gill slits, webbed hands and bare webbed feet."""
from heroes.core import RaceKit


class Locathah(RaceKit):
    KEY = "locathah"
    NAME = "Locathah"
    RUST = True  # dnd-models/src/heroes/races/locathah.rs
    TAGS = {"race": "locathah", "creature_type": "humanoid", "features": ["fish head", "fins", "scales", "gills", "webbed hands"]}
    COLOR = (130, 138, 128)


KIT = Locathah()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/locathah.py", "race": {"key": "locathah", "name": "Locathah"}}
# ///
