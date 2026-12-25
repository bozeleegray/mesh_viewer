"""Zombie (#62, realism passes #385 and this one), Medium, 25 mm base: a gaunt human corpse shambling
forward, shoulders slumped (the right one lower), the back hunched, the head lolling onto its left
shoulder, both arms reaching out with the elbows sagging and the wrists hanging slack; the right leg is
planted with the knee bent and the left foot drags behind on the tops of its curled toes, which have
ploughed a furrow in the earth.

Posed with the clothed human kit (`human.solve_pose`); the limbs are the bandit realism kit's modelled
muscle groups (`bandit_kit.arm_ops` / `leg_ops`: deltoid heads, biceps, triceps, olecranon, forearm masses,
quadriceps, hamstrings, kneecap, calf) wasted down so the bones carry the shape, plus its trapezius, neck
cords and Adam's apple.

Head: a naturalistic skull with the flesh shrunk onto it: sunken temples, deep sockets under the brow
ridge with shrivelled eyes and drooping, baggy lids, prominent cheekbones and zygomatic arches over hollow
cheeks with sagging creases, the nose rotted back to a stub over an inverted-heart nasal cavity; the jaw
hangs slack and open on its hinge, skewed to the left, the lips shrunk back off irregular teeth (some
missing, one broken) and a shrivelled tongue; the left cheek torn open to bare the mandible ramus, with a
strand of sinew across the hole; forehead creases, a gash across the brow, human ears with a rolled rim.
Sparse, straggly hair: thin matted strands rooted at the crown and combed back over a bare scalp,
receding from the brow, some trailing down onto the nape.

Body: a gaunt torso (narrow hips with iliac crests, a sunken belly, slim ribcage, hunched upper back,
wasted pectorals, bony shoulder points, prominent collarbones, a thin neck with a bite wound); ribs
standing out under the skin, bared in a wound on the left chest where the shirt is ripped away, beside a
sternum ridge; vertebrae and shoulder blades showing through a rip down the back; a bony elbow point, the
ulna ridge and the knob of the ulna at each wrist, a torn left forearm baring the ulna; knuckled bony
hands hanging slack from the wrists, the long three-jointed fingers curled progressively, with knobbly
joints, broken nails and tendons over the backs; bare bony feet with Achilles tendons, ankle knobs,
metatarsal ridges and five knobbly toes, the dragging foot's toes curled under and dug into the earth;
shin crests on the bare lower legs.

Costume: a loose rotting shirt grown over the chest, shoulders and back, bridging the hollows, and from
the pectorals down falling plumb, clear of the sunken belly, in irregular vertical gravity folds to a
ragged hem whose tongues hang over the hips and seat (cloth-thick shells; the hem itself stands off the
bunched trouser waist as a cloth-thick step); a sagging catenary fold across the chest, tension folds
pulled across the shoulder blades toward the reaching arms, a torn collar and holes. A loose right
sleeve torn off below the elbow with an open cuff, sagging under the arm, with folds bunched round the
armpit; a ragged left sleeve stump with a strip hanging from it. Loose calf-length trousers with a
sagging seat, diagonal drape folds on the thighs, compression folds behind the knees and drape folds down
the shins to ragged hems with hanging tongues, drawn in round the bony shins; the left knee is torn
through, baring the kneecap, its flap peeled down the shin. FDM: no shirt tongues, the back rip and the
small holes are left out, the cuffs are drawn in and the hair has half the strands, thicker.

Conventions: millimetres, Z up, the zombie faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, Sphere, rot_matrix, smax, smin
from detailed.canine import FlatCone, _basis, _n, _smoothstep, _tip
from detailed.biped import grad
from detailed.cultist import fold_path
from detailed.human import solve_pose
from detailed.undead import rf, tube_ops
from detailed import bandit_kit as bk

META = {"name": "Zombie", "diam": 25.0, "size": "M", "height": 31.0, "color": (168, 172, 150)}
TAGS = {"category": "monster", "race": "zombie", "creature_type": "undead", "role": "monster",
        "weapons": [], "gear": [], "armor": "none", "features": ["rags", "barefoot", "rot", "hunched", "claws"], "pose": "shambling"}
HEAD_TOP = None
V3 = lambda *a: np.array(a, float)


def _rx(deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])


def _ry(deg):
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])


# ------------------------------------------------------------------ pose
def pose(H):
    """Joint dict for the shamble, plus the dragging foot's frame (ankle, heel-to-toe, dorsum)."""
    dl = _n((0.06, -0.5, -0.86))  # dragging foot: pointed down, the toes curled under
    upl = _n(V3(0, 0, 1.0) - dl * dl[2])
    Al = V3(2.15, 4.55, H + 3.5)
    _ops, tip = bony_foot_ops(Al, dl, upl, -1, curl=config.fdm_pick(0.75, 0.4))
    Al = Al + V3(0, 0, (H + 0.05) - tip[2])  # toe tips dug into the ground
    p = {"scale": 1.0, "pelvis": (0.0, 0.9, H + 15.9), "pelvis_rot": (5, 0, -5), "chest_rot": (17, -7, 6),
         "head_rot": (-12, 22, -10), "span_mul": 0.93,
         "ankle": {-1: (-1.75, -0.9, H + 1.8), 1: tuple(Al)},
         "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.1, -1.0, 0.0)},
         "knee_pole": {-1: (-0.1, -1.0, 0.1), 1: (0.15, -1.0, 0.0)},
         "hand": {-1: (-3.0, -9.3, H + 20.6), 1: (3.3, -8.6, H + 18.8)},
         "elbow_pole": {-1: (-0.5, 0.2, -1.0), 1: (0.7, 0.3, -0.8)}}
    return p, (Al, dl, upl)


# ------------------------------------------------------------------ body
def torso_ops(J):
    """Gaunt torso: narrow hips with iliac crests, a sunken belly, a slim ribcage, a hunched upper back,
    wasted pectorals, bony shoulder points, a thin neck and prominent collarbones. Returns (ops, parts)
    with parts the torso prims the shirt hangs on."""
    s, Rp, Rc = J["s"], J["Rp"], J["Rc"]
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Ep = lambda q, r: Ellipsoid(Pp(q), np.asarray(r, float) * s, Rp)
    Ec = lambda q, r: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc)
    hips = Ep((0, 0.15, 0.1), (2.7, 1.9, 1.85))
    belly = Ep((0, 0.4, 2.6), (2.15, 1.4, 2.1))
    ribs = Ec((0, 0.0, 0.1), (2.9, 2.1, 2.8))
    girdle = Ec((0, 0.3, 1.9), (3.55, 1.7, 1.2))
    back = Ec((0, 0.85, 0.7), (2.45, 1.55, 2.1))
    ops = [("add", hips, 0.0), ("add", belly, 1.0), ("add", ribs, 1.1), ("add", girdle, 0.9), ("add", back, 1.0)]
    parts = [ribs, girdle, back, belly]
    for sx in (-1, 1):
        pec = Ec((sx * 1.35, -1.2, 0.8), (1.2, 0.65, 0.95))
        ops.append(("add", pec, 0.7))
        ops.append(("add", Ep((sx * 1.2, 0.85, -0.55), (1.2, 0.85, 1.2)), 0.7))  # wasted buttocks
        ops.append(("add", Ep((sx * 2.05, -0.35, 1.0), (0.55, 0.65, 0.45)), 0.45))  # iliac crests
        knob = Sphere(J[("sh", sx)], 0.78 * s)
        ops.append(("add", knob, 0.7))
        parts += [pec]
        # collarbone: from the notch at the top of the sternum out to the shoulder point
        ops.append(("add", Cone(Pc((sx * 0.35, -1.65, 2.5)), J[("sh", sx)] + Rc @ V3(-sx * 0.35, -0.6, 0.4) * s, 0.3 * s, 0.33 * s), 0.3))
    ops.append(("add", Cone(Pc((0, 0.35, 2.3)), J["neck"] + J["Rh"] @ V3(0, 0.1, 1.1) * s, 0.92 * s, 0.78 * s), 0.5))  # neck
    ops += bk.torso_extra_ops(J)
    return ops, parts


def bone_details(f, J):
    """Ribs standing out under the skin, a sternum ridge, vertebrae and shoulder blades (traced on the
    torso surface). Returns the rib ops (for re-adding bare ribs in the chest wound)."""
    Rc = J["Rc"]
    c = J["chest"]
    ribs = []
    for i in range(6):
        zc = 1.6 - 0.78 * i
        for sx in (-1, 1):
            pts = []
            for th in np.radians(np.linspace(105, 24, 7)):
                dz = -0.35 * (1 - (math.degrees(th) - 24) / 81) - 0.02 * i
                d = Rc @ V3(sx * math.sin(th), -math.cos(th), dz)
                p = f.surface_point(c + Rc @ V3(0, 0.1, zc), d, t_max=6.0)
                if p is not None:
                    pts.append(p - _n(d) * 0.14)
            if len(pts) >= 3:
                ribs += tube_ops(pts, rf(0.34), rf(0.29), k=0.25, n_per=3)
    for op, p, k in ribs:
        f.apply(p, op, k)
    st = f.surface_point(c + Rc @ V3(0, 0, 0.2), Rc @ V3(0, -1, 0.1))
    if st is not None:
        up = Rc @ V3(0, 0, 1)
        f.add(Cone(st + up * 1.5, st - up * 1.3, 0.36, 0.28), k=0.3)
    for z in np.arange(2.9, -3.6, -0.7):  # vertebrae
        p = f.surface_point(c + Rc @ V3(0, 0.3, z), Rc @ V3(0, 1, -0.05), t_max=6.0)
        if p is not None:
            f.add(Ellipsoid(p - Rc @ V3(0, 0.12, 0), (0.42, 0.3, 0.26), Rc), k=0.15)
    for sx in (-1, 1):  # shoulder blades
        pts = []
        for z in (2.3, 1.4, 0.5, -0.3):
            p = f.surface_point(c + Rc @ V3(sx * 0.9, 0.3, z), Rc @ V3(sx * 0.35, 1, 0), t_max=6.0)
            if p is not None:
                pts.append(p)
        for a, b in zip(pts[:-1], pts[1:]):
            f.add(Cone(a - grad(f, a) * 0.2, b - grad(f, b) * 0.2, 0.34), k=0.25)
    return ribs


def arm_ops(J, sx):
    """Wasted arm (the bandit kit's muscle groups shrunk) with a bony elbow, the ulna ridge and the
    knob of the ulna at the wrist."""
    ops = bk.arm_ops(J, sx, sleeve=0.72)
    E, W = J[("elbow", sx)], J[("wrist", sx)]
    fl = _n(W - E)
    back = _n(V3(0, 0, 1) - fl * fl[2])
    inner = _n(np.cross(fl, back)) * -sx  # toward the little finger with the palm down
    ops.append(("add", Sphere(E + _n(E - W) * 0.25 + back * 0.15, 0.5), 0.25))  # point of the elbow
    ops.append(("add", Cone(E + fl * 0.4 + inner * 0.35 + back * 0.2, W + inner * 0.38 + back * 0.1, 0.24, 0.26), 0.4))  # ulna
    ops.append(("add", Sphere(W + inner * 0.4 + back * 0.12, 0.3), 0.12))  # ulnar head
    return ops


def leg_ops(J, sx):
    """Wasted leg (bandit kit, thinned) with a sharp shin crest below the knee."""
    ops = bk.leg_ops(J, sx, trouser=0.84)
    K, A = J[("knee", sx)], J[("ankle", sx)]
    toe = J[("toe", sx)]
    fw = bk._perp(toe, A - K)
    ops.append(("add", Cone(K + (A - K) * 0.12 + fw * 0.55, A + (K - A) * 0.12 + fw * 0.4, 0.3, 0.26), 0.3))  # shin crest
    return ops


# ------------------------------------------------------------------ head
def head_ops(J, jaw_open=21.0, rag=None):
    """Rotting human head (head frame J["head"], J["Rh"], scale J["hs"]), facing local -Y.
    Returns (body ops, detail ops, P)."""
    s = J["hs"]
    C, R = J["head"], J["Rh"]
    P = lambda q: C + R @ (np.asarray(q, float) * s)
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r, float) * s, R if rr is None else R @ rr)
    hinge = V3(0.0, 0.1, -1.0)
    Rj = _ry(-6) @ _rx(jaw_open)  # slack jaw, dropped further on the torn (left) side
    Jq = lambda q: tuple(hinge + Rj @ (np.asarray(q, float) - hinge))
    Rm = _rx(jaw_open * 0.5)
    rfs = lambda r: rf(r * s) / s
    body = [("add", E((0, 0.3, 0.2), (1.76, 2.15, 2.1)), 0.0),  # cranium
            ("add", E((0, -0.95, -0.4), (1.34, 1.3, 1.15)), 0.55),  # midface
            ("add", E((0, -1.92, 0.42), (1.32, 0.4, 0.32)), 0.3),  # brow ridge
            ("add", E((0, -1.62, -1.25), (0.95, 0.72, 0.5)), 0.4),  # maxilla
            ("add", E((0, -1.98, -1.42), (0.7, 0.3, 0.24)), 0.2),  # upper gum
            ("add", E(Jq((0, -1.82, -2.05)), (0.6, 0.44, 0.46), Rj), 0.35),  # chin
            ("add", E(Jq((0, -1.05, -1.98)), (0.92, 0.9, 0.38), Rj), 0.3),  # floor of the mouth
            ("add", E(Jq((0, -1.78, -1.78)), (0.64, 0.3, 0.22), Rj), 0.2)]  # lower gum
    for sx in (-1, 1):
        jaw_angle = Jq((sx * 1.18, -0.5, -1.92))
        body.append(("add", Cone(P((sx * 1.28, 0.15, -0.9)), P(jaw_angle), 0.46 * s, 0.44 * s), 0.3))  # ramus
        body.append(("add", Cone(P(jaw_angle), P(Jq((sx * 0.5, -1.72, -2.1))), 0.44 * s, 0.38 * s), 0.3))  # jaw line
        body.append(("add", E((sx * 1.08, -1.52, -0.42), (0.55, 0.5, 0.36), rot_matrix(0, 0, -sx * 20)), 0.28))  # cheekbone
        body.append(("add", Cone(P((sx * 1.3, -1.3, -0.5)), P((sx * 1.72, 0.05, -0.55)), 0.26 * s), 0.2))  # zygomatic arch
    det = []
    for sx in (-1, 1):
        det.append(("sub", E((sx * 1.66, -0.8, 0.6), (0.34, 0.8, 0.62)), 0.35))  # sunken temple
        det.append(("sub", E((sx * 0.62, -2.12, -0.02), (0.5, 0.42, 0.38)), 0.15))  # deep socket
        det.append(("add", Sphere(P((sx * 0.62, -1.76, -0.08)), 0.26 * s), 0.04))  # shrivelled eye, far back
        det.append(("add", E((sx * 0.64, -1.92, 0.14), (0.42, 0.22, rfs(0.13)), _rx(-18)), 0.1))  # drooping upper lid
        det.append(("add", E((sx * 0.66, -2.0, -0.44), (0.4, 0.2, rfs(0.13))), 0.12))  # baggy lower lid
        det.append(("sub", E((sx * 1.34, -1.55, -1.1), (0.32, 0.5, 0.45)), 0.3))  # hollow cheek
        det.append(("sub", Cone(P((sx * 1.3, -1.5, -0.95)), P((sx * 1.15, -1.75, -1.75)), 0.07 * s), 0.05))  # sagging crease
    for z, w in ((0.95, 0.9), (1.25, 0.7)):  # forehead creases
        pts = [P((x, -1.8 - 0.25 * (1 - (x / 1.3) ** 2) + 0.25 * (z - 0.95), z + 0.06 * x)) for x in np.linspace(-w, w, 5)]
        for a, b in zip(pts[:-1], pts[1:]):
            det.append(("sub", Cone(a, b, 0.06 * s), 0.04))
    # nose rotted back to the bridge: a stub and an inverted-heart nasal cavity
    det.append(("add", Cone(P((0, -2.12, 0.25)), P((0, -2.3, -0.3)), 0.24 * s, 0.3 * s), 0.18))
    for sx in (-1, 1):
        det.append(("sub", Cone(P((sx * 0.13, -2.48, -0.78)), P((sx * 0.04, -2.2, -0.42)), 0.2 * s, 0.1 * s), 0.05))
    # open mouth: lips shrunk back off the teeth
    det.append(("sub", Ellipsoid(P((0, -1.95, -1.72)), V3(0.55, 0.8, 0.3) * s, R @ Rm), 0.12))
    tear = Ellipsoid(P((1.15, -1.2, -1.65)), V3(0.42, 0.75, 0.48) * s, R @ rot_matrix(0, 0, -18))
    det.append(("sub", Displace(tear, rag, 0.15) if rag is not None and not config.FDM else tear, config.fdm_pick(0.08, 0.2)))
    det.append(("add", Cone(P(Jq((1.22, -0.5, -1.95))), P((1.3, -0.1, -1.0)), rf(0.28), rf(0.25)), 0.1))  # bared mandible ramus
    lens_u = (0.22, 0.28, 0.0, 0.3, 0.26, 0.0, 0.2)  # irregular, two missing, one broken
    for i, ln in enumerate(lens_u):
        if ln > 0:
            a = math.radians(-54 + i * 18)
            r_ = config.fdm_pick(0.6, 0.58) * (1 + 0.12 * abs(math.sin(a)))
            det.append(("add", E((r_ * math.sin(a), -1.6 - r_ * math.cos(a), -1.5 - ln * 0.5),
                                 (rfs(0.19), rfs(0.16), rfs(ln))), 0.03))
    lens_l = (0.0, 0.0, 0.22, 0.0, 0.2, 0.16, 0.0, 0.0)
    for i, ln in enumerate(lens_l):
        if ln > 0:
            a = math.radians(-60 + i * 22)
            r_ = config.fdm_pick(0.6, 0.56) * (1 + 0.12 * abs(math.sin(a)))
            det.append(("add", E(Jq((r_ * math.sin(a), -1.55 - r_ * math.cos(a), -1.95 + ln * 0.4)),
                                 (rfs(0.18 if i < 7 else 0.22), rfs(0.15), rfs(ln)), Rj), 0.03))
    det.append(("add", E(Jq((0, -1.35, -1.95)), (0.4, 0.5, rfs(0.15)), Rj), 0.08))  # shrivelled tongue
    det.append(("add", Cone(P((0.95, -1.62, -1.35)), P(Jq((1.0, -1.35, -2.0))), rf(0.24)), 0.06))  # sinew across the tear
    for sx in (-1, 1):
        det += bk.ear_ops(P, R, s, sx)
    if not config.FDM:  # gash on the brow: a sliver at FDM size
        det.append(("sub", Cone(P((-1.15, -1.5, 1.45)), P((-0.35, -1.78, 0.95)), 0.1 * s), 0.06))  # gash across the brow
    return body, det, P


def hair_ops(J, seed):
    """Sparse, straggly hair: thin matted strands rooted at the crown and lying on the bare scalp, combed
    back and down the sides and the back, receding from the brow, every third one trailing down onto the
    nape; the strands are half sunk into the scalp and sink in at both ends. FDM: every other strand,
    thicker."""
    s, C, R = J["hs"], J["head"], J["Rh"]
    cc, cr = V3(0, 0.3, 0.2), V3(1.76, 2.15, 2.1) + 0.08
    rng = np.random.default_rng(seed)
    r0 = config.fdm_pick(0.27, 0.56)  # relief strands, half sunk in the scalp

    def on(lon, lat):  # point on the scalp; lon 0 at the back, positive toward +X (the figure's left)
        lo, la = math.radians(lon), math.radians(lat)
        return C + R @ ((cc + cr * V3(math.cos(la) * math.sin(lo), math.cos(la) * math.cos(lo), math.sin(la))) * s)
    ops = []
    locks = [(lon, 1.0 if k % 3 == 1 else 0.0) for k, lon in enumerate(range(-105, 106, 15))]
    if config.FDM:
        locks = locks[::2]
    for lon0, hang in locks:
        lat0 = rng.uniform(55, 72)
        lat1 = -24 if hang > 0 else rng.uniform(2, 16)
        drift = rng.uniform(-12, 12) + (6 if lon0 > 0 else -6)
        pts = [on(lon0 + drift * u * u, lat0 + (lat1 - lat0) * u) for u in np.linspace(0, 1, 5)]
        pts = [p + (p - C) / np.linalg.norm(p - C) * (config.fdm_pick(-0.24, -0.3) + config.fdm_pick(0.16, 0.24) * math.sin(math.pi * i / (len(pts) - 1)) ** 0.5) for i, p in enumerate(pts)]  # matted down, rooted at the crown, sinking at the tips
        ops += tube_ops(pts, r0 * 1.08, r0, k=0.15, n_per=3)
    return ops


# ------------------------------------------------------------------ hands and feet
def slack_hand_ops(W, fwd, palm, thumb_side, s=1.0, curl=(28, 34, 30), spread=0.18):
    """Bony hand hanging slack from the wrist W: fingers along fwd, curling toward `palm`; knuckles,
    finger joints, broken nails, tendons over the back; the thumb on the thumb_side (+1 / -1 along
    palm x fwd). Four fingers on resin, three thicker ones on FDM. Returns ops."""
    f_ = _n(fwd)
    pn = bk._perp(palm, f_)
    a_ = _n(np.cross(pn, f_))
    W = np.asarray(W, float)
    M = np.stack([a_, pn, f_], 1)
    ops = [("add", Ellipsoid(W + f_ * 0.85 * s, V3(0.82, config.fdm_pick(0.36, 0.5), 0.92) * s, M), 0.22)]  # palm
    ops.append(("add", Ellipsoid(W + f_ * 0.15 * s, V3(0.62, 0.42, 0.45) * s, M), 0.2))  # wrist
    nf = config.fdm_pick(4, 3)
    r0 = config.fdm_pick(0.21, 0.5) * s
    for k in range(nf):
        u = (k - (nf - 1) / 2) / ((nf - 1) / 2)  # -1 .. 1 across the hand
        x = u * 0.62 * s
        kn = W + f_ * 1.62 * s + a_ * x - pn * 0.08 * s
        ops.append(("add", Sphere(kn - pn * 0.06 * s, rf(r0 * 1.3)), 0.08))  # knuckle
        if not config.FDM:
            ops.append(("add", Cone(W + f_ * 0.45 * s + a_ * x * 0.45 - pn * 0.3 * s, kn - pn * 0.18 * s, rf(0.1), rf(0.13)), 0.08))  # tendon
        mid = 1.0 - 0.12 * abs(u + 0.15)
        lens = np.array((0.82, 0.55, 0.42)) * mid * s
        d0 = _n(f_ + a_ * u * spread)
        prev, ang = kn, 0.0
        for j, (ln, cu) in enumerate(zip(lens, curl)):
            ang += math.radians(cu * (1 + 0.15 * u * thumb_side))
            dj = _n(d0 * math.cos(ang) + pn * math.sin(ang))
            p = prev + dj * ln
            ops.append(("add", Cone(prev, p, rf(r0 * (1.0 - 0.06 * j)), rf(r0 * (0.94 - 0.06 * j))), 0.05))
            if j < 2:
                ops.append(("add", Sphere(p, rf(r0 * 1.1)), 0.04))  # knobbly joint
            prev = p
        ops.append(("add", Cone(prev, prev + dj * 0.2 * s, rf(r0 * 0.85), _tip(0.12)), 0.03))  # broken nail
    tb = W + f_ * 0.45 * s + a_ * thumb_side * 0.62 * s + pn * 0.12 * s
    t1 = tb + _n(f_ * 0.7 + a_ * thumb_side * 0.45 + pn * 0.45) * 0.75 * s
    t2 = t1 + _n(f_ * 0.8 + a_ * thumb_side * 0.05 + pn * 0.6) * 0.6 * s
    rt = config.fdm_pick(0.27, 0.52) * s
    ops += [("add", Ellipsoid(tb, V3(0.36, 0.34, 0.5) * s, M), 0.15), ("add", Cone(tb, t1, rf(rt * 1.1), rf(rt)), 0.12),
            ("add", Sphere(t1, rf(rt * 1.05)), 0.05), ("add", Cone(t1, t2, rf(rt), rf(rt * 0.85)), 0.05)]
    return ops


def bony_foot_ops(A, d, up, medial_sign, curl=0.0):
    """Bare, bony foot: d from heel to toes, up the dorsum normal; sole 1.05 below the ankle. curl (0..1)
    bends the toes under. Returns (ops, toe tip point)."""
    M = _basis(d, up)  # columns: side, up, along
    a_, b_, f_ = M[:, 0], M[:, 1], M[:, 2]
    A = np.asarray(A, float)
    sole = A - b_ * 1.05
    ops = [("add", Sphere(A, 0.6), 0.2)]
    ops.append(("add", Ellipsoid(sole - f_ * 0.35 + b_ * 0.52, (0.58, 0.55, 0.72), M), 0.35))  # heel
    ops.append(("add", Cone(A - f_ * 0.5 + b_ * 1.2, sole - f_ * 0.62 + b_ * 0.62, 0.3, 0.36), 0.2))  # Achilles tendon
    ops.append(("add", Ellipsoid(sole + f_ * 1.2 + b_ * 0.45, (0.8, 0.42, 1.45), M), 0.45))  # narrow foot
    ops.append(("add", Ellipsoid(sole + f_ * 2.15 + a_ * 0.12 * medial_sign + b_ * 0.38, (0.98, 0.36, 0.5), M), 0.3))  # ball
    for sx in (-1, 1):
        ops.append(("add", Sphere(A + a_ * sx * 0.55 - b_ * 0.1 + f_ * 0.05 * sx, 0.32), 0.15))  # ankle bones
    toes = [(0.66, 0.42, 0.62), (0.25, 0.35, 0.58), (-0.1, 0.34, 0.52), (-0.43, 0.34, 0.46), (-0.74, 0.34, 0.4)]
    tips = []
    for x, r, ln in toes:
        x = x * medial_sign
        p0 = sole + f_ * 2.3 + a_ * x * 0.85 + b_ * 0.55
        p1 = p0 + f_ * ln + a_ * x * 0.18 + b_ * (0.2 - 0.3 * curl)  # raised knuckle
        dn = _n(f_ * (1 - 0.7 * curl) - b_ * (0.55 + 0.9 * curl))
        p2 = p1 + dn * (ln * 0.85)
        ops.append(("add", Cone(sole + f_ * 1.2 + a_ * x * 0.45 + b_ * 0.72, p0 + b_ * 0.12, rf(0.2), rf(0.24)), 0.15))  # metatarsal
        ops.append(("add", Cone(p0, p1, rf(r), rf(r * 0.95)), 0.1))
        ops.append(("add", Sphere(p1 + b_ * 0.05, rf(r * 1.02)), 0.06))  # knobbly joint
        ops.append(("add", Cone(p1, p2, rf(r * 0.95), rf(r * 0.85)), 0.06))
        ops.append(("sub", Sphere(p2 + b_ * rf(r) * 0.95 + dn * 0.06, r * 0.4), 0.03))  # broken nail
        tips.append(p2)
    for x in (() if config.FDM else (0.45, 0.08, -0.27, -0.59)):  # shallow clefts between the toes, on the dorsum
        x = x * medial_sign
        g0 = sole + f_ * 2.35 + a_ * x * 0.85 + b_ * 0.95
        ops.append(("sub", Cone(g0, g0 + f_ * 1.1 + a_ * x * 0.15 - b_ * 0.4, 0.09), 0.04))
    return ops, np.mean(tips, 0)


# ------------------------------------------------------------------ cloth
def _ang(th):
    return (th + np.pi) % (2 * np.pi) - np.pi


class Shirt(Func):
    """Loose shirt: cloth grown over the chest, shoulders and back (bridging the hollows), and from the
    pectorals down a hanging part lofted to a ragged hem round the hips, so the cloth falls clear of the
    sunken belly in vertical folds. Below the hem hang tongues (resin only), each a cloth-thick shell
    rather than a wedge through the body. Minus the collar opening and ragged holes."""

    def __init__(self, parts, t, top, bot, holes, neck, seed):
        self.parts, self.t, self.holes, self.neck = list(parts), float(t), list(holes), neck
        self.za, self.ca, self.ra = top  # top section: height, centre (x, y), radii (x, y)
        self.zb, self.cb, self.rb = bot  # hem section
        self.t_tongue = config.fdm_pick(1.0, 1.3)
        self.nh, self.nj, self.nf = Noise2(1.0, seed), Noise2(1.0, seed + 1), Noise2(1.0, seed + 2)
        rng = np.random.default_rng(seed)
        self.harm = [(n, rng.uniform(0, 2 * math.pi), rng.uniform(0.5, 1.0) / (1 + 0.08 * n)) for n in (5, 7, 9, 12)]
        self.hn = sum(a for _n_, _p, a in self.harm) * 0.6
        # tongues: (angle from the front toward +X, half width rad, drop mm)
        self.tongues = ((-2.5, 0.26, 1.6), (-1.55, 0.24, 1.1), (-0.45, 0.26, 1.3), (1.4, 0.28, 1.7),
                        (2.2, 0.24, 1.2), (2.95, 0.26, 1.5))
        if config.FDM:  # no tongues: each tongue edge is a free cloth edge, too thin to slice
            self.tongues = ()
        self.edge_k = config.fdm_pick(0.2, 0.32)
        los, his = zip(*[p.bbox() for p in self.parts])
        r = max(self.rb) + 1.5
        lo = np.minimum(np.min(los, 0) - t - 0.3, V3(self.cb[0] - r, self.cb[1] - r, self.zb - 3.0))
        hi = np.max(his, 0) + t + 0.3
        super().__init__(self._d, lo, hi)

    def rip(self, th):
        return np.tanh(1.3 * sum(a * np.sin(n * th + p) for n, p, a in self.harm) / self.hn) / math.tanh(1.3)

    def hem(self, th, tongues=True):
        c, s = np.cos(th), np.sin(th)
        z = self.zb + 0.45 * self.nh(c * 1.6 + 3.0, s * 1.6 + 3.0) + 0.25 * self.rip(th)
        for t0, w, drop in (self.tongues if tongues else ()):
            z = z - drop * _smoothstep(1.0, 0.25, np.abs(_ang(th - t0)) / w)
        return z + config.fdm_pick(0.05, 0.0) * self.nj(c * 4.0, s * 4.0)  # torn edge (FDM: shards)

    def _d(self, X, Y, Z):
        d = None
        for p in self.parts:
            v = p(X, Y, Z)
            d = v if d is None else smin(d, v, 1.1)
        d = d - self.t
        # hanging part
        u = np.clip((self.za - Z) / (self.za - self.zb), 0.0, 1.25)
        cx = self.ca[0] + (self.cb[0] - self.ca[0]) * u
        cy = self.ca[1] + (self.cb[1] - self.ca[1]) * u
        rx = self.ra[0] + (self.rb[0] - self.ra[0]) * u
        ry = self.ra[1] + (self.rb[1] - self.ra[1]) * u
        dx, dy = X - cx, Y - cy
        th = np.arctan2(dx, -dy)
        r0 = 1.0 / np.sqrt((np.sin(th) / rx) ** 2 + (np.cos(th) / ry) ** 2)
        rc = r0 + 0.55 * (0.15 + 0.85 * np.minimum(u, 1.0) ** 1.2) * self.rip(th + 0.15 * u)
        rho = np.sqrt(dx * dx + dy * dy)
        dr = (rho - rc) * 0.75
        e = 0.01
        hang = None
        for tg in (False, True):  # the tongues are cloth-thick shells hanging below the main hem
            dh = (self.hem(th + e, tg) - self.hem(th - e, tg)) / (2 * e) / np.maximum(rho, 0.5)
            dhem = (self.hem(th, tg) - Z) / np.sqrt(1.0 + dh * dh)
            v = np.maximum(dr, dhem)
            if tg:
                v = smax(v, -(dr + self.t_tongue), self.edge_k)
            hang = v if hang is None else np.minimum(hang, v)
        hang = smax(hang, Z - self.za, 1.0)
        d = smin(d, hang, 1.0)
        d = smax(d, -self.neck(X, Y, Z), self.edge_k)
        for h in self.holes:
            d = smax(d, -h(X, Y, Z), self.edge_k)
        return d


class Tube(Func):
    """Loose cloth tube (sleeve or trouser leg) round the polyline axis pts with radii rs, smoothly joined
    to the `extra` prims (a sag under the arm, the seat), grown by t, cut off where the axial distance
    from pts[0] passes a ragged hem (L + noise + tongues), and pierced by holes. The cuff is either open
    on resin (a mouth of depth `mouth`, the cloth standing off the limb inside) or, with `gather`,
    drawn in toward the limb at the hem so it does not end in a wide, thin ledge."""

    def __init__(self, pts, rs, L, t, seed, holes=(), tongues=(), mouth=1.6, keep=None, extra=(), gather=0.0):
        self.pts = [np.asarray(p, float) for p in pts]
        self.rs, self.L, self.t = list(rs), float(L), float(t)
        self.holes, self.tongues, self.mouth, self.keep = list(holes), list(tongues), mouth, keep
        self.gather = gather
        self.cones = [Cone(a, b, ra, rb) for a, b, ra, rb in zip(self.pts[:-1], self.pts[1:], self.rs[:-1], self.rs[1:])]
        self.cones += [Sphere(p, r) for p, r in zip(self.pts[1:-1], self.rs[1:-1])]
        self.extra = list(extra)
        self.n1, self.n2 = Noise3(0.9, seed), Noise3(0.35, seed + 1)
        segs = [np.linalg.norm(b - a) for a, b in zip(self.pts[:-1], self.pts[1:])]
        self.cum = np.concatenate([[0], np.cumsum(segs)])
        self.edge_k = config.fdm_pick(0.2, 0.32)
        los, his = zip(*[p.bbox() for p in self.cones + self.extra])
        m = 1.5
        super().__init__(self._d, np.min(los, 0) - m, np.max(his, 0) + m)

    def axial(self, X, Y, Z):
        """Arc length along the axis of its nearest point (extrapolated past both ends)."""
        best, s_out = None, None
        last = len(self.pts) - 2
        for i, (a, b) in enumerate(zip(self.pts[:-1], self.pts[1:])):
            ab = b - a
            L2 = ab @ ab
            t_raw = ((X - a[0]) * ab[0] + (Y - a[1]) * ab[1] + (Z - a[2]) * ab[2]) / L2
            t = np.clip(t_raw, 0.0 if i > 0 else -np.inf, 1.0 if i < last else np.inf)
            px, py, pz = a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t
            dd = (X - px) ** 2 + (Y - py) ** 2 + (Z - pz) ** 2
            sv = self.cum[i] + t * np.sqrt(L2)
            if best is None:
                best, s_out = dd, sv
            else:
                m = dd < best
                best, s_out = np.where(m, dd, best), np.where(m, sv, s_out)
        return s_out

    def _d(self, X, Y, Z):
        d = None
        for p in self.cones + self.extra:
            v = p(X, Y, Z)
            d = v if d is None else smin(d, v, 0.5)
        d = d - self.t
        sv = self.axial(X, Y, Z)
        hem = self.L + 0.4 * self.n1(X, Y, Z) + config.fdm_pick(0.08, 0.0) * self.n2(X, Y, Z)
        for c, w, drop in self.tongues:  # tongues: (centre point, half width, extra length)
            dd = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2 + (Z - c[2]) ** 2)
            hem = hem + drop * _smoothstep(w, 0.3 * w, dd)
        if self.gather > 0 and (config.FDM or not self.mouth):  # no open cuff: drawn in toward the limb at the hem
            d = d + self.gather * _smoothstep(self.L - 1.8, self.L + 0.3, sv)
        d = smax(d, sv - hem, self.edge_k)
        if self.keep is not None:
            d = smax(d, self.keep(X, Y, Z), self.edge_k)
        if self.mouth and not config.FDM:  # open cuff: the cloth stands off the limb inside
            inner = None
            for p in self.cones:
                v = p(X, Y, Z)
                inner = v if inner is None else smin(inner, v, 0.5)
            cav = smax(inner + config.fdm_pick(0.88, 1.1) - self.t, (self.L - self.mouth) - sv, 0.3)
            d = smax(d, -cav, 0.12)
        for h in self.holes:
            d = smax(d, -h(X, Y, Z), self.edge_k)
        return d


# ------------------------------------------------------------------ model
def build(seed=62):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.08)
    p, (Al, dl, upl) = pose(H)
    J = solve_pose(p)
    s = J["s"]
    nh = Noise3(0.45, seed + 3)
    nf = Noise3(0.22, seed + 4)
    rag = lambda X, Y, Z_: 0.17 * nh(X, Y, Z_) + 0.08 * nf(X, Y, Z_)
    rag_soft = lambda X, Y, Z_: 0.15 * nh(X, Y, Z_)  # wounds in flesh: no fine fray, which leaves slivers on a curved rim
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)
    # ---- body
    ops, tparts = torso_ops(J)
    for sx in (-1, 1):
        ops += arm_ops(J, sx)
        ops += leg_ops(J, sx)
    hb, hd, P = head_ops(J, rag=rag_soft)
    ops += hb
    fr, _ = bony_foot_ops(J[("ankle", -1)], (-0.12, -1.0, 0.0), (0, 0, 1), medial_sign=1)
    fl, toe_l = bony_foot_ops(J[("ankle", 1)], dl, upl, medial_sign=-1, curl=config.fdm_pick(0.75, 0.4))
    ops += fr + fl
    hands = []
    for sx, droop, cu in ((-1, 0.75, (16, 24, 20)), (1, 1.0, (22, 30, 26))):
        W, E = J[("wrist", sx)], J[("elbow", sx)]
        fa = _n(W - E)
        fwd = _n(fa - V3(0, 0, droop))  # the wrist hangs slack
        palm = _n(V3(0, 0, -1) - fwd * (-fwd[2]) + fa * 0.3)
        hands += slack_hand_ops(W, fwd, palm, thumb_side=sx, s=1.12, curl=cu, spread=0.3)
    # ---- cloth
    tc = config.fdm_pick(0.42, 0.62)
    Sh = {sx: J[("sh", sx)] for sx in (-1, 1)}
    El = {sx: J[("elbow", sx)] for sx in (-1, 1)}
    holes = [Displace(Ellipsoid(Pc((1.65, -1.95, -0.45)), V3(1.3, 1.6, 1.55) * s, Rc), rag, 0.25)]  # ripped away over the left ribs
    if not config.FDM:  # the rip down the back and a small hole: their rims would be slivers at FDM thickness
        holes += [Displace(Ellipsoid(Pc((-0.4, 1.9, -1.1)), V3(0.85, 1.4, 1.65) * s, Rc @ rot_matrix(0, 14, 0)), rag, 0.25),
                  Displace(Sphere(Pc((-1.1, -2.1, 1.3)), 0.5), rag, 0.25)]
    neck_cut = Displace(Cone(Pc((0.05, -0.1, 2.2)), J["neck"] + Rc @ V3(0, -0.1, 2.5) * s, 0.9, 0.85), rag_soft, 0.15)  # torn collar
    zt = J["chest"][2] + 0.6
    zh = J["pelvis"][2] - 1.0
    ca, cb = Pc((0, -0.05, 0.5)), Pp((0, 0.0, -0.3)) + V3(0, -0.3, 0)
    shirt = Shirt(tparts, tc, (zt, ca[:2], (3.05, 2.35)), (zh, cb[:2], (3.7, 3.05)),
                  holes, neck_cut, seed)
    sleeves = []
    for sx, frac, tng in ((-1, 1.05, 0.9), (1, 0.42, 1.2)):
        S, E = Sh[sx], El[sx]
        W = J[("wrist", sx)]
        L = np.linalg.norm(E - S)
        down = V3(0, 0, -1)
        pts = [S - (E - S) * 0.12, E, E + (W - E) * 0.35] if frac > 1 else [S - (E - S) * 0.12, S + (E - S) * 0.8]
        rs = [0.9, 1.0, 1.02] if frac > 1 else [0.9, 1.05]
        sag = Ellipsoid(S + (E - S) * min(frac, 0.9) * 0.6 + down * 0.45, V3(0.7, 0.6, 1.3) * (1.0 if frac > 1 else 0.8), _basis(E - S, down))
        tongue = [(S + (E - S) * frac * 0.95 + down * 0.9 + _n(E - S) * 0.2, 0.9, tng)]
        sleeves.append(Tube(pts, rs, L * 0.12 + L * frac, 0.0, seed + 20 + sx, tongues=tongue, mouth=1.4 if frac > 1 else 0.0, gather=0.3,
                            extra=[sag, Sphere(S, 0.72)]))
    # trousers: loose legs from a sagging seat, ragged calf-length hems, the left knee torn through
    Kl, Al_ = J[("knee", 1)], J[("ankle", 1)]
    kfront = bk._perp(J[("toe", 1)], Al_ - Kl)
    knee_hole = Displace(Ellipsoid(Kl + kfront * 1.25, V3(0.8, 1.0, 1.1), _basis(kfront, (1, 0, 0))), rag, 0.25)
    legs_tr = []
    for sx, hem_frac in ((-1, 0.62), (1, 0.42)):
        Hp, K, A = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        top = Hp + V3(0, 0, 1.4) - V3(sx * 0.3, 0, 0)
        pts = [top, K, A]
        L = np.linalg.norm(K - top) + np.linalg.norm(A - K) * hem_frac
        back = bk._perp(-J[("toe", sx)], A - K)
        tng = [(K + (A - K) * (hem_frac + 0.05) + back * 1.2, 1.0, 1.0),
               (K + (A - K) * (hem_frac + 0.05) - back * 1.0 + V3(sx, 0, 0) * 0.8, 0.8, 0.7)]
        hl = [knee_hole] if sx == 1 else []
        seat = Ellipsoid(Pp((sx * 1.2, 0.5, -0.9)), V3(1.45, 1.35, 1.6) * s, Rp)
        legs_tr.append(Tube(pts, [2.0, 1.6, 1.8], L, 0.0, seed + 30 + sx, holes=hl, tongues=tng, mouth=0.0, gather=0.75,
                            extra=[seat, Ellipsoid(Pp((0, 0.15, 0.45)), V3(2.8, 1.95, 1.9) * s, Rp)],
                            keep=(lambda zc: lambda X, Y, Z_: Z_ - zc)(J["pelvis"][2] + 1.8)))
    # the trouser waist bunched under the shirt, so the shirt hem stands off it as a cloth-thick step
    ops.append(("add", Ellipsoid((shirt.cb[0], shirt.cb[1], shirt.zb + 0.2), (shirt.rb[0] - config.fdm_pick(0.65, 1.05), shirt.rb[1] - config.fdm_pick(0.65, 1.05), 1.8)), 0.6))
    # ---- field
    allops = ops + hd + hands + [("add", shirt, 0)] + [("add", q, 0) for q in sleeves + legs_tr]
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.5, np.max(his, 0) + 1.5
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.0)
        f.apply(q, op, k)
    ribs = bone_details(f, J)
    # bare ribs in a wound on the left chest, where the shirt is ripped away
    wound_c = Pc((1.65, -2.0, -0.3))
    f.sub(Ellipsoid(wound_c, V3(0.75, 0.6, 1.0), Rc @ rot_matrix(0, 0, 25)), k=0.25)
    for op, q, k in ribs:
        if op != "add":
            continue
        for c in getattr(q, "segs", [q]):  # undead.Tube is one primitive over its cone segments
            lo_, hi_ = c.bbox()
            if np.all(hi_ > wound_c - 1.2) and np.all(lo_ < wound_c + 1.2):
                f.apply(Cone(c.a, c.b, c.ra, c.rb), "add", 0.05)
    # skin: fine wrinkling
    idx = np.nonzero(np.abs(f.d) < 0.5)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA, nB = Noise3(1.1, seed), Noise3(0.35, seed + 1)
    f.d[idx] = (f.d[idx] + 0.07 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2]) + 0.03 * nB(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    for op, q, k in hd:
        f.apply(q, op, k)
    for op, q, k in (hair_ops(J, seed) if not __import__("os").environ.get("ZNOHAIR") else []):
        f.apply(q, op, k)
    # wounds: bite on the right side of the neck, torn left forearm baring the ulna
    if not config.FDM:
        nb = J["neck"] + Rc @ V3(-0.75, -0.55, 0.9) * s
        f.sub(Displace(Ellipsoid(nb, (0.4, 0.5, 0.6), rot_matrix(-30, 0, 20)), rag_soft, 0.15), k=0.15)
    E1, W1 = El[1], J[("wrist", 1)]
    fa1 = _n(W1 - E1)
    top1 = _n(V3(0, 0, 1) - fa1 * fa1[2])
    fw_c = E1 + (W1 - E1) * 0.42 + top1 * 0.55
    f.sub(Ellipsoid(fw_c, (0.36, 0.4, 0.85), _basis(W1 - E1, top1)), k=0.2)
    f.add(Cone(E1 + (W1 - E1) * 0.2 + top1 * 0.35, E1 + (W1 - E1) * 0.66 + top1 * 0.32, rf(0.26)), k=0.06)
    # ---- cloth
    f.add(shirt, k=0.08)
    for q in sleeves:
        f.add(q, k=0.1)
    for q in legs_tr:
        f.add(q, k=0.1)
    cloth_folds(f, J, holes)
    # torn flap of the knee hole, peeled down over the shin
    shin_d = _n(Al_ - Kl)
    fb = Kl + kfront * 1.25 + shin_d * 0.9
    tstrip = config.fdm_pick(0.78, 1.1)
    f.add(FlatCone(fb, fb + shin_d * 1.2 + kfront * 0.35, 0.7, 0.5, tstrip + config.fdm_pick(0.12, 0.0), side=np.cross(kfront, shin_d), rr=0.2), k=0.1)
    # strip hanging from the torn left sleeve stump
    S1 = Sh[1]
    sb = S1 + (El[1] - S1) * 0.5 + V3(0.3, 0.2, -1.1)
    f.add(FlatCone(sb, sb + V3(0.1, 0.2, -1.4), config.fdm_pick(0.7, 0.8), config.fdm_pick(0.48, 0.6), tstrip,
                   side=_n(El[1] - S1), rr=0.2), k=0.12)
    # cloth surface: a soft crumple (away from the face)
    idx = np.nonzero(np.abs(f.d) < 0.4)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nC = Noise3(1.5, seed + 9)
    wface = np.clip((np.linalg.norm(Pk - J["head"], axis=1) - 3.0) / 0.8, 0.0, 1.0)
    f.d[idx] = (f.d[idx] + 0.04 * wface * nC(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    for op, q, k in hands:
        f.apply(q, op, k)
    # ---- dirt ridges along the furrow left by the dragging foot
    fur0 = toe_l.copy()
    fur1 = np.array([toe_l[0] + 0.25, 10.2, 0.0])
    for sx in (-1, 1):
        for t0, t1 in ((0.0, 0.35), (0.35, 0.7), (0.7, 1.0)):
            a = fur0 + (fur1 - fur0) * t0
            b = fur0 + (fur1 - fur0) * t1
            a = np.array([a[0] + sx * 0.98, a[1], H + 0.12])  # clear of the furrow (r = 0.55), so no lip overhangs it
            b = np.array([b[0] + sx * 0.98, b[1], H + 0.12])
            f.add(Cone(a, b, 0.36 - 0.08 * t0, 0.36 - 0.08 * t1), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    top = f.surface_point(J["head"], (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "earth", seed=seed)
    L = float(np.linalg.norm(fur1[:2] - fur0[:2]))
    ang = math.degrees(math.atan2(fur1[0] - fur0[0], fur1[1] - fur0[1]))
    groove = Manifold.cylinder(L, 0.55, 0.42, config.seg(32)).rotate((-90, 0, 0)).rotate((0, 0, -ang)) \
        .translate((float(fur0[0]), float(fur0[1]), H + 0.22))
    base = base - groove
    return base + m_body


def cloth_folds(f, J, holes):
    """Folds laid on the cloth: tension folds pulled from the shoulder blades toward the reaching arms,
    catenary sag folds across the chest under the collar, sleeve folds bunched at the armpit and the
    elbow, diagonal drape folds on the thighs, compression folds at the knees and drape down the shins."""
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    gw = config.fdm_pick(1.0, 1.35)
    c = J["chest"]

    def clear(q):
        return all(float(hh(*[np.array([v]) for v in q])[0]) > 0.35 for hh in holes)

    def path(centres, dirs, r0, r1, k=0.2, op="sub", out=-0.12, t_max=6.0):
        """fold_path over the runs of points that land on cloth (not inside a hole)."""
        run = []
        for q, d in list(zip(centres, dirs)) + [(None, None)]:
            sp = None if q is None else f.surface_point(q, d, t_max=t_max)
            if sp is not None and clear(sp):
                run.append((q, d))
                continue
            if len(run) >= 3:
                fold_path(f, [a for a, _b in run], [b for _a, b in run], r0, r1, k, op=op, out=out, t_max=t_max)
            run = []
    # catenary sag folds across the chest (between the arms), hanging lowest at the middle
    for z0, sag in ((1.5, 0.8),):
        xs = np.linspace(-2.2, 2.2, 7)
        cs = [c + Rc @ V3(x, 0.2, z0 - sag * (1 - (x / 2.2) ** 2)) for x in xs]
        ds = [Rc @ _n(V3(0.35 * x / 2.2, -1, 0)) for x in xs]
        path(cs, ds, 0.3 * gw, 0.36 * gw, k=0.25, out=0.0)
    # tension folds on the back, from the shoulder blades out toward the reaching arms
    for sx in (-1, 1):
        for z0, z1 in ((1.1, 1.0), (-0.1, 0.5)):
            ts = np.linspace(0, 1, 6)
            cs = [c + Rc @ V3(sx * (0.6 + 2.5 * t), 0.4, z0 + (z1 - z0) * t) for t in ts]
            ds = [Rc @ _n(V3(sx * 0.6 * t, 1, 0.1)) for t in ts]
            path(cs, ds, 0.22 * gw, 0.34 * gw, k=0.2, out=-0.05)
    # sleeves: folds bunched round the armpit and over the shoulder
    for sx in (-1, 1):
        S, E = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(E - S)
        u = _n(V3(0, 0, -1) - ax * (-ax[2]))
        v = np.cross(ax, u)
        for t0, a0, a1 in ((1.1, -70, 70), (1.9, -60, 80), (2.7, -80, 60)):
            if sx == 1 and t0 > 2.0:
                continue
            angs = np.radians(np.linspace(a0, a1, 6))
            cs = [S + ax * (t0 + 0.25 * math.sin(a)) for a in angs]
            ds = [u * math.cos(a) + v * math.sin(a) * sx for a in angs]
            path(cs, ds, 0.24 * gw, 0.24 * gw, k=0.15, t_max=3.0)
    # trousers
    for sx in (-1, 1):
        Hp, K, A = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        dth, dsh = _n(K - Hp), _n(A - K)
        fw = bk._perp(J[("toe", sx)], dth)
        side = _n(np.cross(dth, fw)) * sx
        # diagonal drape folds on the front of the thigh, from the crotch out toward the knee
        for t0, t1, o0, o1 in ((0.15, 0.6, -0.7, 0.6), (0.35, 0.85, -0.8, 0.4)):
            ts = np.linspace(0, 1, 6)
            cs = [Hp + (K - Hp) * (t0 + (t1 - t0) * t) for t in ts]
            ds = [_n(fw + side * (o0 + (o1 - o0) * t)) for t in ts]
            path(cs, ds, 0.26 * gw, 0.4 * gw, k=0.2)
        # compression folds behind and over the knee
        fs = bk._perp(J[("toe", sx)], dsh)
        for t0, base_d, a0, a1 in ((-0.9, -fw, -70, 70), (0.6, -fs, -60, 70)):
            axv = dth if t0 < 0 else dsh
            u = bk._perp(base_d, axv)
            v = np.cross(axv, u)
            angs = np.radians(np.linspace(a0, a1, 6))
            cs = [K + axv * (t0 + 0.2 * math.sin(2 * a)) for a in angs]
            ds = [u * math.cos(a) + v * math.sin(a) for a in angs]
            path(cs, ds, 0.26 * gw, 0.26 * gw, k=0.15, t_max=3.5)
        # vertical drape folds down the shin to the hem
        for az in (-85, -30, 25, 75, 135):
            u = bk._perp(fs, dsh)
            v = np.cross(dsh, u)
            d = u * math.cos(math.radians(az)) + v * math.sin(math.radians(az)) * sx
            cs = [K + dsh * t for t in np.linspace(1.0, 3.8, 6)]
            path(cs, [d] * 6, 0.24 * gw, 0.38 * gw, k=0.18, t_max=3.5)


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/zombie.py",
#  "items": [
#   {"id": "detail:zombie", "name": "Zombie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/zombie.jpg", "hp": 22, "armor_class": 8, "challenge": 0.25, "stat_block": "Zombie (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "jungle", "urban"],
#     "features": ["barefoot", "claws", "hunched", "rags", "rot"],
#     "immunity": ["poison"],
#     "pose": ["shambling"],
#     "race": ["zombie"],
#     "role": ["monster"]}}
#  ]}
# ///
