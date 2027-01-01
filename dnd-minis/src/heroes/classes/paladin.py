"""Paladin: knight in full plate standing square in salute, a longsword held upright before the face, a heater
shield with a cross pattee on the left forearm (port of the Dragonborn Paladin detail pass, #27, onto any
race; the race supplies the head, and tails, scales and claws where it has them).

Armour: a breastplate grown over the torso with a medial ridge, a rolled trim at the waist and an engraved
line above it; a two-lame gorget; pauldrons of a square-cut cap with a rolled rim and four flaring, riveted
lames over the top and outside of the arm; vambraces with rolled cuffs and rounded elbow cops; cuisses over
the front and outside of the thighs with rolled lower edges, winged poleyns, closed greaves with rolled
lower edges and four overlapping sabaton lames on each foot. A belt with a buckle; a tabard hanging front
and back from the belt to below the knees in deep folds, a raised diamond badge on the front panel; a cloak
with irregular folds deepening toward a rolled hem, a yoke sloping up to a rolled collar, a round clasp on
each shoulder. Longsword: bevelled blade with a fuller, ricasso, cross-guard with swept wing tips, a raised
langet, wrapped grip and wheel pommel. Shield: a flat-topped heater with a rolled rim and a raised cross
pattee with a sunken boss. The head is bare to show the race. Flagstone base.
"""
from heroes.core import ClassKit


class Paladin(ClassKit):
    KEY = "paladin"
    NAME = "Paladin"
    RUST = True  # dnd-models/src/heroes/classes/paladin.rs
    TAGS = {"role": "paladin", "weapons": ["longsword"], "gear": ["heater shield", "tabard", "belt"], "armor": "plate",
            "features": ["cloak", "pauldrons", "gorget", "breastplate", "greaves", "sabatons"], "pose": "saluting"}


KIT = Paladin()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/paladin.py", "class": {"key": "paladin", "name": "Paladin"}}
# ///
