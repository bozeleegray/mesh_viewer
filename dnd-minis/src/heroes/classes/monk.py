"""Monk: martial artist in a deep horse stance (feet wide, toes turned out, knees bent out over the toes, hips
low, back upright), the right fist driven straight forward at chest height (palm down), the left fist
chambered at the hip (palm up, elbow back) (port of the Human Monk detail pass, #30, onto any race; humans
shave their heads for it, other races keep their own heads).

A wrapped gi jacket over a loose body: crossed lapel strips (left over right) from a collar band standing
round the back of the neck down across the chest to the opposite hip, an edge line along the outer lapel;
the jacket skirt below the sash; sleeves starting below the deltoid caps, ending just below the elbow in a
hemmed open cuff with long folds and a sagging belly. A wide sash tied in a knot at the left front with two
hanging, folded ends. Loose trousers with drape folds, bloused at mid-shin under a gathered hem; forearms
and shins wrapped in slanted bandage turns; bare feet. Clenched fists with knuckles, curled fingers and a
wrapped thumb. Flagstone base.
"""
from heroes.core import ClassKit


class Monk(ClassKit):
    KEY = "monk"
    NAME = "Monk"
    RUST = True  # dnd-models/src/heroes/classes/monk.rs
    TAGS = {"role": "monk", "weapons": ["unarmed"], "gear": ["sash", "hand wraps"], "armor": "none",
            "features": ["gi jacket", "loose trousers", "bandage wraps", "bare feet"], "pose": "horse stance punch"}


KIT = Monk()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/monk.py", "class": {"key": "monk", "name": "Monk"}}
# ///
