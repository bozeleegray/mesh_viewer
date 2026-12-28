"""Hobgoblin, Medium, 25 mm base: a disciplined legion soldier holding the line, a curved tower shield
braced forward on the left arm and a longsword levelled past its right edge, point up and out, ready to
thrust over the shield wall.

Pose: a firm stance with the left foot forward, the weight settled on the rear (right) leg in a slight
contrapposto (the right hip raised, the shoulders tilted against it), the torso squared behind the
shield and turned a little to its right so the sword arm is drawn back. The right hand grips the
longsword low at the hip, the blade angled forward and up past the shield. The head is up and level,
glaring over the shield rim.

Body (realism pass, on the bandit realism kit): modelled muscle groups instead of tubes (three-headed
deltoids, biceps, triceps, olecranon, forearm mass to a flat wrist; quadriceps, kneecaps, calves and
slim ankles), trapezius slopes and neck cords; knuckled three-segment fingers wrapped round the sword
grip with the thumb over the index finger; cut leather boots with heel block, tapered toe and welt.

Head: a broad hobgoblin face: a heavy, bossed brow ridge with a glabella notch and frown furrows over
deep-set glaring eyes with heavy angled upper lids, temples, high hard cheekbones over hollow cheeks, a
broad flat nose with a low bridge and flared nostril wings, deep nasolabial folds, a wide scowling mouth
with two separate lips, a strong square jaw with a defined mandible line, and two tusk-like lower
canines rising over the upper lip; pointed, swept-back ears with hollowed bowls and a notch.
Helm: a bowl helm with a narrow all-round brim jutting further over the brow with a rolled edge, a swept
crest plate, a ring of rivets round the bowl, curved cheek plates following the cheek and jaw on hinges
(cut back to clear the eyes) and a neck guard of three flared lames behind.

Armour: a lamellar cuirass of small, tall plates laced in horizontal rows (each row overlapping the one
below, staggered half a plate, a raised lace running along every row), the plate widths following the
body's girth row by row. Below the belt a tasset skirt of eight separate curved lamellar lames, each
hung from the waist in two runs (out over the hip, then down to the hem) fitted to clear the hips and
legs beneath, so the skirt flares from the waist and the lames over the forward thigh swing out further;
a front flap with bound edges, the legion sigil and a weighted hem. Riveted pauldrons with two lames, a
belt with a square buckle and a pouch, laced vambraces, shaped greaves over the shins with a centre
ridge, knee cops and straps behind, and cloth wraps round the calves above the boots.

Shield: a tall, curved rectangular shield (a cylinder segment) with an iron rim wrapping its edge, two
riveted iron bands, plank seams, a domed boss with a knob on a riveted flange and the legion sigil
raised round it (a ring with eight fang-shaped rays); a hacked notch in the upper rim.

Base (rocky, a battlefield): the legion's war standard planted behind the soldier (a pole with an iron
ferrule, binding rings and a leather-wrapped hand grip, a crossbar with capped ends, a spear-head
finial on a socket, a banner hanging in soft vertical folds that deepen toward a swallowtail hem and
belly back in the wind, the sigil raised on it, tassel cords at both ends), a few loose stones and a
spent arrow.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.orc_warrior import ear_ops
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere, rot_matrix

META = {"name": "Hobgoblin", "diam": 25.0, "size": "M", "height": 34.0, "color": (150, 120, 100)}
TAGS = {"category": "monster", "race": "hobgoblin", "creature_type": "humanoid", "role": "soldier",
        "weapons": ["longsword"], "gear": ["tower shield", "war banner", "belt", "pouch"], "armor": "mixed",
        "features": ["helm", "tusks", "lamellar", "greaves", "vambraces", "pauldron", "boots"],
        "pose": "wide stance"}
INFO = {}


def build():
    return rustmodel.build("hobgoblin", INFO)  # dnd-models/src/models/hobgoblin.rs


# used by other figures
def head_ops(J):
    """Hobgoblin head in the head frame. Returns (body ops, detail ops, ear ops, P)."""
    s, R, C = J["hs"], J["Rh"], J["head"]
    P = lambda q: C + R @ (np.asarray(q, float) * s)  # noqa: E731
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r, float) * s, R if rr is None else R @ rr)  # noqa: E731
    rf = config.r_feature
    body = [("add", E((0, 0.25, 0.15), (1.95, 2.2, 2.15)), 0.0),           # cranium
            ("add", E((0, -0.95, -0.7), (1.55, 1.4, 1.45)), 0.6),          # broad midface
            ("add", E((0, -1.98, 0.46), (1.5, 0.46, 0.36)), 0.3),          # heavy brow ridge
            ("add", E((0, -1.8, -1.95), (0.85, 0.52, 0.55)), 0.35)]        # square chin
    for sx in (-1, 1):
        body.append(("add", Cone(P((sx * 1.4, 0.1, -0.85)), P((sx * 1.32, -0.6, -1.85)), 0.55 * s, 0.52 * s), 0.35))  # ramus
        body.append(("add", Cone(P((sx * 1.32, -0.6, -1.85)), P((sx * 0.62, -1.7, -2.12)), 0.52 * s, 0.42 * s), 0.3))  # jaw line
        body.append(("add", E((sx * 1.08, -1.58, -0.4), (0.62, 0.56, 0.4), rot_matrix(0, 0, -sx * 22)), 0.25))  # high cheekbone
        body.append(("add", E((sx * 0.74, -1.98, 0.6), (0.6, 0.4, 0.34)), 0.22))   # brow bosses
    det = [("sub", Sphere(P((0, -2.34, 0.4)), 0.22 * s), 0.12)]  # glabella notch
    for sx in (-1, 1):
        det.append(("sub", E((sx * 1.66, -0.7, 0.72), (0.32, 0.8, 0.6)), 0.3))         # temple
        det.append(("sub", E((sx * 1.05, -1.72, -1.12), (0.42, 0.3, 0.42)), 0.25))     # hollow under the cheekbone
        det.append(("sub", E((sx * 0.66, -2.16, 0.02), (0.46, 0.36, 0.32)), 0.12))     # deep eye socket
        det.append(("add", Sphere(P((sx * 0.66, -1.86, -0.02)), 0.3 * s), 0.03))       # eyeball
        # heavy upper lid, angled down toward the nose: a glare
        det.append(("add", E((sx * 0.66, -2.02, 0.24), (0.44, 0.22, config.fdm_pick(0.12, 0.2)), rot_matrix(10, sx * 14, 0)), 0.06))
        if not config.FDM:
            det.append(("add", E((sx * 0.66, -2.0, -0.22), (0.36, 0.15, 0.09)), 0.07))   # lower lid
            det.append(("sub", Cone(P((sx * 0.14, -2.4, 0.88)), P((sx * 0.3, -2.36, 0.48)), 0.06 * s), 0.03))  # frown furrows
            det.append(("sub", Cone(P((sx * 1.0, -1.86, -0.12)), P((sx * 1.32, -1.6, -0.28)), 0.05 * s), 0.03))  # crow's foot
        det.append(("sub", Cone(P((sx * 0.6, -2.36, -0.78)), P((sx * 0.98, -2.08, -1.55)), 0.08 * s), 0.05))   # nasolabial fold
    # broad flat nose: a low bridge, a wide squashed tip, flared nostril wings
    det.append(("add", Cone(P((0, -2.18, 0.18)), P((0, -2.48, -0.6)), 0.24 * s, 0.38 * s), 0.12))
    det.append(("add", E((0, -2.5, -0.7), (0.5, 0.3, 0.28)), 0.1))
    for sx in (-1, 1):
        det.append(("add", E((sx * 0.46, -2.3, -0.8), (0.3, 0.26, 0.22)), 0.08))      # nostril wing
        det.append(("sub", Sphere(P((sx * 0.25, -2.56, -0.9)), 0.11 * s), 0.03))     # nostril
    det.append(("sub", Cone(P((0, -2.42, -1.02)), P((0, -2.36, -1.22)), 0.07 * s), 0.04))  # philtrum
    lt = config.fdm_pick(1.0, 1.6)
    det.append(("add", E((0, -2.12, -1.3), (0.7, 0.28, 0.18 * lt)), 0.12 * lt))   # upper lip
    det.append(("add", E((0, -2.04, -1.6), (0.58, 0.3, 0.2 * lt)), 0.12 * lt))   # lower lip
    mouth = [P((x, -2.36 + 0.09 * x * x, -1.45 - 0.12 * x * x)) for x in np.linspace(-0.78, 0.78, 9)]  # corners turned down
    det += [("sub", Cone(a, b, 0.035 * s), 0.05) for a, b in zip(mouth[:-1], mouth[1:])]
    det.append(("sub", E((0, -2.1, -1.86), (0.38, 0.12, 0.08)), 0.06))              # mentolabial groove
    for sx in (-1, 1):  # tusk-like lower canines rising over the upper lip, curving a little outward
        b0 = P((sx * 0.5, -2.2, -1.62))
        t0 = P((sx * 0.6, -2.42, -1.12))
        det.append(("add", Cone(b0, t0, rf(0.26 * s), config.fdm_pick(0.16, 0.5) * s), 0.03))
    ears = []
    for sx in (-1, 1):
        eo, _ = ear_ops(P((sx * 1.88, 0.5, -0.2)), P((sx * 3.15, 1.65, 0.5)), R @ np.array([sx * 0.4, -1.0, 0.2]))
        ears += eo
    return body, det, ears, P


def measure_height(m):
    """Crown of the skull above the base top (the helm crest, sword and standard rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hobgoblin.py",
#  "items": [
#   {"id": "detail:hobgoblin", "name": "Hobgoblin", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/hobgoblin.jpg", "hp": 11, "armor_class": 18, "challenge": 0.5, "stat_block": "Hobgoblin (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["caves", "desert", "forest", "grassland", "hills", "mountain", "underdark"],
#     "features": ["boots", "greaves", "helm", "lamellar", "pauldron", "tusks", "vambraces"],
#     "gear": ["belt", "pouch", "tower shield", "war banner"],
#     "origin": ["britannic", "scottish"],
#     "pose": ["wide stance"],
#     "race": ["hobgoblin"],
#     "role": ["soldier"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
