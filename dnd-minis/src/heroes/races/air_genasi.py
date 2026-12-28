"""Air Genasi: born of the Elemental Plane of Air: slender human proportions, the naturalistic head with
fine features, and hair of streaming wind: long locks swept up and back as if in a gale, curling into
cloud-like swirls at their ends."""
from heroes.core import RaceKit


class AirGenasi(RaceKit):
    KEY = "air_genasi"
    NAME = "Air Genasi"
    RUST = True  # dnd-models/src/heroes/races/air_genasi.rs
    TAGS = {"race": "air genasi", "creature_type": "humanoid", "features": ["wind hair", "elemental"]}
    COLOR = (140, 142, 148)


KIT = AirGenasi()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/air_genasi.py", "race": {"key": "air_genasi", "name": "Air Genasi"}}
# ///
