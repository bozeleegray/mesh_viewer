"""Fighter: sword and board in an alert guard (port of the Human Fighter detail pass, #20, onto any race).

Turned a little behind a round shield held forward on the left forearm, an arming sword raised upright
beside the right shoulder, weight sunk on the back foot. A mail hauberk (ring relief on the sleeves and the
skirt) over a padded gambeson, a sleeveless surcoat with a raised cross and a split skirt, plate pauldrons
(a cap cut square and four overlapping riveted lames over the top and outside of the arm), poleyns,
gauntlets with flared cuffs and lames over the backs of the hands, a sword belt with a buckle, a pouch and
the empty scabbard (locket and chape). A cloak hangs from a yoke over the shoulders with a rolled collar,
folds fanning from it and a heavy hem. Headgear: a mail coif under a riveted, gently peaked nasal helm,
fitted to the race's cranium. The planked round shield has a nailed iron rim, two notches, a riveted boss
and an arrow caught in it; a spent arrow lies snapped on the flagstones.
Races that cannot wear a cloak (wings, shell) or a helm (horns, crests) drop them.
"""
from heroes.core import ClassKit


class Fighter(ClassKit):
    KEY = "fighter"
    NAME = "Fighter"
    RUST = True  # dnd-models/src/heroes/classes/fighter.rs
    TAGS = {"role": "fighter", "weapons": ["arming sword"], "gear": ["round shield", "pouch", "arrows"],
            "armor": "mixed", "features": ["mail hauberk", "surcoat", "pauldrons", "cloak", "boots"],
            "pose": "guard stance"}


KIT = Fighter()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/fighter.py", "class": {"key": "fighter", "name": "Fighter"}}
# ///
