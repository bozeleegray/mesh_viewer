"""Dire Wolf (#68), Large, 50 mm base. Not a scaled wolf: a Pleistocene dire wolf, heavier and
stockier than the grey wolf, with a broad, massive skull and jaw, a thick neck, heavy shoulders and a
deep barrel chest on comparatively short, stout legs; scars (across the left eye, a notched left ear,
three claw scars on the right flank). Lunging pose: hind paws crouched on a boulder, right fore paw
reaching to the ground, left fore paw raised to strike with the pads forward. Rocky 50 mm base.

Realism pass (on the Wolf's realism kit, `wolf.py`): canine legs without joint balls, scaled up and
thickened: upper arm under the triceps, point of the elbow, a forearm with its muscle belly high in
front and feathering behind, a flat carpus with the carpal pad, a short sloping pastern; one smooth
thigh mass with a kneecap, gaskin, Achilles tendon to the point of the hock and a metatarsus. Compact
oval paws (wolf.paw_ops) with four arched toes, claws, dewclaws and pads, broader than the wolf's.
The wolf's wedge head made heavy: a broad skull with a sagittal crest and bulging temporal muscles,
wide zygomatic arches and masseters, a defined stop, a shorter, deeper muzzle, nose leather with comma
nostrils and philtrum, transverse snarl wrinkles, the upper lip curled off long canines, almond eyes
under brow ridges. Short broad cupped ears with rounded tips and guard-hair tufts, laid back, the
left one notched. Directional lock fur (bugbear.LockFur) carved into the coat and graded by region:
velvet on the muzzle, short on the face and lower legs, medium on the body, the coat carried down over
the upper legs, longer feathering behind the forearms and on the breeches, long tiers in the heavy
neck ruff, chest bib and swept-back cheek ruff. The bushy tail brush droops behind the lunge, its
long locks parted by shallow twisting V grooves converging on a pointed tip.

Second realism pass: the raised fore leg is no longer held out straight with the pads forward like a
club; the carpus is flexed and the paw hangs curled back with the pads turned to the rear, as a
lunging canid carries a lifted fore foot. The flank tucks up behind the ribs to the stifle (the belly
line no longer runs straight back from the brisket), the metatarsus is thicker and blends into the
hind paw, and the gaskin and kneecap are smaller so the hind leg tapers into the hock instead of
bulging. FDM: the tail-brush grooves are cut shallower so the locks between them stay printable."""
import numpy as np

from detailed.bugbear import _seg_ell
from detailed.canine import FlatCone, _n
from detailed.parts import bezier_tube_ops
from detailed.wolf import head_ops as wolf_head_ops
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere, rot_matrix

META = {"name": "Dire Wolf", "diam": 50.0, "size": "L", "height": 32.0, "color": (150, 144, 136)}
TAGS = {"category": "monster", "race": "dire wolf", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["boulder"], "armor": "none", "features": ["snarl", "scars", "tail", "claws", "fur"],
        "pose": "lunging"}
INFO = {}


def build():
    return rustmodel.build("dire_wolf", INFO)  # dnd-models/src/models/dire_wolf.rs


# used by other figures
def foreleg_ops(J, s):
    """Upper arm under the triceps, point of the elbow, forearm with its muscle belly high in front,
    feathering behind, a flattened carpus with the carpal pad and a short sloping pastern; no joint
    spheres. s scales the wolf's foreleg."""
    sh, el, wr, pw = (np.asarray(p, float) for p in J)
    rh = config.r_haft
    ops = [("add", Cone(sh, el, 1.15 * s, 0.84 * s), 0.45 * s),
           ("add", Cone(el, wr, 0.9 * s, rh(0.55 * s)), 0.3 * s),
           ("add", Cone(wr, pw, rh(0.56 * s), rh(0.53 * s)), 0.18 * s)]
    fwd = _n(np.cross((1, 0, 0), _n(wr - el)))
    if fwd[1] > 0:
        fwd = -fwd
    ops.append(("add", _seg_ell(sh, el, 0.35, np.array([1.0, 1.1, 1.6]) * s, off=fwd * 0.2 * s, up=fwd), 0.5 * s))  # triceps
    ops.append(("add", _seg_ell(el, wr, 0.24, np.array([0.88, 0.98, 1.75]) * s, off=fwd * 0.1 * s, up=fwd), 0.35 * s))  # forearm belly
    ops.append(("add", Sphere(el - fwd * 0.55 * s + _n(wr - el) * 0.1 * s, 0.5 * s), 0.3 * s))  # point of the elbow
    ops.append(("add", _seg_ell(el, wr, 0.3, np.array([0.52, 0.52, 1.4]) * s, off=-fwd * 0.45 * s, up=fwd), 0.35 * s))  # feathering
    ops.append(("add", _seg_ell(el, wr, 0.97, np.array([0.58, 0.58, 0.5]) * s, up=fwd), 0.15 * s))  # carpus, flattened
    ops.append(("add", Sphere(wr - fwd * 0.38 * s + _n(el - wr) * 0.05 * s, 0.27 * s), 0.1 * s))  # carpal pad
    return ops


def hindleg_ops(J, s):
    """One smooth thigh mass over the femur, kneecap, gaskin with its muscle belly, Achilles tendon to
    the point of the hock and the metatarsus."""
    hp, st, hk, pw = (np.asarray(p, float) for p in J)
    rh = config.r_haft
    ops = [("add", Cone(hp, st, 1.4 * s, 0.88 * s), 0.5 * s),
           ("add", Cone(st, hk, 0.95 * s, rh(0.56 * s)), 0.3 * s),
           ("add", Cone(hk, pw, rh(0.72 * s), rh(0.64 * s)), 0.32 * s)]
    back = _n(np.cross(_n(hk - st), (1, 0, 0)))
    if back[1] < 0:
        back = -back
    ax = _n(hk - st)
    ops.append(("add", _seg_ell(st, hk, 0.26, np.array([0.62, 0.84, 1.55]) * s, off=back * 0.22 * s, up=-back), 0.4 * s))  # gaskin belly, tapering into the hock
    ops.append(("add", Cone(st + (hk - st) * 0.3 + back * 0.6 * s, hk + back * 0.42 * s + (0, 0, 0.1 * s), 0.42 * s, 0.3 * s), 0.3 * s))
    ops.append(("add", Sphere(hk + back * 0.38 * s + ax * 0.08 * s, 0.34 * s), 0.18 * s))  # point of the hock
    ops.append(("add", Sphere(st + np.array([0, -0.3 * s, 0.1 * s]), 0.42 * s), 0.35 * s))  # stifle / kneecap
    return ops


def head_ops(c, R, s, w=1.08, mh=1.1, jaw_open=30.0):
    """The wolf's snarling head made heavy for the dire wolf: a broad skull with a sagittal crest and
    bulging temporal muscles, wide zygomatic arches and heavy masseters, a shorter and deeper muzzle
    (less stretch ahead of the stop), and a healed scar across the left eye."""
    body, det, info = wolf_head_ops(c, R, s=s, w=w, mh=mh, jaw_open=jaw_open, stretch=0.05)
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else rr)
    body.append(("add", E((0, 0.5, 1.25), (0.32, 1.5, 0.4)), 0.35 * s))  # sagittal crest
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.95 * w, 0.2, 0.75), (0.75, 1.35, 0.7), R @ rot_matrix(0, sx * 25, 0)), 0.45 * s))  # temporalis
        body.append(("add", E((sx * 1.35 * w, -1.0, -0.65), (0.6, 1.0, 0.55)), 0.4 * s))  # zygomatic arch
        body.append(("add", E((sx * 1.15 * w, -1.25, -1.35), (0.6, 0.95, 0.75), R @ rot_matrix(25, 0, 0)), 0.45 * s))  # masseter
    info["scar"] = [(P((0.55 * w, -1.7, 0.1)), R @ _n((0.15, -0.55, 1.0)), R @ _n((1.0, -0.2, -0.75)))]
    return body, det, info


def ear_ops(c, R, s, w=1.08):
    """Short, broad-based triangular ears with rounded tips (the wolf's, set wider on the broad skull),
    laid back and out for the snarl, deeply cupped with guard-hair tufts. The left ear carries an old
    notch bitten out of its rear edge."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    rf = config.r_feature
    ops = []
    for sx in (-1, 1):
        b0 = P((sx * 1.0 * w, 0.75, 1.15))
        tip = P((sx * 1.5 * w, 1.75, 2.55))
        opening = R @ _n((sx * 0.5, -1.0, 0.3))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.95, 1.2)
        ops.append(("add", FlatCone(b0, tip, 0.95 * s, rf(0.22 * s), t, side=side, rr=0.3 * t), 0.25 * s))
        ops.append(("add", Ellipsoid(b0 - opening * 0.15 * s + R @ np.array([0, 0.2, -0.2]) * s, np.array([0.7, 0.6, 0.5]) * s, R), 0.25 * s))
        cut = opening * (t * 0.5 + 0.1 * s)
        ops.append(("sub", FlatCone(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.8 + cut, 0.64 * s, 0.12 * s, 0.6 * s, side=side), 0.15 * s))
        ax = _n(tip - b0)
        wv = _n(side - ax * (side @ ax))
        for o in (-0.22, 0.18):
            q0 = b0 + ax * 0.25 * s + wv * o * s + opening * 0.08 * s
            ops += bezier_tube_ops(q0, q0 + ax * 0.45 * s + opening * 0.04 * s, q0 + ax * 0.8 * s - wv * o * 0.4 * s,
                                   rf(0.2), rf(0.17), n=5, k=0.06)
        if sx == 1:  # old bite: a round notch out of the rear edge of the left ear
            q = b0 + (tip - b0) * 0.6 + wv * 0.55 * s
            ops.append(("sub", Cone(q - opening * s, q + opening * s, 0.28 * s), 0.05 * s))
    return ops


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dire_wolf.py",
#  "items": [
#   {"id": "detail:dire_wolf", "name": "Dire Wolf", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/dire_wolf.jpg", "hp": 37, "armor_class": 14, "challenge": 1.0, "stat_block": "Dire Wolf (SRD 5.1)", "engraved": "HP 37",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "feywild", "forest", "grassland", "hills", "mountain"],
#     "features": ["claws", "fur", "scars", "snarl", "tail"],
#     "gear": ["boulder"],
#     "pose": ["lunging"],
#     "race": ["dire wolf"],
#     "role": ["animal"]}}
#  ]}
# ///
