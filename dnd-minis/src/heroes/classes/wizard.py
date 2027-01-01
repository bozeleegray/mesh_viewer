"""Wizard: robed spellcaster with a crystal-headed staff and an orb conjured over the open palm (port of the
Elf Wizard detail pass onto any race; the race supplies the head, ears and hair).

Standing easy, the weight on the back foot, the right hand gripping a knotted staff (bark grooves, ringed
knot scars, a carved spiral band, leather binding below the hand, five twisting roots cradling a quartz
crystal), the left hand open and palm up under a swirl-grooved orb fed by three spiralling wisps. A long
robe pooling at the feet with irregular folds, cloth eased over the forward knee and the chest, folds down
the bodice and gathers under a wide sash knotted at the left hip with two fringed tails; an embroidered band
above the hem (two raised borders, lozenges and dots between them); a flap pouch with a toggle; a strapped
spell book on the right hip. Bell sleeves with hanging drapes and rolled, stitched hems; a shoulder mantle
open at the throat over a high rolled neckline. Headgear: a wide soft-brimmed hat whose tall crown bends back
and to the side (creases, a band, a crescent pin), fitted to the race's cranium. Pointed slippers peep from
under the hem (unless the race has its own feet). Base: a quartz cluster and two fallen leaves on flagstones.
"""
from heroes.core import ClassKit


class Wizard(ClassKit):
    KEY = "wizard"
    NAME = "Wizard"
    RUST = True  # dnd-models/src/heroes/classes/wizard.rs
    TAGS = {"role": "wizard", "weapons": ["staff"], "gear": ["orb", "crystal", "sash", "pouch", "spell book"],
            "armor": "none", "features": ["wizard hat", "robe", "mantle", "bell sleeves", "magic effect"],
            "pose": "standing"}


KIT = Wizard()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/classes/wizard.py", "class": {"key": "wizard", "name": "Wizard"}}
# ///
