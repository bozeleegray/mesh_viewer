"""What the build programs need to know of a race and a class. The figures themselves are modeled in Rust
(`dnd-models/src/heroes/`), which also has the stances, outfits and proportions."""
from detailkit.bases import base_dims


class RaceKit:
    """Data of a race. Race modules subclass this."""
    KEY = "race"
    NAME = "Race"
    RUST = False         # True: its parts are in dnd-models/src/heroes/races/
    BODY = {}            # "size" ("M" if missing) and "diam", the diameter of the base in mm (25)
    TAGS = {"race": "race", "creature_type": "humanoid", "features": []}


class ClassKit:
    """Data of a class. Class modules subclass this."""
    KEY = "class"
    NAME = "Class"
    RUST = False         # True: its parts are in dnd-models/src/heroes/classes/
    TAGS = {"role": "class", "weapons": [], "gear": [], "armor": "none", "features": [], "pose": "standing"}


class Hero:
    """One race in the outfit of one class: size, base and the numbers of the finished figure."""

    def __init__(self, race, cls):
        self.race, self.cls = race, cls
        self.size = race.BODY.get("size", "M")
        self.D = float(race.BODY.get("diam", 25.0))  # diameter of the base (mm)
        self.H = base_dims(self.D)[1]
        self.info = {}  # from the model: "crown", height of the head above the base (mm)
