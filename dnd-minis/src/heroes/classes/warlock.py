"""Warlock: pact-bound caster standing with the weight on the left leg, the right hand held out at chest
height palm up under a floating orb of eldritch energy whose tendrils swirl down round the fingers and
wrist, the left hand carrying a closed pact tome by its spine at the hip with its sigil cover turned forward
(port of the Tiefling Warlock detail pass, #26, onto any race; horns, tails and hair come from the race).

A fitted coat with softly squared shoulder seams, a raised placket with a double row of buttons and piped
front edges, a high standing collar open at the throat with a rolled edge, long coattails split at the back
and cut away at the front with rolled hems, fitted sleeves with turned cuffs and elbow folds; a belt at the
waist; trousers and high cuffed boots. A short cloak hangs from a yoke over both shoulders to the small of
the back, pinned by a ring clasp at the front of each shoulder, folds fanning down the back. Orb: a sphere
with swirling pole-to-pole grooves; three tendrils stream from its underside and spiral round the hand to
the wrist. Tome: boards proud of a lined page block, a rounded spine with raised bands, a strap clasp with
a buckle, a raised sigil (ring, horned crescent, three-pointed star) on the front cover. Bare head.
Flagstone base.
"""
from heroes.core import ClassKit


class Warlock(ClassKit):
    KEY = "warlock"
    NAME = "Warlock"
    RUST = True  # dnd-models/src/heroes/classes/warlock.rs
    TAGS = {"role": "warlock", "weapons": [], "gear": ["pact tome", "belt"], "armor": "none",
            "features": ["coat", "standing collar", "short cloak", "boots", "magic effect", "eldritch orb"],
            "pose": "casting"}


KIT = Warlock()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/warlock.py", "class": {"key": "warlock", "name": "Warlock"}}
# ///
