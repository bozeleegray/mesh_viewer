"""Druid: a calm nature priest standing weight-on-one-leg, a gnarled staff in the right hand (the head splits
into four twisting roots clutching a crystal, leaves sprouting from twig stubs), a seedling growing from the
open left palm, a raven perched on the left shoulder (port of the Human Druid detail pass, #46, onto any
race; the race supplies the head, hair and feet).

Robe: homespun, ending mid-shin with an uneven beaded hem and a slit up the left front; bare forearms with
rolled sleeve cuffs; bare shins and feet (or the race's own feet). A rope belt with a knotted bow and two
frayed hanging ends, a leather pouch with a flap and drawstring and a tied herb bundle on the left hip. A
short mantle over the shoulders, its hood down and rolled on the back, covered in three staggered rows of
overlapping leaves with feathers along the bottom row, fastened at the throat by a wooden toggle and cord
loop. Headgear: a circlet of woven twigs with leaves and two small antler tines. Forest-floor base.
"""
from heroes.core import ClassKit


class Druid(ClassKit):
    KEY = "druid"
    NAME = "Druid"
    RUST = True  # dnd-models/src/heroes/classes/druid.rs
    TAGS = {"role": "druid", "weapons": ["staff"], "gear": ["pouch", "herb bundle", "rope belt", "seedling", "raven"],
            "armor": "none", "features": ["robe", "leaf mantle", "feathers", "circlet", "antlers", "bare feet"],
            "pose": "standing"}


KIT = Druid()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/druid.py", "class": {"key": "druid", "name": "Druid"}}
# ///
