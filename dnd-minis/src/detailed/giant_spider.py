"""Giant Spider (#71), Large: a crouched hunting spider (wolf-spider / tarantula build).

Eight legs of seven segments (coxa, trochanter, femur, patella, tibia, metatarsus, tarsus) posed by
forward kinematics in a crouched gait: the femora rise steeply to high knees, the tibiae fall away and
the metatarsi and tarsi are solved so every tip is planted on the rock; the front pairs sweep forward
and the hind pairs back. Each podomere is one seamless tapering tube, pinched to a narrow articular
membrane at both ends and swelling to its own belly (stout coxa, femur thickest a third of the way out,
swollen patella at the knee, slimmer metatarsus and tarsus), so the joints read as hinges rather than
balls; the coxae blend into the sternum edge. The legs carry low, sunken, combed setae broken into short
strands and conical, raked macrosetae (a dorsal femoral spine, paired ventro-lateral rows on the tibiae
and metatarsi). Leg-like pedipalps built the same way; robust chelicerae with curved fangs; a low domed
carapace with a raised eye tubercle (four small anterior eyes, two large posterior medians, two posterior
laterals; domed lenses set in low rims), a fovea, radiating striae and radial hair; sternum and coxae
underneath; a narrow pedicel; an ovoid abdomen under a pile of fine front-to-back combed hair, with a
raised lanceolate heart mark, sigilla and chevrons, an epigastric furrow with book-lung opercula and
slits and a tracheal spiracle on the venter, ending in finger-like spinnerets; web strands (>= 0.9 mm)
over a rocky 50 mm base. Realism passes: #351, a later anatomy pass, and a podomere/setae pass."""
import math

import numpy as np

from detailkit import rustmodel

META = {"name": "Giant Spider", "diam": 50.0, "size": "L", "height": 20.0, "color": (150, 140, 128)}
TAGS = {"category": "monster", "race": "giant spider", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": [], "armor": "none", "features": ["fangs", "many legs"], "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("giant_spider", INFO)  # dnd-models/src/models/giant_spider.rs


# used by other figures
def _hvec(s, yaw):
    a = math.radians(yaw)
    return np.array([s * math.cos(a), math.sin(a), 0.0])


def _limb_points(hip, s, yaw, yaw_step, lens, elevs, ground, tar_rel=28.0):
    """Joint positions by forward kinematics. lens/elevs cover all segments but the last two,
    whose elevations are solved (bisection) so the tip lands at z = ground (tarsus flatter than
    the metatarsus by tar_rel degrees). ground=None keeps the given elevations for every segment."""
    pts = [np.asarray(hip, float)]
    nfix = len(lens) - (2 if ground is not None else 0)
    for i in range(nfix):
        e = math.radians(elevs[i])
        pts.append(pts[-1] + lens[i] * (math.cos(e) * _hvec(s, yaw + yaw_step * i) + np.array([0, 0, math.sin(e)])))
    if ground is None:
        return pts
    Lm, Lt = lens[-2:]
    hm, ht = _hvec(s, yaw + yaw_step * nfix), _hvec(s, yaw + yaw_step * (nfix + 1))
    p = pts[-1]
    drop = p[2] - ground
    while Lm * math.sin(math.radians(85)) + Lt * math.sin(math.radians(85 - tar_rel)) < drop:
        Lm *= 1.05
        Lt *= 1.05
    lo, hi = -85.0, 0.0
    for _ in range(40):
        m = 0.5 * (lo + hi)
        z = p[2] + Lm * math.sin(math.radians(m)) + Lt * math.sin(math.radians(m + tar_rel))
        lo, hi = (m, hi) if z < ground else (lo, m)
    m = math.radians(0.5 * (lo + hi))
    t = m + math.radians(tar_rel)
    q = p + Lm * (math.cos(m) * hm + np.array([0, 0, math.sin(m)]))
    pts.append(q)
    pts.append(q + Lt * (math.cos(t) * ht + np.array([0, 0, math.sin(t)])))
    return pts


def measure_height(m):
    return INFO["body_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_spider.py",
#  "items": [
#   {"id": "detail:giant_spider", "name": "Giant Spider", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/giant_spider.jpg", "hp": 26, "armor_class": 14, "challenge": 1.0, "stat_block": "Giant Spider (SRD 5.1)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "feywild", "forest", "jungle", "ruins", "shadowfell", "swamp", "underdark", "urban"],
#     "features": ["fangs", "many legs"],
#     "pose": ["crouching"],
#     "race": ["giant spider"],
#     "role": ["animal"]}}
#  ]}
# ///
