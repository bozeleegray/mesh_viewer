"""Ranger: hooded archer at the low ready, left foot leading, a recurve longbow held out in the left hand with
an arrow nocked and drawn halfway by the right hand at the chest, the head turned to its left, listening
(port of the Wood Elf Ranger detail pass, #29, onto any race; the race supplies the face).

Layered leather armour: a moulded chest piece with a stitched lower border, three overlapping lames round
the waist, two boiled-leather spaulders over the top and outside of each upper arm; a split skirt; jerkin
details (lacing, seams) from the hunter kit; muscled limbs, trousers and tall soft boots with ankle creases.
A deep cloth hood with a rolled hem round the face opening, a soft point down the back on a centre seam and
a cowl over the shoulders with drape folds, pinned at the left collarbone by a leaf brooch. A cloak flares
from under the cowl to the knees, its hem edged with a row of overlapping leaves (each with a midrib). A
tapering leather back quiver (stiffened rim, bottom cap, stitched seam, carrying ring) holds seven fletched
arrows over the right shoulder, on a strap across the chest. Bow: recurve limbs, a leather grip wrap, horn
nocks and a string drawn to the nock; a knuckled bow hand and a shooting glove's cuff on the draw hand.
Forest-floor base.
"""
from heroes.core import ClassKit


class Ranger(ClassKit):
    KEY = "ranger"
    NAME = "Ranger"
    RUST = True  # dnd-models/src/heroes/classes/ranger.rs
    TAGS = {"role": "ranger", "weapons": ["longbow"], "gear": ["quiver", "arrows", "bracer", "belt"],
            "armor": "leather", "features": ["hood", "cloak", "boots", "brooch", "spaulders"], "pose": "low ready"}


KIT = Ranger()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/ranger.py", "class": {"key": "ranger", "name": "Ranger"}}
# ///
