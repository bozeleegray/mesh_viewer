"""Rogue: a thief creeping forward in a deep crouch, hips pitched forward, back hunched, head lifted to
watch the way ahead, left foot placed in front of the right, a dagger held reversed (blade back along the
forearm) in each knuckled fist (port of the Halfling Rogue detail pass, #24, onto any race).

A pulled-up hood whose front edge sits at the hairline (the whole face clear), with a rolled hem round the
opening, a short shoulder cape and a soft point drooping down the back. A fitted leather jerkin (a closure
ridge down the front, rows of stitching along the closure and the shoulder and side seams, a stand collar,
a short skirt split front and back with a beaded hem) over shirt sleeves with folds, shirt cuffs and laced
leather bracers; a belt with a buckle and three flap pouches; a bandolier of four leaf-bladed throwing
knives from the left shoulder to the right hip; trousers rolled at mid-shin over soft boots. A cloak of one
draped shell hangs from a yoke under the cape, open at the front and trailing behind, its folds deepening
toward a rolled hem; a round clasp and a cord at the throat. Forest-path base.
"""
from heroes.core import ClassKit


class Rogue(ClassKit):
    KEY = "rogue"
    NAME = "Rogue"
    RUST = True  # dnd-models/src/heroes/classes/rogue.rs
    TAGS = {"role": "rogue", "weapons": ["daggers", "throwing knives"], "gear": ["bandolier", "pouches", "bracers", "belt"],
            "armor": "leather", "features": ["hood", "cloak", "jerkin", "boots"], "pose": "crouching"}


KIT = Rogue()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/rogue.py", "class": {"key": "rogue", "name": "Rogue"}}
# ///
