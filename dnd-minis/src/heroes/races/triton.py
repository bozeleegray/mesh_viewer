"""Triton: guardians of the ocean depths: human proportions; finned ears (a fan of spines webbed between),
a low fin crest running from the brow back over the skull, gill slits on the neck, small fins on the
forearms, webbed hands; hair swept back in wet locks."""
from heroes.core import RaceKit


class Triton(RaceKit):
    KEY = "triton"
    NAME = "Triton"
    RUST = True  # dnd-models/src/heroes/races/triton.rs
    TAGS = {"race": "triton", "creature_type": "humanoid", "features": ["finned ears", "fin crest", "gills", "webbed hands"]}
    COLOR = (124, 138, 140)


KIT = Triton()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/triton.py", "race": {"key": "triton", "name": "Triton"}}
# ///
