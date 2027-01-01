"""Bard: a cheerful minstrel playing a lute, the weight on the right leg, hips cocked, the shoulders leaning
back a little and the head tilted (port of the Gnome Bard detail pass, #28, onto any race; the lute is
sized to the player and the race supplies the face).

A doublet with a row of buttons down the front and a short flared skirt below a buckled belt; puffed upper
sleeves gathered above the elbow by a band, slashed to show puffs of the shirt beneath; fitted forearms
with turned cuffs; a short cape over the shoulders with a rolled collar, buttoned at each shoulder; hose
and long pointed shoes with curled-up toes. Headgear: a soft floppy cap with a band round the brow, its
crown slumped to one side, and a long feather rising from the band, sweeping back and curling at the tip
(barbs grooved on both faces). Lute: a pear-shaped staved bowl pressed against the belly, a flat
soundboard, a sound hole with a rosette ring, a bridge on its plate, a neck with a raised fingerboard and
frets, a pegbox bent sharply back with three tuning pegs on each side, four strings from the bridge to the
nut. The left hand wraps the neck from behind, its fingers curling over the edge onto the strings; the
right hand strums over the sound hole. Cobblestone base.
"""
from heroes.core import ClassKit


class Bard(ClassKit):
    KEY = "bard"
    NAME = "Bard"
    RUST = True  # dnd-models/src/heroes/classes/bard.rs
    TAGS = {"role": "bard", "weapons": [], "gear": ["lute", "belt"], "armor": "none",
            "features": ["feathered cap", "doublet", "slashed sleeves", "cape", "pointed shoes"], "pose": "playing lute"}


KIT = Bard()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/bard.py", "class": {"key": "bard", "name": "Bard"}}
# ///
