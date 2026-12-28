"""Cultist (#59), Medium, 25 mm base: a robed, hooded cultist standing with a slight stoop, head bowed
under a deep cloth hood, a forged ritual sickle raised in the right hand and an open book of rites held
out on the left palm.

Built on the clothed human kit (`human.py`) and the bandit realism kit (`bandit_kit.py`): a gaunt,
naturalistic face (socketed eyes with lids, nose with nostril wings, two lips, mandible, age lines;
hollow cheeks and temples, sunken eyes) recessed in the shadow of the hood. Hood: two cloth panels sewn
along a centre-back seam, sitting loose over the skull and sagging behind it into a soft peak, a rolled
hem round the face opening, folds radiating back from it and a cowl falling onto the shoulders in hanging
folds. Soft, wide, shallow folds are laid on the surface (`fold_path`: a groove whose axis rides above the
surface) over the hood, round the cowl, down the upper sleeves and down the bodice front and back,
converging on the belt. Robe (`Robe`): hangs from the shoulders over a modelled torso and is gathered by the belt; below
it the cloth bunches in fine puckers under the rope and the skirt falls in long irregular vertical folds,
a few individual deep folds among shallow ones (`ROBE_DEEP`), all deepening toward the hem; the hem
follows the folds with a rolled edge and lifts in front where the boot toes show under it. Sleeves are
loose cloth over slim arms (the cloth, not muscle, gives the shape): a set-in sleeve cap with an
engraved shoulder seam, an upper sleeve widening toward the elbow with a sagging underside, diagonal
folds running from the seam into the crook of the elbow with softer ridges between them, compression
folds in the crook, a bell forearm sagging under its own weight with folds, and a hollow cuff with a
rolled edge from which the wrist emerges. Knuckled gripping hand (bandit kit) round the sickle
haft; a cradling hand under the book with the thumb over the tail onto the page. Sickle: turned wooden haft
with grain, a pommel ring, an iron ferrule and a forged crescent blade with a thickened spine and a
fuller. Book: two boards, curved page blocks with page lines, a gutter, text lines, a sigil engraved on the
left page and a hanging ribbon. Twisted rope belt knotted at the hip with frayed hanging ends; an amulet disc
with the engraved cult sigil on a cord. Flagstone base with two candle stubs.

`head_ops` (the earlier cartoon gaunt face) is kept unchanged for the Beggar, which imports it.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.biped import grad
from detailed.human import Union
from detailkit import rustmodel
from detailkit.sdf import Cone

META = {"name": "Cultist", "diam": 25.0, "size": "M", "height": 31.0, "color": (120, 108, 116)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "cultist", "weapons": ["sickle"],
        "gear": ["book", "rope belt", "amulet"], "armor": "none", "features": ["hood", "robe"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("cultist", INFO)  # dnd-models/src/models/cultist.rs


# used by other figures
def fold_path(f, centres, dirs, r0, r1, k, op="sub", out=0.0, t_max=6.0, gap=1.6):
    """A fold laid on the current surface: rays from interior centres along dirs give the surface points;
    a tapering groove (op "sub") or ridge ("add") from r0 to r1 runs through them."""
    pts = []
    for c, d in zip(centres, dirs):
        q = f.surface_point(c, d, t_max=t_max)
        if q is not None:
            pts.append(q)
    n = len(pts)
    cones = []
    for i, (a, b) in enumerate(zip(pts[:-1], pts[1:])):
        if np.linalg.norm(b - a) < gap:
            ra, rb = r0 + (r1 - r0) * i / max(n - 1, 1), r0 + (r1 - r0) * (i + 1) / max(n - 1, 1)
            # the tube's axis sits above the surface, so the groove is wide and shallow (about 0.4 r deep)
            cones.append(Cone(a + grad(f, a) * (out + 0.6 * ra), b + grad(f, b) * (out + 0.6 * rb), ra, rb))
    if cones:
        f.apply(Union(cones, 0.0), op, k)  # one part: no beads where the segments meet
    return pts


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 1 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cultist.py",
#  "items": [
#   {"id": "detail:cultist", "name": "Cultist", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/cultist.jpg", "hp": 9, "armor_class": 12, "challenge": 0.125, "stat_block": "Cultist (SRD 5.1)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["slashing"],
#     "environment": ["desert", "forest", "hills", "jungle", "ruins", "sewer", "temple", "urban"],
#     "features": ["hood", "robe"],
#     "gear": ["amulet", "book", "rope belt"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["cultist"],
#     "weapons": ["sickle"]}}
#  ]}
# ///
