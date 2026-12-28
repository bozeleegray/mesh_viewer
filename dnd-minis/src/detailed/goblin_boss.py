"""Goblin Boss (#53), Small, 25 mm base: a scarred, older goblin chieftain standing in a commanding but
natural contrapposto: weight on the right leg (its hip higher, the pelvis shifted over that foot), the left
leg relaxed and set forward, both knees flexed by IK; the chest counter-tilted and turned back against the
hips, head up and turned toward the shield side; a forged scimitar raised high in the right hand to rally
the warband, and a wooden round shield carried forward on the left forearm.

Body: sinewy but heavier than a common goblin. A broad ribcage and a small paunch under the mail; thick
sternocleidomastoids and an Adam's apple; three-headed deltoids, fuller biceps and triceps, knobbly elbows,
corded forearms with tendons and a raised vein, bony wrists; quadriceps, hamstrings and knobbly knees,
a tibial crest, heavier calves and malleoli; long-toed feet with knuckles and hooked nails gripping the
rock (goblin (scimitar) kit). Healed scars: stitched welts across the sword forearm and upper arm.

Head (goblin (scimitar) kit): sloping forehead, heavy brow, deep-set hooded eyes with bags, a long hooked
nose, hollow cheeks, an underbite with uneven fangs (one broken), forehead creases, crow's feet,
nasolabial folds and warts, long ears with helix, antihelix, concha and a torn rim. Aged: sagging jowls
and a puckered cheek scar running down from under the left eye.

Armour: a mail shirt as a second layer over the body (ring texture), short sleeves with riveted edges,
cinched at the waist by a belt so it blouses over it, the skirt hanging heavy below in soft vertical folds
that deepen toward a hem dipping front and back between the legs, edged with a
row of riveted rings. Horned helm: a forged iron cap (spangenhelm) with a riveted brow band and rolled
rim, four frame bands (each one smooth strap with a single low rivet) meeting in a low boss at the apex, a neck guard of two riveted lames with a
rolled edge, dents in the iron, and two ridged horns
curving out and up from riveted iron collars. A hide cape hangs from the shoulders under a shaggy fur
collar, wrapping round the shoulder blades and falling in deepening drape folds to a ragged hem, with a
seam between two hides closed with slanted thong stitches; a trophy necklace of teeth on a cord; a belt with a buckle and a pouch.

Scimitar (goblin (scimitar) kit): a curved, distally tapered lenticular blade with a squared spine, ground
bevel, clipped point, fuller and nicks; knobbed crossguard, wrapped grip, beaked pommel, held in a knuckled
grip hand; cloth wraps spiral round the shins. Shield: a wooden round shield of
five planks with seams and wood grain (built in its own field, so the skin noise stays off it), a slightly
domed face, an iron rim with nails, a riveted domed boss and two sword cuts. Rocky base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import _n
from detailkit import rustmodel
from detailkit.sdf import Func

META = {"name": "Goblin Boss", "diam": 25.0, "size": "S", "height": 19.0, "color": (122, 128, 96)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "boss", "weapons": ["scimitar"],
        "gear": ["round shield", "pouch", "necklace", "belt"], "armor": "mail", "features": ["helm", "horns",
        "pointed ears", "fangs", "scars", "cape", "fur"], "pose": "commanding stance"}
INFO = {}


def build():
    return rustmodel.build("goblin_boss", INFO)  # dnd-models/src/models/goblin_boss.rs


# used by other figures
class Disc(Func):
    """Flat round disc of radius r and thickness t, centre c, normal n, rounded edge."""

    def __init__(self, c, n, r, t, rr=0.15):
        self.c, self.n, self.r, self.t, self.rr = np.asarray(c, float), _n(n), float(r), float(t), float(rr)
        super().__init__(self._d, self.c - self.r - self.t, self.c + self.r + self.t)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        a = dx * self.n[0] + dy * self.n[1] + dz * self.n[2]
        rad = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - a * a, 0.0))
        q0, q1 = rad - self.r + self.rr, np.abs(a) - self.t / 2 + self.rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - self.rr


def measure_height(m):
    """Crown of the head (helm and horns excluded) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_boss.py",
#  "items": [
#   {"id": "detail:goblin_boss", "name": "Goblin Boss", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/goblin_boss.jpg", "hp": 21, "armor_class": 17, "challenge": 1.0, "stat_block": "Goblin Boss (SRD 5.2)", "engraved": "HP 21",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["cape", "fangs", "fur", "helm", "horns", "pointed ears", "scars"],
#     "gear": ["belt", "necklace", "pouch", "round shield"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["commanding stance"],
#     "race": ["goblin"],
#     "role": ["boss"],
#     "weapons": ["scimitar"]}}
#  ]}
# ///
