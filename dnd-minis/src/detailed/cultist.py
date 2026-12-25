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
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Prim, Sphere, rot_matrix
from detailed.canine import _basis, _n
from detailed.biped import grad, lerp, rope_ops, tube
from detailed.human import Blade, Diff, Union, solve_pose, surface_ring, torso_ops
from detailed import bandit_kit as bk
from detailed.goblin_boss import Disc

META = {"name": "Cultist", "diam": 25.0, "size": "M", "height": 31.0, "color": (120, 108, 116)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "cultist", "weapons": ["sickle"],
        "gear": ["book", "rope belt", "amulet"], "armor": "none", "features": ["hood", "robe"], "pose": "standing"}
INFO = {}
CROWN = 29.6  # skull crown above the base top; the hood rises about 1 mm higher
HOOD_OC, HOOD_ORAD = np.array([0, -3.0, -0.6]), np.array([1.5, 1.75, 1.95])  # face opening of the hood (head-local)
V3 = lambda *a: np.array(a, float)
# deep robe folds (angle from the front toward +X, amplitude, half width; negative: a valley)
ROBE_DEEP = ((-0.62, 0.85, 0.2), (-0.95, -0.75, 0.13), (0.62, 0.8, 0.22), (1.0, -0.7, 0.12), (1.35, 0.55, 0.12),
             (1.55, -0.8, 0.11), (1.9, 0.95, 0.22), (2.35, -0.75, 0.15), (-1.35, -0.8, 0.11), (-1.75, 0.9, 0.24),
             (-2.3, -0.75, 0.14), (2.95, 0.7, 0.25), (-2.85, -0.55, 0.12))


# ------------------------------------------------------------------ head (kept for the Beggar)
def head_ops(c, R):
    """Face and skull (local -Y forward). Returns ops."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    E = lambda q, rad: Ellipsoid(P(q), rad, R)
    rf = config.r_feature
    ops = [("add", E((0, 0.2, 0.1), (1.7, 2.0, 2.15)), 0.0),  # cranium
           ("add", E((0, -1.15, -1.0), (1.2, 1.0, 1.2)), 0.45),  # face and jaw
           ("add", E((0, -1.7, 0.38), (1.3, 0.45, 0.4)), 0.3),  # brow ridge
           ("add", E((0, -1.65, -1.75), (0.62, 0.55, 0.5)), 0.35),  # pointed chin
           ("add", Cone(P((0, -1.85, 0.25)), P((0, -2.3, -0.6)), 0.24, 0.36), 0.2)]  # long nose
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.95, -1.35, -0.35), (0.42, 0.45, 0.32)), 0.25))  # cheekbones
        ops.append(("sub", Sphere(P((sx * 0.95, -1.55, -1.0)), 0.42), 0.3))  # hollow cheeks
        ops.append(("sub", Sphere(P((sx * 0.58, -1.95, -0.05)), 0.4), 0.12))  # eye sockets
        ops.append(("add", Sphere(P((sx * 0.58, -1.74, -0.06)), 0.29), 0.04))  # eyeballs
        ops.append(("add", Ellipsoid(P((sx * 0.58, -1.86, 0.17)), (0.38, 0.2, 0.13), R), 0.07))  # upper lids
        ops.append(("add", Cone(P((sx * 0.12, -2.08, 0.28)), P((sx * 1.05, -1.82, 0.62)), rf(0.17)), 0.1))  # furrowed brows
        ops.append(("sub", Cone(P((sx * 0.18, -1.9, -0.7)), P((sx * 0.75, -1.75, -1.3)), 0.07), 0.05))  # nasolabial lines
    ops.append(("sub", Cone(P((-0.45, -2.0, -1.12)), P((0.45, -2.0, -1.12)), 0.09), 0.05))  # thin mouth
    ops.append(("sub", Cone(P((0, -2.12, 0.18)), P((0, -2.02, 0.55)), 0.07), 0.04))  # frown crease
    return ops




# ------------------------------------------------------------------ robe
class Robe(Prim):
    """Solid hanging robe skirt round the vertical axis through c, from z_top down to a hem at z_bot.
    Elliptical section (rx, ry) widening by `flare` per mm of depth plus a `bell` toward the hem; long
    vertical folds (a seeded sum of integer harmonics, drifting slightly with depth) whose depth grows
    toward the hem; the hem follows the folds (`hem_amp`), carries a rolled edge (`bead`) and lifts at
    the front (`lift`, half width `lift_w` radians) where it breaks over the feet. `deep`: a few
    individual folds (angle, amplitude, half width in radians; negative amplitude for a valley) laid over
    the harmonics, so some folds are deep and others shallow; `bunch`: cloth gathered just under the
    belt, a short band of fine radial puckers bulging out."""

    def __init__(self, c, rx, ry, z_top, z_bot, flare=0.12, bell=0.6, amp=0.4, hem_amp=0.25, bead=0.18,
                 lift=0.0, lift_w=0.5, seed=0, harmonics=(4, 6, 7, 9, 11, 13, 17), yaw=0.0, deep=(), bunch=0.0):
        self.c = np.asarray(c, float)
        self.rx, self.ry, self.zt, self.zb = float(rx), float(ry), float(z_top), float(z_bot)
        self.flare, self.bell, self.amp, self.hem_amp, self.bead = flare, bell, amp, hem_amp, bead
        self.lift, self.lift_w, self.yaw = lift, lift_w, math.radians(yaw)
        rng = np.random.default_rng(seed)
        self.h = [(n, rng.uniform(0, 2 * math.pi), rng.uniform(0.5, 1.0) / (1.0 + 0.06 * n)) for n in harmonics]
        self.norm = sum(a for _n_, _p, a in self.h) * 0.55
        self.deep, self.bunch = list(deep), float(bunch)
        self.bp = rng.uniform(0, 2 * math.pi)

    def bbox(self):
        L = self.zt - self.zb
        r = max(self.rx, self.ry) + self.flare * L + self.bell + self.amp + self.bead + self.bunch + 0.6
        r += max([a for _t, a, _w in self.deep] + [0.0])
        return (np.array([self.c[0] - r, self.c[1] - r, self.zb - self.hem_amp - 0.5]),
                np.array([self.c[0] + r, self.c[1] + r, self.zt + 0.1]))

    def ripple(self, th, u):
        ph = th + 0.06 * u * np.sin(3 * th + 1.0)
        s = sum(a * np.sin(n * ph + p) for n, p, a in self.h) / self.norm
        return np.tanh(1.3 * s) / math.tanh(1.3)  # rounded ridges, narrower valleys

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - self.c[0], Y - self.c[1]
        th = np.arctan2(x, -y) - self.yaw  # 0 at the front (-Y), positive toward +X
        th = (th + np.pi) % (2 * np.pi) - np.pi
        L = self.zt - self.zb
        depth = np.clip(self.zt - Z, 0.0, None)
        u = np.clip(depth / L, 0.0, 1.0)
        grow = self.flare * depth + self.bell * u ** 3
        r0 = 1.0 / np.sqrt((np.sin(th) / (self.rx + grow)) ** 2 + (np.cos(th) / (self.ry + grow)) ** 2)
        rip = self.ripple(th, u)
        rc = r0 + self.amp * (0.12 + 0.88 * u ** 1.4) * rip
        for t0, a, w in self.deep:  # individual deep folds, growing toward the hem
            dth = (th - t0 + np.pi) % (2 * np.pi) - np.pi
            rc = rc + a * (0.08 + 0.92 * u ** 1.1) * np.exp(-(dth / w) ** 2)
        if self.bunch > 0:  # gathered under the belt
            rc = rc + self.bunch * np.exp(-((depth - 0.75) / 0.6) ** 2) * (0.45 + 0.55 * np.sin(15 * th + self.bp))
        zh = self.zb + self.hem_amp * rip + self.lift * np.exp(-(th / self.lift_w) ** 2)
        if self.bead > 0:  # rolled hem: a soft bead just above the hem line, a shallow groove above it
            rc = rc + self.bead * np.exp(-((Z - zh - 1.1 * self.bead) / (1.5 * self.bead)) ** 2)
            rc = rc - 0.35 * self.bead * np.exp(-((Z - zh - 3.6 * self.bead) / self.bead) ** 2)
        r = np.sqrt(x * x + y * y)
        d_r = (r - rc) * 0.6  # the folds steepen the field: keep it a lower bound
        d_z = np.maximum(Z - self.zt, zh - Z)
        return np.maximum(d_r, d_z)


# ------------------------------------------------------------------ hood and face
def gaunt_face_ops(J):
    """Naturalistic gaunt head (bandit kit) for inside the hood: hollow cheeks and temples, sunken
    eyes, a sharper chin. Returns (body ops, detail ops, P)."""
    hb, hd, P = bk.head_ops(J, hair=None, jaw=0.9, age=1.0, ears=False)
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    det = []
    for sx in (-1, 1):
        det.append(("sub", E((sx * 1.18, -1.72, -1.05), (0.42, 0.5, 0.5)), 0.35))  # hollow cheek under the cheekbone
        det.append(("sub", Sphere(P((sx * 0.62, -2.28, 0.05)), 0.26 * s), 0.12))  # sunken eye
        det.append(("sub", Cone(P((sx * 0.12, -2.38, 0.36)), P((sx * 0.6, -2.22, 0.5)), 0.06 * s), 0.04))  # frown line
    det.append(("sub", Cone(P((0, -2.4, 0.3)), P((0, -2.35, 0.62)), 0.06 * s), 0.04))  # vertical frown crease
    return hb, hd + det, P


def hood_ops(J):
    """Deep cloth hood (after the bandit hood): two panels sewn along a centre-back seam, loose over the
    skull and sagging behind it into a soft peak; a deep front brim that shadows the face; a rolled hem
    round the opening; a cowl falling onto the shoulders. Returns (ops, detail ops)."""
    s, R = J["hs"], J["Rh"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    up_w = V3(0, 0, 1)
    Rc, sc = J["Rc"], J["s"]
    fw = R @ V3(0, -1, 0)
    fw = _n(fw - up_w * (fw @ up_w))
    hc = J["head"]
    peak_tip = hc - fw * 4.1 * s - up_w * 0.35 * s  # slack cloth gathers into a peak that sags behind the head
    outer = Union([E((0, 0.45, 0.05), (2.5, 2.75, 2.3)),  # loose over the skull
                   E((0, -1.25, -0.35), (2.4, 1.95, 2.35)),  # deep brim
                   E((0, 0.1, -1.35), (2.75, 2.6, 1.7)),  # fuller round the jaw over the face
                   Cone(hc - fw * 1.1 * s + up_w * 1.05 * s, peak_tip, 1.4 * s, 0.5 * s),  # sagging peak
                   Cone(hc - fw * 0.55 * s + up_w * 0.2 * s, J["neck"] - fw * 0.35 * s - up_w * 1.2 * sc, 2.5 * s, 2.7 * sc),  # sides fall to the shoulders
                   Ellipsoid(J["neck"] + Rc @ (V3(0, 0.3, 0.1) * sc), V3(3.55, 2.95, 1.35) * sc, Rc)],  # cowl on the shoulders
                  k=0.8 * s)
    oc, orad = HOOD_OC, HOOD_ORAD
    opening = Union([E(oc, orad), Cone(P((0, -3.1, -1.7)), P((0, -3.6, -4.2)), 1.25 * s, 1.6 * s)], k=0.4 * s)  # open at the throat
    ops = [("add", Diff(outer, opening, 0.18 * s), 0.3)]
    det = []
    # centre-back seam over the crown to the peak
    seam = [P((0, 0.45 + 2.73 * math.sin(t), 0.05 + 2.28 * math.cos(t))) for t in np.linspace(0.2, 0.75, 5)] + \
           [hc - fw * 1.7 * s + up_w * 1.3 * s, peak_tip + up_w * 0.25 * s]
    for a, b in zip(seam[:-1], seam[1:]):
        det.append(("add", Cone(a, b, config.r_feature(0.13 * s)), 0.06 * s))
    # folds sagging from the peak and down the sides of the hood
    side = np.cross(fw, up_w)
    for sx in (-1, 1):
        det.append(("sub", Cone(hc - fw * 0.8 * s + up_w * 1.6 * s + side * sx * 1.0 * s, peak_tip + side * sx * 0.35 * s - up_w * 0.1 * s, 0.11 * s, 0.05 * s), 0.07 * s))
        det.append(("sub", Cone(hc - fw * 1.2 * s + side * sx * 2.05 * s, J["neck"] - fw * 1.0 * s + side * sx * 2.7 * sc - up_w * 0.8 * sc, 0.13 * s, 0.08 * s), 0.09 * s))
        det.append(("sub", Cone(hc + fw * 0.6 * s + side * sx * 2.2 * s + up_w * 0.3 * s, hc - fw * 0.6 * s + side * sx * 2.45 * s - up_w * 1.6 * s, 0.12 * s, 0.07 * s), 0.08 * s))
    return ops, det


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


def cloth_folds(f, J):
    """Soft cloth folds laid on the surface: radiating back from the hood opening over the crown and
    sides, hanging round the cowl, running down the loose upper sleeves, down the back from the shoulder
    blades and down the front of the bodice, converging on the belt."""
    s, hs, R, Rc, Rp = J["s"], J["hs"], J["Rh"], J["Rc"], J["Rp"]
    gw = config.fdm_pick(1.0, 1.35)  # groove width factor (FDM: wider, shallower-reading grooves)
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * hs)
    for a, y1, w in ((-68, 0.6, 1.0), (-30, -0.2, 0.7), (24, 0.3, 0.8), (63, 0.9, 1.0)):
        ar = math.radians(a)
        d = R @ V3(math.sin(ar), 0.0, math.cos(ar))
        ys = np.linspace(-2.3, y1, 7)
        fold_path(f, [P((0, y, -0.4)) for y in ys], [d] * len(ys), 0.1 * gw * w, 0.3 * gw * w, 0.2)
    up_c = Rc @ V3(0, 0, 1)
    c0 = J["neck"] + Rc @ (V3(0, 0.3, 0.1) * s)
    for a in (-110, -80, -50, -22, 8, 36, 64, 95, 125, 160, -150):
        ar = math.radians(a)
        d = Rc @ V3(math.sin(ar), -math.cos(ar), 0.0)
        zs = np.linspace(0.7, -1.3, 5)
        fold_path(f, [c0 + up_c * z * s for z in zs], [_n(d - up_c * 0.35)] * len(zs), 0.12 * gw, 0.36 * gw, 0.2, t_max=7.0)
    sleeve_folds_cloth(f, J, gw)
    wc = J["pelvis"] + Rp @ V3(0, 0, 1.75) * s
    for sy, xs in ((1, ((-2.4, -1.3), (-1.1, -0.5), (0.1, 0.1), (1.2, 0.55), (2.4, 1.35))),
                   (-1, ((-2.1, -1.1), (-0.9, -0.4), (0.25, 0.2), (1.3, 0.6), (2.3, 1.2)))):
        for x0, x1 in xs:  # back (sy = 1) and front folds converging on the belt
            ts = np.linspace(0, 1, 7)
            cs = [lerp(J["chest"] + Rc @ (V3(x0, 0, 1.1 if sy > 0 else 0.6) * s), wc + Rp @ (V3(x1, 0, 0.35) * s), t) for t in ts]
            ds = [Rc @ _n(V3(0.15 * x0, sy, 0))] * len(ts)
            fold_path(f, cs, ds, 0.16 * gw, 0.4 * gw, 0.25, t_max=7.0)


def _perp(d, axis):
    a = _n(axis)
    d = np.asarray(d, float)
    return _n(d - a * (d @ a))


def hood_hem(f, J):
    """Rolled hem round the face opening, found on the field: for each angle round the opening axis,
    scan from the front of the brim backward and take the first slice that holds hood material."""
    s, R = J["hs"], J["Rh"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    ys = np.arange(HOOD_OC[1] - HOOD_ORAD[1], HOOD_OC[1] + 0.6, 0.05)
    ts = np.arange(0.6, 2.8, 0.05)
    rim = []
    for a in np.radians(np.arange(-110, 111, 10)):
        d = V3(math.sin(a), 0.0, math.cos(a))
        found = None
        for y in ys:
            pts = np.array([P(V3(0, y, HOOD_OC[2]) + d * t) for t in ts])
            ins = np.nonzero(f.sample(pts) < 0)[0]
            if len(ins):
                found = P(V3(0, y + 0.12, HOOD_OC[2]) + d * (ts[ins[0]] + 0.08))
                break
        if found is not None:
            rim.append(found)
    rr = config.fdm_pick(0.3, 0.6)
    for a, b in zip(rim[:-1], rim[1:]):
        if np.linalg.norm(b - a) < 1.5 * s:
            f.add(Cone(a, b, rr), k=0.12 * s)


# ------------------------------------------------------------------ sleeves and hands
def sleeve_ops(J, sx):
    """Loose cloth sleeve over a slim arm: the arm itself is a plain tapering limb (the cloth, not the
    muscle, gives the shape); a soft cap where the sleeve is set into the shoulder, an upper sleeve that
    widens a little toward the elbow with its underside sagging under its own weight, a bell forearm
    sagging below the forearm and a cuff. Returns (body ops, cuff = (centre, axis, sag))."""
    s = J["s"]
    S, E, W = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
    ax = _n(E - S)
    d = _n(W - E)
    down = V3(0, 0, -1)
    sag = _n(down - d * (down @ d))
    Rc = J["Rc"]
    ops = [("add", Cone(S, E, 0.9 * s, 0.7 * s), 0.4),  # slim upper arm
           ("add", Sphere(E, 0.7 * s), 0.3),
           ("add", Cone(E, W, 0.68 * s, 0.5 * s), 0.3),  # forearm
           ("add", Ellipsoid(S + Rc @ V3(sx * 0.1, 0, 0.15) * s, V3(1.0, 1.0, 0.95) * s, Rc), 0.6),  # sleeve cap over the shoulder
           ("add", Cone(J["neck"] + Rc @ (V3(sx * 1.3, 0.25, -0.5) * s), S + Rc @ (V3(sx * 0.35, 0.1, -0.35) * s), 1.1 * s, 1.2 * s), 0.9),  # cloth sloping off the shoulder
           ("add", Cone(S + ax * 0.5 * s, E - ax * 0.35 * s, 1.0 * s, 1.08 * s), 0.55),  # upper sleeve, widening toward the elbow
           ("add", Cone(E - ax * 0.4 * s, E + d * 0.4 * s, 0.98 * s, 0.98 * s), 0.45)]  # cloth turning round the elbow
    dn = down - ax * (down @ ax)
    w = float(np.linalg.norm(dn))
    if w > 0.2:  # the underside of the upper sleeve sags (when the upper arm is not hanging straight down)
        su = dn / w
        ops.append(("add", Ellipsoid(lerp(S, E, 0.62) + su * 0.45 * w * s, V3(0.9, 0.75, 1.7) * s, _basis(ax, su)), 0.6))
    mouth = W + d * 0.15 * s
    ops += [("add", Cone(E + d * 0.35 * s, mouth, 1.0 * s, 1.62 * s), 0.5),  # bell forearm
            ("add", Ellipsoid(lerp(E, mouth, 0.62) + sag * 0.75 * s, V3(1.15, 0.95, 1.9) * s, _basis(d, sag)), 0.6)]  # hanging bag of cloth
    return ops, (mouth, d, sag)


def sleeve_folds_cloth(f, J, gw):
    """Upper-sleeve drape: a set-in shoulder seam, diagonal folds running from the shoulder seam round
    into the crook of the elbow (alternating troughs and softer ridges), and compression folds in the
    crook."""
    s = J["s"]
    for sx in (-1, 1):
        S, E, W = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(E - S)
        fl = _perp(W - E, ax)  # the crook of the elbow faces the forearm
        u = _perp(V3(0, 0, 1) + V3(sx * 0.6, 0, 0), ax)  # top / outer side at the shoulder
        v = np.cross(ax, u)
        phi_f = math.atan2(fl @ v, fl @ u)
        ring_dir = lambda ph: math.cos(ph) * u + math.sin(ph) * v
        # shoulder seam: an engraved line round the top of the sleeve cap
        seam = []
        for ph in np.radians(np.arange(-115, 116, 10)):
            q = f.surface_point(S + ax * 0.45 * s, ring_dir(ph), t_max=4.0)
            if q is not None:
                seam.append(q)
        rs = config.fdm_pick(0.075, 0.12)
        segs = [Cone(a, b, rs) for a, b in zip(seam[:-1], seam[1:]) if np.linalg.norm(b - a) < 0.8 * s]
        if segs:
            f.sub(Union(segs, 0.0), k=0.03)
        # diagonal folds from the seam into the crook
        for a0, a1, wf in ((-150, -45, 1.0), (-105, -25, 1.0), (-60, -8, 1.0), (60, 10, 1.0), (105, 28, 1.0), (150, 50, 1.0),
                           (176, 140, 1.3), (-164, -128, 1.3), (200, 205, 1.1)):
            ts = np.linspace(0.16, 0.9, 7)
            phs = [phi_f + math.radians(a0 + (a1 - a0) * t ** 0.8) for t in ts]
            cs = [lerp(S, E, t) for t in ts]
            ds = [ring_dir(ph) for ph in phs]
            fold_path(f, cs, ds, 0.1 * gw * wf, 0.3 * gw * wf, 0.18)
        for a0, a1 in ((-128, -36), (-82, -16), (82, 19), (128, 39)):  # soft ridges between the troughs
            ts = np.linspace(0.2, 0.86, 6)
            phs = [phi_f + math.radians(a0 + (a1 - a0) * t ** 0.8) for t in ts]
            fold_path(f, [lerp(S, E, t) for t in ts], [ring_dir(ph) for ph in phs], 0.14 * gw, 0.26 * gw, 0.2, op="add",
                      out=-0.95 * 0.26 * gw)
        # compression folds in the crook: short crescents across the flexion side
        for t, w in ((0.78, 55), (0.9, 45)):
            phs = np.radians(np.linspace(-w, w, 6)) + phi_f
            fold_path(f, [lerp(S, E, t) + ax * 0.12 * s * math.sin(2 * i) for i in range(6)], [ring_dir(ph) for ph in phs],
                      0.12 * gw, 0.12 * gw, 0.15)


def cuff_detail(f, cuff, s):
    """Hollow the cuff (a short mouth with a rolled edge) and lay folds along the sagging forearm."""
    mouth, d, sag = cuff
    ri = config.fdm_pick(0.98, 0.82) * s
    f.sub(Cone(mouth - d * 0.75 * s, mouth + d * 0.6 * s, ri * 0.8, ri * 1.08), k=0.15)
    u = np.cross(d, sag)
    edge = []
    for a in np.radians(np.arange(0, 360, 24)):
        dirv = math.cos(a) * u + math.sin(a) * sag
        q = f.surface_point(mouth - d * 0.05 * s, dirv, t_max=3.5)
        if q is not None:
            edge.append(q - d * 0.02)
    for a, b in zip(edge, edge[1:] + edge[:1]):
        if np.linalg.norm(b - a) < 1.2 * s:
            f.add(Cone(a, b, config.fdm_pick(0.22, 0.42) * s), k=0.1)
    for k, a in enumerate((-60, -20, 25, 70, 115)):  # folds along the sleeve, deeper on the hanging side
        ar = math.radians(a)
        dirv = math.cos(ar) * sag + math.sin(ar) * u
        p0 = f.surface_point(mouth - d * 2.6 * s, dirv, t_max=4.0)
        p1 = f.surface_point(mouth - d * 0.6 * s, dirv, t_max=4.0)
        if p0 is not None and p1 is not None:
            f.sub(Cone(p0, p1 + dirv * 0.05, 0.07 * s, config.fdm_pick(0.13, 0.2) * s), k=0.12 * s)


def cradle_hand_ops(c, f_dir, palm, side, s=1.0):
    """Hand cradling a book from below: the palm against the back board, four slightly spread fingers
    (three thicker ones on FDM) running along f_dir under it with their tips curling up toward the board."""
    fw = _n(f_dir)
    pn = _n(np.asarray(palm, float) - fw * (np.asarray(palm, float) @ fw))
    sd = np.cross(pn, fw)
    c = np.asarray(c, float)
    ops = [("add", Ellipsoid(c, V3(0.85, 0.36, 0.9) * s, np.stack([sd, pn, fw], 1)), 0.18 * s)]
    nf = config.fdm_pick(4, 3)
    rf = config.fdm_pick(0.31, 0.5) * s
    for i in range(nf):
        x = (-0.55 + 1.1 * i / (nf - 1)) * s
        ln = (1.0 - 0.12 * abs(i - (nf - 1) / 2)) * s
        a = c + sd * x + fw * 0.75 * s
        dv = _n(fw + sd * x * 0.12)
        b = a + dv * 0.75 * ln
        e = b + _n(dv + pn * 0.7) * 0.55 * ln
        ops += [("add", Sphere(a, rf * 1.12), 0.06 * s), ("add", Cone(a, b, rf), 0.05 * s), ("add", Sphere(b, rf * 1.05), 0.04 * s),
                ("add", Cone(b, e, rf, rf * 0.95), 0.05 * s)]
    return ops


# ------------------------------------------------------------------ ritual sickle
def sickle_ops(c, ax, side, s=1.0):
    """Forged ritual sickle gripped at c: a turned wooden haft along ax with a pommel ring and an iron
    ferrule; the crescent blade rises from the ferrule and curls over toward `side`, with its spine
    outside and the cutting edge inside; the blade lies in the plane of ax and side. Returns ops."""
    ax = _n(ax)
    side = _n(np.asarray(side, float) - ax * (np.asarray(side, float) @ ax))
    nrm = np.cross(ax, side)
    c = np.asarray(c, float)
    rh = config.r_haft(0.48)
    ops = [("add", Cone(c - ax * 2.3 * s, c + ax * 1.5 * s, rh * 1.12, rh * 0.98), 0.0),  # haft
           ("add", Sphere(c - ax * 2.45 * s, rh * 1.35), 0.12),  # pommel
           ("add", Cone(c - ax * 2.15 * s, c - ax * 1.95 * s, rh * 1.3), 0.05),  # pommel ring
           ("add", Cone(c + ax * 1.35 * s, c + ax * 2.0 * s, rh * 1.25, rh * 1.15), 0.06),  # iron ferrule
           ("add", Cone(c + ax * 1.33 * s, c + ax * 1.45 * s, rh * 1.42), 0.04)]  # ferrule collar
    if not config.FDM:  # wood grain on the haft
        u = np.cross(ax, nrm)
        for a in np.radians((20, 100, 170, 250, 320)):
            o = (math.cos(a) * u + math.sin(a) * nrm) * (rh * 1.02)
            ops.append(("sub", Cone(c - ax * 1.85 * s + o, c + ax * 1.2 * s + o, 0.05), 0.04))
    t = config.fdm_pick(0.72, 1.1)
    root = c + ax * 1.85 * s
    Rb = 2.35 * s
    C = root + side * Rb * 0.92 + ax * 0.55 * s  # centre of the crescent
    phis = np.radians(np.linspace(196, -18, 16))  # from the root, up over the top, curling down
    pts, hw = [], []
    wmin = config.fdm_pick(0.0, 0.55)
    for i, ph in enumerate(phis):
        frac = i / (len(phis) - 1)
        w = max(1.2 * s * (1 - frac) ** 0.8 + 0.12, wmin)
        r = Rb * (1.0 - 0.06 * frac) - w  # spine on the outside of the arc
        pts.append(C + r * (math.cos(ph) * side + math.sin(ph) * ax))
        hw.append(w)
    ops.append(("add", Blade(pts, hw, t, nrm), 0.06))
    # thickened spine along the back edge and a fuller groove inside it (resin)
    spine = [C + (Rb * (1.0 - 0.06 * i / 15) - 0.3 * s) * (math.cos(ph) * side + math.sin(ph) * ax) for i, ph in enumerate(phis[:-3])]
    for i, (a, b) in enumerate(zip(spine[:-1], spine[1:])):
        ops.append(("add", Cone(a, b, max(t * 0.56 * (1 - 0.25 * i / len(spine)), config.min_feature() / 2)), 0.08))
    if not config.FDM:
        for sg in (-1, 1):
            fu = [C + (Rb * (1.0 - 0.06 * i / 15) - 0.42 * s) * (math.cos(ph) * side + math.sin(ph) * ax) + nrm * sg * t * 0.5 for i, ph in enumerate(phis[1:9], 1)]
            for a, b in zip(fu[:-1], fu[1:]):
                ops.append(("sub", Cone(a, b, 0.07), 0.04))
    return ops


# ------------------------------------------------------------------ open book
def book_ops(bc, n, a_dir, s=1.0):
    """Open book centred at bc with its pages facing n; the pages fan along a_dir (across the spread),
    the spine runs along b = n x a. Returns (ops, detail ops, frame)."""
    n = _n(n)
    a = _n(np.asarray(a_dir, float) - n * (np.asarray(a_dir, float) @ n))
    b = np.cross(n, a)
    M = np.stack([a, b, n], 1)
    P = lambda q: bc + M @ (np.asarray(q, float) * s)
    ct = config.fdm_pick(0.3, 0.32)  # board half thickness
    ops, det = [], []
    hb = 1.6  # half height of the boards along the spine
    for sa in (-1, 1):
        Rh = M @ rot_matrix(0, -sa * 9, 0)  # each half tilted up about the gutter: a shallow V
        Hq = lambda q, Rh=Rh: bc + Rh @ (np.asarray(q, float) * s)
        ops.append(("add", Box(Hq((sa * 1.22, 0, -0.08)), V3(1.25, hb, ct) * s, 0.1 * s, Rh), 0.04))  # board
        ops.append(("add", Box(Hq((sa * 1.17, 0, 0.32)), V3(1.15, hb - 0.12, 0.28) * s, 0.08 * s, Rh), 0.04))  # page block
        ops.append(("add", Ellipsoid(Hq((sa * 0.8, 0, 0.42)), V3(0.85, hb - 0.16, 0.3) * s, Rh), 0.15))  # pages swelling toward the gutter
        if not config.FDM:  # page lines on the fore-edge and the head and tail
            for dz in (0.3, 0.42, 0.52):
                fe = Hq((sa * 2.33, 0, dz))
                det.append(("sub", Cone(fe - Rh[:, 1] * (hb - 0.3) * s, fe + Rh[:, 1] * (hb - 0.3) * s, 0.04), 0.02))
                for sb in (-1, 1):
                    he = Hq((sa * 1.25, sb * (hb - 0.11), dz))
                    det.append(("sub", Cone(he - Rh[:, 0] * 0.85 * s, he + Rh[:, 0] * 0.85 * s, 0.04), 0.02))
    ops.append(("add", Cone(P((0, -hb, -0.22)), P((0, hb, -0.22)), 0.34 * s), 0.1))  # rounded spine
    det.append(("sub", Cone(P((0, -hb, 0.72)), P((0, hb, 0.72)), 0.12 * s), 0.12))  # gutter
    # text lines on the right-hand page (as the reader sees it: +a), resin only
    if not config.FDM:
        for i in range(7):
            yb = 1.1 - 0.34 * i
            p0, p1 = P((0.55, yb, 0.62)), P((1.85, yb, 0.66))
            det.append(("sub", Cone(p0, p1, 0.045), 0.02))
    # ribbon bookmark hanging from the tail of the gutter
    rib = [P((0, -hb + 0.1, 0.5)), P((0.1, -hb - 0.45, 0.0)), P((0.2, -hb - 1.2, -0.35))]
    for p0, p1 in zip(rib[:-1], rib[1:]):
        det.append(("add", Cone(p0, p1, config.fdm_pick(0.33, 0.5)), 0.08))
    return ops, det, (P, a, b, n)


def page_sigil(f, P, n, s=1.0):
    """Ring, inverted triangle and eye inked (engraved) into the left-hand page."""
    c = (-1.12, 0.1)

    def proj(x, y):
        q = P((c[0] + x, c[1] + y, 0.4))
        p = f.surface_point(q - n * 1.0, n, t_max=2.0)
        return q if p is None else p + n * 0.03

    ring = [proj(0.62 * math.cos(a), 0.62 * math.sin(a)) for a in np.radians(np.linspace(0, 360, 17))]
    tri = [proj(0.55 * math.cos(a), 0.55 * math.sin(a)) for a in np.radians((-90, 30, 150, 270))]
    pts = [lerp(p0, p1, t) for p0, p1 in zip(tri[:-1], tri[1:]) for t in np.linspace(0, 1, 4)[:-1]] + [tri[-1]]
    tube(f, ring, 0.08, k=0.02, op="sub")  # inked into the page: engraved, finer than an embossed line could be
    tube(f, pts, 0.08, k=0.02, op="sub")
    f.sub(Sphere(proj(0, 0.05), 0.12), k=0.02)

# ------------------------------------------------------------------ base dressing
def sigil(f, origin, direction, r_ring=1.35):
    """Ring, inverted triangle and an eye, embossed on the surface hit by the ray."""
    p0 = f.surface_point(origin, direction)
    if p0 is None:
        return
    n = grad(f, p0)
    u = _n(np.cross((0, 0, 1.0), n))
    v = np.cross(n, u)
    rf = config.r_feature

    def proj(x, y):
        q = p0 + u * x + v * y
        s = f.surface_point(q - n * 1.5, n, t_max=3.5)
        return (s if s is not None else q) - n * 0.06

    ring = [proj(r_ring * math.cos(a), r_ring * math.sin(a)) for a in np.radians(np.linspace(0, 360, 25))]
    tri = [proj(1.15 * math.cos(a), 1.15 * math.sin(a)) for a in np.radians((90, 210, 330, 90))]
    pts_tri = []
    for a, b in zip(tri[:-1], tri[1:]):
        for t in np.linspace(0, 1, 5)[:-1]:
            pts_tri.append(lerp(a, b, t))
    pts_tri.append(tri[-1])
    eye = [proj(0.42 * math.cos(a), 0.2 * math.sin(a) - 0.05) for a in np.radians(np.linspace(0, 360, 13))]
    # sample the surface before any relief is added (later projections would ride over earlier ridges)
    tube(f, ring, rf(0.3), k=0.05)
    tube(f, pts_tri, rf(0.3), k=0.05)
    tube(f, eye, rf(0.15), k=0.04)
    f.add(Sphere(proj(0, -0.05), rf(0.17)), k=0.03)


def candle(f, x, y, z0, hgt, seed):
    rng = np.random.default_rng(seed)
    r = 0.85
    f.add(Cone((x, y, z0 - 0.6), (x, y, z0 + hgt), r, r * 0.95), k=0.05)
    f.add(Ellipsoid((x, y, z0 + 0.25), (1.35, 1.35, 0.4)), k=0.3)  # wax pooled at the foot
    for a in rng.uniform(0, 2 * math.pi, 4):  # drips
        d = np.array([math.cos(a), math.sin(a), 0])
        L = rng.uniform(0.6, 1.5)
        f.add(Cone(np.array([x, y, z0 + hgt - 0.2]) + d * r * 0.7, np.array([x, y, z0 + hgt - 0.2 - L]) + d * r * 0.7, 0.4, 0.46), k=0.15)
    f.sub(Ellipsoid((x, y, z0 + hgt + 0.12), (0.38, 0.38, 0.2)), k=0.12)  # melted cup
    f.add(Cone((x, y, z0 + hgt - 0.2), (x + 0.1, y, z0 + hgt + 0.7), config.r_feature(0.3), config.r_feature(0.25)), k=0.05)  # wick


def pose(H):
    """Standing with a slight stoop, head bowed; right hand raises the sickle, left holds the book."""
    s = 1.0
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.4, 0.0), "pelvis_rot": (2, 0, 0), "chest_rot": (11, 0, -6), "head_rot": (7, 0, 9),
         "ankle": {1: (1.65, -3.3, za), -1: (-1.6, -2.9, za)},
         "toe": {1: (0.3, -1.0, 0), -1: (-0.35, -1.0, 0)},
         "hand": {-1: (-4.4, -3.9, H + 22.6), 1: (2.0, -4.6, H + 16.9)},
         "elbow_pole": {-1: (-0.45, 0.25, -1.0), 1: (0.7, 0.6, -0.6)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.4, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def belt_paths(f, J):
    """Rope belt ring, knot and hanging ends laid on the robe (sampled before the sleeves are added, so
    the belt does not wrap round a forearm). Returns (ring, knot, knot normal, ends) or None."""
    s, Rp = J["s"], J["Rp"]
    up_p = Rp @ V3(0, 0, 1)
    wc = J["pelvis"] + up_p * 1.75 * s
    ring = surface_ring(f, wc, up_p, Rp @ V3(0, -1, 0), 0.0, n=34, out=0.28, t_max=9.0)
    ka = math.radians(-62)
    kp = f.surface_point(wc, Rp @ V3(math.cos(ka), math.sin(ka), 0), t_max=9.0)
    if kp is None or len(ring) < 8:
        return None
    nk = grad(f, kp)
    knot = kp + nk * 0.4
    ends = []
    for i, a in enumerate((-50.0, -76.0)):
        pts = [knot]
        for dz in np.arange(0.8, 6.6 - 0.9 * i, 0.8):
            ar = math.radians(a)
            q = f.surface_point(wc - V3(0, 0, dz), V3(math.cos(ar), math.sin(ar), 0.0), t_max=10.0)
            if q is not None:
                pts.append(q + grad(f, q) * (0.45 + 0.05 * i))
        ends.append(pts)
    return ring, knot, nk, ends


def robe_details(f, J, seed, belt):
    """An amulet on a cord with the cult sigil; the rope belt (paths from belt_paths) knotted at the left
    hip with two hanging, frayed ends."""
    s, Rc = J["s"], J["Rc"]
    fwd_c, up_c = Rc @ V3(0, -1, 0), Rc @ V3(0, 0, 1)
    # amulet: a cord round the neck under the cowl to a disc with the cult sigil
    ac = f.surface_point(J["chest"] + up_c * 1.0 * s, fwd_c, t_max=8.0)
    if ac is not None:
        nn = grad(f, ac)
        th = config.fdm_pick(0.22, 0.45)
        disc = ac + nn * 0.1
        f.add(Disc(disc + nn * (th - 0.2) / 2, nn, 0.85 * s, th + 0.2, rr=0.12), k=0.04)
        u = _n(np.cross(V3(0, 0, 1), nn))
        v = np.cross(nn, u)
        top = disc + nn * th
        ring = [top + 0.6 * s * (math.cos(a) * u + math.sin(a) * v) for a in np.radians(np.linspace(0, 360, 19))]
        tube(f, ring, 0.08, k=0.02, op="sub")  # engraved sigil: ring, inverted triangle, eye
        tri = [top + 0.5 * s * (math.cos(a) * u + math.sin(a) * v) for a in np.radians((-90, 30, 150, 270))]
        tube(f, tri, 0.08, k=0.02, op="sub")
        f.sub(Sphere(top, 0.12), k=0.02)
        f.add(Cone(disc + v * 0.82 * s, disc + v * 1.05 * s, config.r_feature(0.18)), k=0.05)  # bail
        for sx in (-1, 1):  # the cord rises from the bail and disappears under the cowl
            q = f.surface_point(J["chest"] + up_c * 2.3 * s + Rc @ V3(sx * 0.55, 0, 0) * s, fwd_c, t_max=6.0)
            if q is not None:
                tube(f, [disc + v * 1.0 * s, q - grad(f, q) * 0.1], config.r_feature(0.12), k=0.06)
    # rope belt
    if belt is None:
        return
    ring, knot, nk, ends = belt
    for op, q, k in rope_ops(ring + ring[:1], config.fdm_pick(0.42, 0.62)):
        f.apply(q, op, k)
    f.add(Sphere(knot, 0.72 * s), k=0.15)
    f.add(Ellipsoid(knot + V3(0, 0, -0.5), V3(0.62, 0.55, 0.78) * s, _basis((0, 0, 1), nk)), k=0.15)
    for pts in ends:
        for op, q, k in rope_ops(pts, config.fdm_pick(0.42, 0.58), twist=2.6):
            f.apply(q, op, k)
        e = pts[-1]
        f.add(Cone(e + V3(0, 0, 0.3), e - V3(0, 0, 0.2), config.fdm_pick(0.42, 0.62)), k=0.08)  # whipping
        for j in range(4):  # frayed tassel
            aa = j * math.pi / 2 + 0.4
            f.add(Cone(e, e + V3(0.25 * math.cos(aa), 0.25 * math.sin(aa), -0.85), config.fdm_pick(0.31, 0.5)), k=0.08)


def build(seed=59):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.095)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    ops, det = [], []
    ops += [op for op in torso_ops(J) if not (isinstance(op[1], Sphere) and any(np.allclose(op[1].c, J[("sh", sx)]) for sx in (-1, 1)))]
    ops += bk.torso_extra_ops(J)
    ops += bk.garment_ops(J, chest=1.04)
    cuffs, sleeves, feet = {}, [], []
    for sx in (-1, 1):
        so, cuffs[sx] = sleeve_ops(J, sx)
        sleeves += so
        b, d = bk.boot_ops(J, sx, ground=g, top=0.2, cuff=False, sole_fdm=0.3)
        feet += b[1:]  # no shaft: only the foot, which shows under the hem (added after the robe, keeping its shape)
        det += d
    hb, hd, _P = gaunt_face_ops(J)
    ops += hb
    det += hd
    hood, hood_det = hood_ops(J)
    pel = J["pelvis"]
    zt, zb = pel[2] + 2.1 * s, g - 0.35
    rc = (pel[0], pel[1] + 0.3, 0.0)
    # heavy wool hangs nearly straight from the hips (little flare, a slight bell where it breaks on the
    # floor) in deep, rounded folds; the hem breaks on the flagstones and pools a little behind
    flare, bell = 0.07, 1.25
    robe = Robe(rc, 3.15 * s, 2.4 * s, zt, zb, flare=flare, bell=bell, amp=0.8, bunch=config.fdm_pick(0.32, 0.36),
                deep=ROBE_DEEP, hem_amp=0.28,
                bead=config.fdm_pick(0.17, 0.26), lift=1.45, lift_w=0.72, seed=seed)
    L = zt - zb
    ins = config.fdm_pick(0.85, 0.5)  # under-robe inset: the lifted front hem is a lip at least this thick
    under = Robe(rc, 3.15 * s + flare * L + bell - ins, 2.4 * s + flare * L + bell - ins, g + 2.2, zb, flare=0.0, bell=0.0,
                 amp=0.2, hem_amp=0.0, bead=0.0, seed=seed + 3)
    # cloth pooling on the floor round the back and sides: a low skirt of folds spreading from the hem
    pool = Robe((rc[0], rc[1] + 0.35, 0.0), 3.15 * s + flare * L + bell + 0.15, 2.4 * s + flare * L + bell + 0.35,
                g + 0.75, zb, flare=0.55, bell=0.0, amp=0.35, hem_amp=0.0, bead=0.0, seed=seed + 5,
                lift=1.3, lift_w=0.95, deep=ROBE_DEEP)
    # right hand and sickle
    rh_c = J[("hand", -1)]
    r_ax = _n((-0.12, -0.22, 1.0))
    grip_r = bk.grip_ops(rh_c, r_ax, (-0.55, -0.8, 0.1), config.r_haft(0.48), s=1.25 * s, thumb_end=1)
    sick = sickle_ops(rh_c, r_ax, (-1.0, -0.25, 0.0), s=s)
    # left hand under the open book
    lh = J[("hand", 1)]
    nb = _n((-0.3, -0.72, 0.62))
    bops, bdet, (BP, ba, bb, bn) = book_ops(lh + nb * 0.62 * s + _n(np.cross(nb, _n((1, 0.12, 0.2)))) * 1.15 * s, nb, (1.0, 0.12, 0.2), s=s)
    hand_l = cradle_hand_ops(lh, bb, bn, ba, s)  # palm up against the back boards, fingers toward the head of the book
    thumb = [lh + ba * 0.55 * s - bb * 0.1 * s, BP((0.75, -1.75, 0.2)), BP((0.6, -1.25, 0.72))]
    allops = ops + sleeves + feet + det + hood + [("add", robe, 0), ("add", under, 0), ("add", pool, 0)] + grip_r + sick + bops + bdet + hand_l
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    f.apply(robe, "add", 0.9)
    f.apply(under, "add", 0.3)
    f.apply(pool, "add", 0.35)
    for op, q, k in feet:
        f.apply(q, op, min(k, 0.25))
    belt = belt_paths(f, J)
    for op, q, k in sleeves:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    # cloth: a soft low-frequency undulation in a band round the surface (not on the face)
    idx = np.nonzero(np.abs(f.d) < 0.5)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA = Noise3(1.6, seed)
    wface = np.clip((np.linalg.norm(Pk - J["head"], axis=1) - 2.9 * J["hs"]) / 0.8, 0.0, 1.0)
    f.d[idx] = (f.d[idx] + 0.05 * wface * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    for op, q, k in det:
        f.apply(q, op, k)
    for op, q, k in hood + hood_det:
        f.apply(q, op, k)
    hood_hem(f, J)
    cloth_folds(f, J)
    for sx in (-1, 1):
        cuff_detail(f, cuffs[sx], s)
        f.add(Cone(J[("wrist", sx)] - (J[("wrist", sx)] - J[("elbow", sx)]) * 0.3, J[("hand", sx)], 0.5 * s, 0.52 * s), k=0.2)  # wrist from the cuff
    robe_details(f, J, seed, belt)
    for op, q, k in grip_r + sick + bops + hand_l:
        f.apply(q, op, k)
    tube(f, thumb, [0.3 * s, 0.27 * s, config.r_feature(0.24 * s)], k=0.1)
    for op, q, k in bdet:
        f.apply(q, op, k)
    page_sigil(f, BP, bn, s)
    # candle stubs on the floor
    candle(f, -6.8, 7.2, H, 2.4, seed + 7)
    candle(f, 7.4, 5.6, H, 1.6, seed + 8)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 1 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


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
