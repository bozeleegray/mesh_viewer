"""Githyanki: tall, slender and gaunt (5e: speckled skin in yellow, green or brown shades), a lean face with
pronounced cheekbones, a small flattened nose with slit nostrils, and pointed ears swept back whose rear
edge is serrated; hair drawn back into a knot at the crown.
Sources (#1320): dnd5e.wikidot.com/lineage:githyanki; greyhawkonline.com/greyhawkwiki/Gith_(race)."""
from heroes.core import RaceKit


class Githyanki(RaceKit):
    KEY = "githyanki"
    NAME = "Githyanki"
    RUST = True  # dnd-models/src/heroes/races/githyanki.rs
    TAGS = {"race": "githyanki", "creature_type": "humanoid", "features": ["serrated pointed ears", "flat nose", "gaunt"]}
    COLOR = (150, 146, 112)


KIT = Githyanki()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/githyanki.py", "race": {"key": "githyanki", "name": "Githyanki"}}
# ///
