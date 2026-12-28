"""Centaur: a humanoid torso, arms and head rising from the chest of a horse's body (the horse kit without
neck or head: barrel, deep chest, withers, hindquarters, muscled shoulders and haunches, jointed legs with
knees, hocks, fetlocks and hooves), a long hair tail falling from the dock; the human half has the
naturalistic head with a mane of long hair. Large, 50 mm base."""
from heroes.core import RaceKit


class Centaur(RaceKit):
    KEY = "centaur"
    NAME = "Centaur"
    RUST = True  # dnd-models/src/heroes/races/centaur.rs
    BODY = {"size": "L", "diam": 50.0}
    TAGS = {"race": "centaur", "creature_type": "fey", "features": ["horse body", "hooves", "tail", "long hair"]}
    COLOR = (146, 122, 100)


KIT = Centaur()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/centaur.py", "race": {"key": "centaur", "name": "Centaur"}}
# ///
