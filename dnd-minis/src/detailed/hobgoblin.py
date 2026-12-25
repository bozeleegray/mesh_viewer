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
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.arms import Plate, longsword
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.goblin import pauldron
from detailed.goblin_boss import Disc
from detailed.human import Inter, Plane, add_strap, fist_ops, solve_pose, surface_ring, torso_ops
from detailed.orc_warrior import ShellCap, ear_ops
from detailed import bandit_kit as bk

META = {"name": "Hobgoblin", "diam": 25.0, "size": "M", "height": 34.0, "color": (150, 120, 100)}
TAGS = {"category": "monster", "race": "hobgoblin", "creature_type": "humanoid", "role": "soldier",
        "weapons": ["longsword"], "gear": ["tower shield", "war banner", "belt", "pouch"], "armor": "mixed",
        "features": ["helm", "tusks", "lamellar", "greaves", "vambraces", "pauldron", "boots"],
        "pose": "wide stance"}
INFO = {}
CROWN = 30.5
SWORD_DIR = (-0.12, -0.72, 0.62)   # grip -> point
BLADE = 8.8
GRIP = 2.0
SHIELD_N = (0.28, -1.0, 0.06)
N_SLOTS = 9  # tasset ring: the front slot holds the sigil flap, the other eight are lamellar lames


def pose(H):
    s = 1.05
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.6, 0.0), "pelvis_rot": (0, 4, -8), "chest_rot": (4, -6, -6),
         "head_rot": (-3, 2, 12), "head_scale": 1.12, "span_mul": 1.04,
         "ankle": {1: (2.4, -2.5, za), -1: (-2.5, 3.0, za)},
         "toe": {1: (0.25, -1.0, 0), -1: (-0.55, -0.85, 0)},
         "knee_pole": {1: (0.3, -1.0, 0.0), -1: (-0.45, -0.9, 0.0)},
         "hand": {1: (2.2, -4.6, H + 16.0), -1: (-4.3, -1.6, H + 12.8)},
         "elbow_pole": {1: (1.0, 0.2, -0.7), -1: (-1.0, 0.7, -0.4)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.6, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ shaped shells
class SectorShell(Func):
    """Shell sector round the axis a -> b: radius ra at a to rb at b, thickness t, spanning +-hw
    (radians) round the direction ref; rounded edges. One tasset lame, a greave or a cheek plate."""

    def __init__(self, a, b, ra, rb, t, ref, hw, rr=0.18):
        self.a = np.asarray(a, float)
        b = np.asarray(b, float)
        self.L = float(np.linalg.norm(b - self.a))
        self.w = _n(b - self.a)
        self.u = bk._perp(ref, self.w)
        self.v = np.cross(self.w, self.u)
        self.ra, self.rb, self.t, self.hw, self.rr = float(ra), float(rb), float(t), float(hw), float(rr)
        e = max(ra, rb) + t + 0.6
        super().__init__(self._d, np.minimum(self.a, b) - e, np.maximum(self.a, b) + e)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        w, u, v = self.w, self.u, self.v
        sa = dx * w[0] + dy * w[1] + dz * w[2]
        x = dx * u[0] + dy * u[1] + dz * u[2]
        y = dx * v[0] + dy * v[1] + dz * v[2]
        r = np.sqrt(x * x + y * y) + 1e-9
        th = np.arctan2(y, x)
        sl = (self.rb - self.ra) / max(self.L, 1e-6)
        rs = self.ra + sl * sa
        d_sh = (np.abs(r - rs) - self.t / 2) / math.sqrt(1 + sl * sl)
        d_ang = (np.abs(th) - self.hw) * r
        d_len = np.maximum(-sa, sa - self.L)
        rr = self.rr
        q0, q1 = d_ang + rr, d_len + rr
        d_e = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr
        r2 = 0.4 * self.t
        q0, q1 = d_sh + r2, d_e + r2
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - r2

    def W(self, x, z, lift=0.0):
        """Point on the outer face at arc length x from the centre line, distance z down from a."""
        rs = self.ra + (self.rb - self.ra) * z / self.L
        th = x / rs
        return self.a + self.w * z + (self.u * math.cos(th) + self.v * math.sin(th)) * (rs + self.t / 2 + lift)


class Cloth(Func):
    """Cloth sheet of thickness t: the plane through c spanned by u, v displaced along its normal by
    wfun(x, y), cut to the polygon poly (in u/v coordinates)."""

    def __init__(self, c, u, v, poly, t, wfun, amp):
        self.c, self.u, self.v = np.asarray(c, float), _n(u), _n(v)
        self.n = np.cross(self.u, self.v)
        self.prism = Plate(self.c, self.u, self.v, poly, 40.0, rr=0.12)
        self.t, self.wf = float(t), wfun
        corners = [self.c + self.u * a + self.v * b for a, b in poly]
        e = amp + t + 0.5
        super().__init__(self._d, np.min(corners, 0) - e, np.max(corners, 0) + e)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        x = dx * self.u[0] + dy * self.u[1] + dz * self.u[2]
        y = dx * self.v[0] + dy * self.v[1] + dz * self.v[2]
        z = dx * self.n[0] + dy * self.n[1] + dz * self.n[2]
        e = 0.05
        w = self.wf(x, y)
        gx = (self.wf(x + e, y) - self.wf(x - e, y)) / (2 * e)
        gy = (self.wf(x, y + e) - self.wf(x, y - e)) / (2 * e)
        d_s = np.abs(z - w) / np.sqrt(1 + gx * gx + gy * gy) - self.t / 2
        d_p = self.prism(X, Y, Z)
        r2 = 0.4 * self.t
        q0, q1 = d_s + r2, d_p + r2
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - r2

    def W(self, x, y, lift=0.0):
        return self.c + self.u * x + self.v * y + self.n * (float(self.wf(np.array(x), np.array(y))) + self.t / 2 + lift)


# ------------------------------------------------------------------ head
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


class Brim(Func):
    """Flat elliptical brim slab in the frame (c, R): semi-axes a (side), b (front-back), thickness t."""

    def __init__(self, c, R, a, b, t):
        self.c, self.R, self.a, self.b, self.t = np.asarray(c, float), np.asarray(R, float), float(a), float(b), float(t)
        e = max(a, b) + t + 0.5
        super().__init__(self._d, self.c - e, self.c + e)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        lz = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        k = np.sqrt((lx / self.a) ** 2 + (ly / self.b) ** 2) + 1e-9
        d2 = (k - 1.0) * min(self.a, self.b)
        dz_ = np.abs(lz) - self.t / 2
        rr = 0.45 * self.t
        q0, q1 = d2 + rr, dz_ + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


def helm_ops(J, P):
    """Bowl helm: all-round brim, swept crest plate, a ring of rivets, curved cheek plates, three-lame
    neck guard. Returns ops."""
    s, R, C = J["hs"], J["Rh"], J["head"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)  # noqa: E731
    up = R @ np.array([0, 0, 1.0])
    fwd = R @ np.array([0, -1.0, 0])
    back = -fwd
    ops = []
    bowl = E((0, 0.2, 0.5), (2.42, 2.62, 2.4))
    ops.append(("add", Inter(bowl, Plane(P((0, 0, 0.62)), -_n(up + fwd * 0.12)), 0.08 * s), 0.08))
    # brim: a narrow slab all round the rim, jutting furthest over the brow and tipped down a little there
    Rb = R @ rot_matrix(-9, 0, 0)
    bt = config.fdm_pick(0.75, 1.0)
    ba, bb, bc_ = 2.75 * s, 3.15 * s, P((0, -0.3, 0.68))
    ops.append(("add", Brim(bc_, Rb, ba, bb, bt), 0.1))
    rim = [bc_ + Rb @ np.array([ba * math.sin(a), -bb * math.cos(a), 0.0]) * 0.985 for a in np.linspace(-math.pi, math.pi, 37)]
    ops += [("add", Cone(a, b, rf(0.36 * s)), 0.05) for a, b in zip(rim[:-1], rim[1:])]  # rolled edge
    # a ring of rivets round the bowl just above the brim
    band = [P((2.47 * math.sin(a), 0.2 - 2.67 * math.cos(a), 0.95)) for a in np.linspace(-math.pi, math.pi, 33)]
    for i in range(2, 32, 4):
        q = band[i]
        ops.append(("add", Sphere(q + _n(q - P((0, 0.2, 0.95))) * 0.26 * s, rf(0.19 * s)), 0.04))
    # crest: a plate in the sagittal plane, sweeping up from the brow and back over the crown
    cpts = [(-2.45, 1.7), (-2.2, 2.4), (-1.45, 3.15), (-0.2, 3.6), (1.3, 3.75), (2.8, 4.05), (2.5, 3.45),
            (1.6, 2.9), (0.3, 2.2), (-0.6, 1.5), (-1.6, 1.3)]
    ct = config.fdm_pick(0.8, 1.25)
    ops.append(("add", Plate(C, back * s, up * s, cpts, ct, te=config.fdm_pick(0.65, 1.15), bevel=0.25, rr=0.08), 0.15))
    ops.append(("add", Plate(C, back * s, up * s, [(-2.3, 1.7), (2.2, 2.4), (2.2, 2.0), (-2.0, 1.3)], ct + 0.5, rr=0.1), 0.2))
    # cheek plates: curved shells following the cheek and jaw, hinged under the brim, cut back clear of the eyes
    cg = config.fdm_pick(0.55, 1.0)
    Sc = P((0, -0.15, -0.35))
    Rsh = 2.28 * s
    poly = [(-0.2, 0.75), (1.95, 0.75), (1.9, -0.2), (1.62, -1.15), (1.05, -2.15), (0.3, -2.35), (-0.25, -1.7), (-0.3, -0.4)]
    for sx in (-1, 1):
        shell = Func(lambda X, Y, Z: np.abs(np.sqrt((X - Sc[0]) ** 2 + (Y - Sc[1]) ** 2 + (Z - Sc[2]) ** 2) - Rsh) - cg / 2,
                     Sc - Rsh - 1.0, Sc + Rsh + 1.0)
        prism = Plate(P((sx * 2.0, 0, 0)), fwd, up, [(a * s, b * s) for a, b in poly], 5.0, rr=0.2)
        ops.append(("add", Inter(shell, prism, 0.12), 0.1))

        def on(fy, z, lift=0.0, sx=sx):
            q = P((sx * 2.0, -fy, z))
            return Sc + _n(q - Sc) * (Rsh + cg / 2 + lift)
        ops.append(("add", Cone(on(1.65, 0.62, 0.05), on(0.1, 0.62, 0.05), rf(0.3 * s)), 0.05))  # hinge under the brim
    # neck guard: three flared lames behind, each a spherical cap under the one above
    for i in range(3):
        A = _n(back * 1.0 - up * (0.65 + 0.28 * i))
        ops.append(("add", ShellCap(P((0, 0.1, 0.6 - 0.35 * i)), (2.6 + 0.22 * i) * s, config.fdm_pick(0.6, 1.0), A, 42 - 2 * i), 0.06))
    return ops


# ------------------------------------------------------------------ armour texture
def lamellar(f, where, c, axis, ref, ph, pw, gw, amp, lw, band=0.3, group=None, gang=None, ring=True, lace=True, fade=None):
    """Lamellar relief on the surface voxels where where(P): rows of small tall plates (height ph,
    width about pw, refitted to each row's girth) round `axis` through c, staggered half a plate row to
    row and separated by grooves of width gw. Each row's lower edge stands proud over the top of the
    row below (the overlap); a raised lace (half-width lw) runs along the row at 0.62 of its height,
    through every plate. fade(P) scales the relief (to keep free edges full thickness). group(P) splits
    separate pieces (the tasset lames) so each row is fitted to its own piece; ring=True closes the
    plates seamlessly round the full circumference."""
    idx = np.nonzero(np.abs(f.d) < band)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    keep = where(Pk)
    idx = tuple(i[keep] for i in idx)
    Pk = Pk[keep]
    if len(Pk) == 0:
        return
    ax = _n(axis)
    rf_ = _n(np.asarray(ref, float) - ax * (np.asarray(ref, float) @ ax))
    rs = np.cross(ax, rf_)
    q = Pk - np.asarray(c, float)
    hgt = q @ ax
    x, y = q @ rf_, q @ rs
    ang = np.arctan2(y, x)
    r = np.hypot(x, y)
    row = np.floor(hgt / ph).astype(np.int64)
    fh = hgt / ph - row
    gid = np.zeros(len(Pk), np.int64) if group is None else group(Pk).astype(np.int64)
    if gang is not None:  # angle measured from each piece's centre line, so its plates sit symmetric on it
        ang = np.mod(ang - gang(gid) + math.pi, 2 * math.pi) - math.pi
    key = (row - row.min()) * 64 + gid
    _, inv = np.unique(key, return_inverse=True)
    Rv = (np.bincount(inv, r) / np.bincount(inv))[inv]
    if ring:
        n = np.maximum(np.round(2 * math.pi * Rv / pw), 6)
        col = ang / (2 * math.pi) * n
        pwe = 2 * math.pi * Rv / n
    else:
        col = ang * Rv / pw
        pwe = np.full(len(Pk), pw)
    col = col + 0.5 * np.mod(row, 2)
    ci = np.floor(col)
    fw = col - ci
    dh = np.minimum(fh, 1 - fh) * ph
    dv = np.minimum(fw, 1 - fw) * pwe
    gh = np.clip(1.0 - dh / gw, 0.0, 1.0)
    gv = np.clip(1.0 - dv / (0.8 * gw), 0.0, 1.0)
    disp = amp * np.maximum(gh, 0.8 * gv) - amp * 0.6 * (1 - fh)
    if lace:
        lz = 0.62
        cord = np.sqrt(np.clip(1 - (np.abs(fh - lz) * ph / lw) ** 2, 0.0, 1.0))
        L = cord  # a lace running along the row through every plate
        disp = disp * (1 - L) - amp * 0.75 * L
    if fade is not None:
        disp = disp * fade(Pk)
    f.d[idx] = (f.d[idx] + disp).astype(np.float32)


def sigil(f, W, r_ring, rays=8, lift=0.0, r_line=0.24, ray_len=1.0):
    """Legion sigil on a surface given by W(u, v, lift): a raised ring with fang-shaped rays."""
    rf = config.r_feature
    ring = [W(r_ring * math.cos(a), r_ring * math.sin(a), lift) for a in np.linspace(0, 2 * math.pi, 25)]
    for a, b in zip(ring[:-1], ring[1:]):
        f.add(Cone(a, b, rf(r_line)), k=0.06)
    for i in range(rays):
        a = 2 * math.pi * (i + 0.5) / rays
        p0 = W((r_ring + 0.1) * math.cos(a), (r_ring + 0.1) * math.sin(a), lift)
        p1 = W((r_ring + ray_len) * math.cos(a + 0.12), (r_ring + ray_len) * math.sin(a + 0.12), lift - 0.05)
        f.add(Cone(p0, p1, rf(r_line * 1.25), rf(r_line * 0.7)), k=0.05)


# ------------------------------------------------------------------ tasset skirt
def _ray_radius(prims, c, z, d, t_max=8.0, step=0.05):
    """Outermost radius from the vertical axis through c at height z along d where the hard union of
    prims is inside (0 if never)."""
    ts = np.arange(0.0, t_max, step)
    pts = np.array([c[0], c[1], z])[None, :] + ts[:, None] * np.asarray(d, float)[None, :]
    X, Y, Z = pts[:, 0], pts[:, 1], pts[:, 2]
    v = np.full(len(ts), 1e9)
    for q in prims:
        v = np.minimum(v, q(X, Y, Z))
    ins = np.nonzero(v < 0)[0]
    return float(ts[ins[-1]]) if len(ins) else 0.0


class Lame(Func):
    """One tasset lame in two straight runs: an upper sector shell from the waist out over the hip
    (top radius r0 to r1 at z_mid) and a lower one hanging on to the hem (r1 to r2)."""

    def __init__(self, c, ref, z_top, z_mid, z_bot, r0, r1, r2, t, hw):
        self.U = SectorShell((c[0], c[1], z_top), (c[0], c[1], z_mid), r0, r1, t, ref, hw, rr=0.2)
        self.Lw = SectorShell((c[0], c[1], z_mid + 0.02), (c[0], c[1], z_bot), r1, r2, t, ref, hw, rr=0.2)
        self.L, self.t, self.hw, self.r0, self.r1, self.r2 = z_top - z_bot, t, hw, r0, r1, r2
        lo = np.minimum(self.U.bbox()[0], self.Lw.bbox()[0])
        hi = np.maximum(self.U.bbox()[1], self.Lw.bbox()[1])
        super().__init__(lambda X, Y, Z: np.minimum(self.U(X, Y, Z), self.Lw(X, Y, Z)), lo, hi)

    def W(self, x, z, lift=0.0):
        """Point on the outer face at arc length x, distance z down from the top."""
        return self.U.W(x, z, lift) if z < self.U.L else self.Lw.W(x, z - self.U.L, lift)

    def outward(self, P):
        """True for points of P (n x 3) on the outer side of the lame's mid surface."""
        out = np.zeros(len(P), bool)
        for sh in (self.U, self.Lw):
            q = P - sh.a
            sa = q @ sh.w
            r = np.hypot(q @ sh.u, q @ sh.v)
            inside = (sa >= -0.3) & (sa <= sh.L + 0.3)
            out |= inside & (r >= sh.ra + (sh.rb - sh.ra) * sa / sh.L)
        return out


def tasset_lames(J, obstacles, z_top, z_mid, z_bot, t):
    """Fit the tasset ring: per slot a Lame hanging from the waist at z_top whose two runs clear the
    cuirass, hips and thighs (obstacle prims) all the way down. Returns (lames, flap, c)."""
    pel = J["pelvis"]
    c = np.array([pel[0], pel[1] + 0.1, 0.0])
    dth = 2 * math.pi / N_SLOTS
    gap = 0.085
    out = []
    zu = np.linspace(z_top, z_mid, 6)
    zl = np.linspace(z_mid, z_bot, 8)
    for k in range(N_SLOTS):
        th = k * dth
        hw = dth / 2 - gap / 2

        def req(z, extra):
            rr = 0.0
            for a in (th - hw * 0.85, th, th + hw * 0.85):
                rr = max(rr, _ray_radius(obstacles, c, z, np.array([math.sin(a), -math.cos(a), 0.0])))
            return rr + t / 2 + extra
        r0 = req(z_top, -0.05)  # sits on the cuirass at the waist, under the belt
        ru = [(i / (len(zu) - 1), req(z, 0.15)) for i, z in enumerate(zu)]
        r1 = max([r0 + 0.3] + [r0 + (q - r0) / fr for fr, q in ru[1:] if fr >= 0.35])
        rl = [(i / (len(zl) - 1), req(z, 0.18 + 0.25 * i / (len(zl) - 1))) for i, z in enumerate(zl)]
        r1 = max(r1, rl[0][1])
        r2 = max([r1 + 0.45] + [r1 + (q - r1) / fr for fr, q in rl[1:] if fr >= 0.2])
        ref = np.array([math.sin(th), -math.cos(th), 0.0])
        if k == 0:  # the flap: a little further out, in front of its neighbours' edges, hanging lowest
            out.append((ref, r0, r1, r2, hw * 0.85))
        else:
            out.append(Lame(c, ref, z_top, z_mid, z_bot, r0, r1, r2, t, hw))
    ref, r0, r1, r2, hw = out[0]
    n1, n2 = out[1], out[-1]
    r1 = max(r1, min(n1.r1, n2.r1)) + 0.3
    r2 = max(r2, min(n1.r2, n2.r2) + 0.3, r1 + 0.35)
    flap = Lame(c, ref, z_top, z_mid, z_bot - 0.3, r0 + 0.15, r1, r2, t, hw)
    return out[1:], flap, c


# ------------------------------------------------------------------ shield
class CurvedShield(Func):
    """Curved rectangular shield: a cylinder-segment plate (axis along `up`, centre of curvature behind
    the face at distance Rc), arc half-width hw, half-height hh, thickness t, rounded corners."""

    def __init__(self, c, nrm, up, Rc, hw, hh, t, rr=0.25):
        self.n = _n(nrm)
        self.b = _n(np.asarray(up, float) - self.n * (np.asarray(up, float) @ self.n))
        self.a = np.cross(self.b, self.n)
        self.Rc, self.hw, self.hh, self.t, self.rr = float(Rc), float(hw), float(hh), float(t), float(rr)
        self.ax = np.asarray(c, float) - self.n * self.Rc
        e = max(hw, hh) + t + 1.0
        super().__init__(self._d, np.asarray(c, float) - e, np.asarray(c, float) + e)

    def W(self, u, v, lift=0.0):
        """Point on the front face: arc length u, height v, lift above the face."""
        r = self.Rc + self.t / 2 + lift
        th = u / self.Rc
        return self.ax + self.a * math.sin(th) * r + self.n * math.cos(th) * r + self.b * v

    def normal(self, u):
        th = u / self.Rc
        return self.a * math.sin(th) + self.n * math.cos(th)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.ax[0], Y - self.ax[1], Z - self.ax[2]
        x = dx * self.a[0] + dy * self.a[1] + dz * self.a[2]
        y = dx * self.b[0] + dy * self.b[1] + dz * self.b[2]
        z = dx * self.n[0] + dy * self.n[1] + dz * self.n[2]
        r = np.sqrt(x * x + z * z)
        th = np.arctan2(x, z)
        rr = self.rr
        q0 = np.abs(th) * self.Rc - self.hw + rr
        q1 = np.abs(y) - self.hh + rr
        q2 = np.abs(r - self.Rc) - self.t / 2
        qa = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr
        return np.maximum(qa, q2)


def shield(f, c, nrm, seed):
    """Tower shield with a wrapping rim, bands, boss and sigil. Returns the shield."""
    t = config.fdm_pick(0.85, 1.2)
    rf = config.r_feature
    sh = CurvedShield(c, nrm, (0, 0, 1.0), 7.0, 3.7, 5.3, t)
    f.add(sh, k=0.0)
    W = sh.W
    # iron rim wrapping the edge: a tube centred in the thickness, proud of both faces
    hw, hh = sh.hw - 0.12, sh.hh - 0.12
    rim = [W(u, hh, -t / 2) for u in np.linspace(-hw, hw, 14)] + [W(hw, v, -t / 2) for v in np.linspace(hh, -hh, 18)][1:] \
        + [W(u, -hh, -t / 2) for u in np.linspace(hw, -hw, 14)][1:] + [W(-hw, v, -t / 2) for v in np.linspace(-hh, hh, 18)][1:]
    tube(f, rim, max(t * 0.5 + 0.22, rf(0.45)), k=0.05)
    # two riveted iron bands across the face
    for v in (3.0, -3.2):
        band = [W(u, v, 0.02) for u in np.linspace(-hw, hw, 15)]
        for a, b in zip(band[:-1], band[1:]):
            f.add(Box(lerp(a, b, 0.5), (0.5 * np.linalg.norm(b - a) + 0.05, 0.42, config.fdm_pick(0.18, 0.35)), 0.08,
                      np.stack([_n(b - a), sh.b, np.cross(_n(b - a), sh.b)], 1)), k=0.04)
        for u in np.linspace(-hw + 0.6, hw - 0.6, 5):
            f.add(Sphere(W(u, v, 0.18), rf(0.2)), k=0.03)
    if not config.FDM:  # plank seams between the bands
        for u in np.linspace(-2.6, 2.6, 5):
            f.sub(Cone(W(u, 2.4, 0.03), W(u, -2.6, 0.03), 0.06), k=0.03)
    # boss: riveted flange, a raised dome and a knob
    f.add(Disc(W(0, 0, 0.05), sh.n, 1.75, config.fdm_pick(0.32, 0.6), rr=0.12), k=0.04)
    for a in np.radians((45, 135, 225, 315)):
        f.add(Sphere(W(1.38 * math.cos(a), 1.38 * math.sin(a), 0.24), rf(0.2)), k=0.03)
    f.add(Inter(Sphere(W(0, 0, -0.75), 1.6), Plane(W(0, 0, 0.12), -sh.n), 0.05), k=0.1)
    f.add(Sphere(W(0, 0, 0.95), rf(0.38)), k=0.15)
    # sigil round the boss
    sigil(f, W, 2.1, rays=8, lift=0.02, r_line=0.24, ray_len=0.85)
    if config.FDM:  # FDM: the notch leaves a lip under 1.0 mm
        return sh
    # a hacked notch in the upper rim
    p0 = W(1.6, sh.hh + 0.1, 0.0)
    f.sub(Box(p0, (0.3, 0.5, t + 0.6), 0.05, np.stack([sh.a, sh.b, sh.n], 1)), k=0.03)
    return sh


# ------------------------------------------------------------------ war standard
def standard(f, T, seed):
    """War standard planted behind the soldier: pole with ferrule, rings and grip wrap, crossbar,
    finial, a banner in folds with the sigil, tassels."""
    rf = config.r_feature
    rp = config.r_haft(0.55)
    foot = np.array([6.6, 4.4, T - 0.2])
    topc = foot + np.array([-0.35, 0.2, 23.0])
    ax = _n(topc - foot)
    f.add(Cone(foot, topc, rp * 1.08, rp * 0.95), k=0.1)
    f.add(Ellipsoid(foot + np.array([0, 0, 0.2]), (1.2, 1.1, 0.45)), k=0.3)  # earth heaped round the foot
    f.add(Cone(foot + ax * 0.3, foot + ax * 1.4, rp * 1.35, rp * 1.18), k=0.05)  # iron ferrule
    for z in (1.45, 9.0, 12.2, 19.0):  # binding rings
        f.add(Torus(foot + ax * z, ax, rp * 1.05, rf(0.2)), k=0.03)
    if not config.FDM:  # leather wrap of the hand grip: a raised spiral
        pts = []
        u0 = _n(np.cross(ax, (1.0, 0, 0)))
        v0 = np.cross(ax, u0)
        for tt in np.linspace(0, 1, 60):
            a = tt * 2 * math.pi * 6
            pts.append(foot + ax * (9.2 + 2.8 * tt) + (u0 * math.cos(a) + v0 * math.sin(a)) * (rp * 1.0))
        for a, b in zip(pts[:-1], pts[1:]):
            f.add(Cone(a, b, 0.13), k=0.04)
    # spear-head finial and socket
    f.add(Cone(topc - ax * 0.2, topc + ax * 0.8, rp * 1.25, rp * 1.1), k=0.05)
    f.add(Torus(topc + ax * 0.05, ax, rp * 1.22, rf(0.2)), k=0.03)
    blade_c = topc + ax * 0.8
    f.add(Plate(blade_c, ax, _n(np.cross(ax, (0, 1.0, 0))), [(0, -0.55), (1.0, -0.75), (2.6, 0.0), (1.0, 0.75), (0, 0.55)],
                config.fdm_pick(0.7, 1.3), te=config.fdm_pick(0.6, 1.15), bevel=0.3), k=0.05)
    # crossbar below the finial, the banner hanging from it toward the figure's left
    cb = topc - ax * 1.2
    cside = _n(np.array([-0.45, 0.9, 0.0]))
    a0, a1 = cb - cside * 0.6, cb + cside * 5.4
    f.add(Cone(a0, a1, rf(0.42)), k=0.08)
    for e in (a0, a1):
        f.add(Sphere(e, rf(0.55)), k=0.05)
        f.add(Cone(e, e + _n(e - cb) * 0.45, rf(0.5), rf(0.32)), k=0.04)  # capped ends
    # banner: a cloth sheet under the crossbar in vertical folds deepening toward the swallowtail hem,
    # bellied back by the wind
    bt = config.fdm_pick(0.85, 1.6)
    bc = cb + cside * 2.4 - np.array([0, 0, 0.3])
    u, v = cside, np.array([0, 0, 1.0])
    poly = [(-2.2, 0.0), (2.6, 0.0), (2.6, -7.5), (2.1, -7.8), (1.3, -6.6), (0.5, -8.1), (-0.15, -8.1), (-1.0, -6.6),
            (-1.75, -7.8), (-2.2, -7.5)]  # swallowtail hem with blunted tips

    def wfun(x, y):
        dep = np.clip(-y / 8.0, 0.0, 1.0)
        return (0.1 + 0.3 * dep) * np.sin(2 * math.pi * x / 2.6 + 0.5 + 0.9 * dep) + 0.5 * dep ** 2
    cloth = Cloth(bc, u, v, poly, bt, wfun, 1.2)
    f.add(cloth, k=0.05)
    f.add(Cone(bc + u * -2.2 - v * 0.15, bc + u * 2.6 - v * 0.15, rf(0.42)), k=0.06)  # hem sleeve round the bar
    for x in (-1.4, 0.2, 1.8):  # loops over the crossbar
        f.add(Torus(bc + u * x + v * 0.2, u, 0.45, rf(0.22)), k=0.05)
    sigil(f, lambda x, y, lift=0.0: cloth.W(x, y - 2.6, lift), 0.9, rays=8, lift=-0.02,
          r_line=config.fdm_pick(0.22, 0.5), ray_len=0.6)
    if not config.FDM:  # a band along the hem
        hem = [cloth.W(x, -6.0, -0.03) for x in np.linspace(-2.0, 2.4, 11)]
        for a, b in zip(hem[:-1], hem[1:]):
            f.add(Cone(a, b, rf(0.2)), k=0.04)
    # tassel cords hanging from both crossbar ends
    for e, dx in ((a1, 0.15), (a0, -0.1)):
        c0 = e - np.array([0, 0, 0.4])
        c1 = c0 + np.array([dx, 0.05, -2.2])
        f.add(Cone(c0, c1, rf(0.28)), k=0.05)
        f.add(Sphere(c1, rf(0.42)), k=0.04)  # knot
        f.add(Cone(c1, c1 + np.array([0, 0, -1.1]), rf(0.32), rf(0.55)), k=0.05)
    INFO["standard_top"] = float(blade_c[2] + 2.6 - T)


def base_dressing(f, T, seed):
    rf = config.r_feature
    for (x, y, r) in ((-6.8, -5.4, 0.9), (-7.6, -3.9, 0.55), (6.9, -5.6, 0.7), (-3.5, 8.2, 0.8), (8.9, -1.6, 0.5)):
        f.add(Ellipsoid((x, y, T + 0.1), (r * 1.2, r, r * 0.65)), k=0.2)
    # a spent arrow lying on the ground, snapped
    a = np.array([-2.0, -8.6, T + 0.35])
    d = _n(np.array([1.0, 0.25, 0.0]))
    f.add(Cone(a, a + d * 5.0, config.r_haft(0.45)), k=0.08)
    side = np.cross((0, 0, 1.0), d)
    for sg in (-1, 1):  # fletching vanes
        f.add(Box(a + d * 4.3 + side * sg * 0.45 + np.array([0, 0, 0.15]), (0.8, 0.35, config.fdm_pick(0.3, 0.5)), 0.1,
                  np.stack([d, side, (0, 0, 1.0)], 1)), k=0.05)
    f.add(Cone(a + d * 5.0, a + d * 5.6 + side * 0.15, config.r_haft(0.45), rf(0.3)), k=0.05)  # splintered end


# ------------------------------------------------------------------ model
def build(seed=711):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.12)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    pel = J["pelvis"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    rf = config.r_feature

    tor = torso_ops(J, chest_mul=1.12)
    ops, det, legs = tor + bk.torso_extra_ops(J), [], []
    for sx in (-1, 1):
        ops += bk.arm_ops(J, sx, sleeve=1.06)
        lo_ = bk.leg_ops(J, sx, trouser=1.05)
        legs += lo_
        ops += lo_
        b, d = bk.boot_ops(J, sx, ground=g, top=0.42, cuff=False, sole_fdm=0.5)
        ops += b
        det += [q for q in d if not (config.FDM and q[0] == "sub")]  # FDM: no welt groove over the sole
    hb, hd, ears, Ph = head_ops(J)
    helm = helm_ops(J, Ph)
    rh, lh = J[("hand", -1)], J[("hand", 1)]
    u = _n(SWORD_DIR)
    fb_r = bk.grip_ops(rh, u, (-1.0, 0.15, 0.3), config.r_haft(0.45), s=s * 1.05, thumb_end=1)
    sh_n = _n(SHIELD_N)
    fb_l, fd_l = fist_ops(lh, (0.05, 0.1, 1.0), _n(np.cross(sh_n, (0, 0, 1.0))) * -1.0, s=s * 1.05, rh=0.4)
    tip = rh + u * (0.9 + GRIP / 2 + BLADE)

    # tasset lames fitted round the hips and thighs, hung from the waist under the belt
    lt = config.fdm_pick(1.0, 1.3)
    z_top = pel[2] + 2.15 * s
    z_mid = pel[2] + 0.15 * s
    z_bot = J[("knee", 1)][2] + 0.9
    cuir_low = Ellipsoid(Pp((0, -0.25, 2.4)), np.array([3.2, 2.5, 2.0]) * s, Rp)
    obst = [q for _op, q, _k in tor[:2]] + [cuir_low] + [q for _op, q, _k in legs]
    lames, flap, tc = tasset_lames(J, obst, z_top, z_mid, z_bot, lt)

    allops = ops + det + hb + hd + ears + helm + fb_r + fb_l + [("add", q, 0) for q in lames + [flap]]
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.4, np.max(his, 0) + 1.4
    lo = np.minimum(lo, tip - 2.0)
    hi = np.maximum(hi, tip + 2.0)
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], H + 27.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)

    # ---- cloth wraps round the calves (under the greaves, visible behind them)
    if not config.FDM:
        for sx in (-1, 1):
            kn, an = J[("knee", sx)], J[("ankle", sx)]
            axs = _n(an - kn)
            M = _basis(axs, (0, 0, 1.0))
            for j in range(5):
                pts = []
                for tt in np.linspace(0, 1, 13):
                    a = tt * 2 * math.pi
                    c0 = lerp(kn, an, 0.2 + 0.075 * j + 0.06 * tt)
                    q = f.surface_point(c0, M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a), t_max=3.0)
                    if q is not None:
                        pts.append(q)
                for a_, b_ in zip(pts[:-1], pts[1:]):
                    if np.linalg.norm(b_ - a_) < 1.2:
                        f.add(Cone(a_, b_, 0.13), k=0.06)

    # ---- lamellar cuirass: a shell over chest, belly and back flaring over the hips, then plates
    f.add(Ellipsoid(Pc((0, -0.1, -0.2)), np.array([3.65, 2.7, 3.25]) * s, Rc), k=0.5)
    f.add(cuir_low, k=0.6)
    f.add(Ellipsoid(Pc((0, 0.5, 0.2)), np.array([3.45, 2.3, 3.05]) * s, Rc), k=0.5)
    arms = [(J[("sh", sx)], J[("elbow", sx)]) for sx in (-1, 1)]
    z_lo, z_hi = z_top - 0.4, J["neck"][2] - 0.9 * s

    def cuirass_zone(X):
        ok = (X[:, 2] > z_lo) & (X[:, 2] < z_hi)
        ok &= np.hypot(X[:, 0] - pel[0], X[:, 1] - pel[1]) < 5.6 * s
        for a, e in arms:
            ab = e - a
            tt = np.clip(((X - a) @ ab) / float(ab @ ab), -0.2, 1.0)
            dd = np.linalg.norm(X - a - np.outer(tt, ab), axis=1)
            ok &= dd > 1.75 * s
        return ok
    ph, pw, gw = config.fdm_pick(1.12, 1.45), config.fdm_pick(0.62, 1.0), config.fdm_pick(0.12, 0.24)
    amp, lw = config.fdm_pick(0.12, 0.17), config.fdm_pick(0.12, 0.22)
    lamellar(f, cuirass_zone, pel, up_c, fwd_c, ph, pw, gw, amp, lw)
    # ---- tasset lames and the front flap
    for lm in lames:
        f.apply(lm, "add", 0.15)
    dth = 2 * math.pi / N_SLOTS

    def lame_zone(X):  # the outer faces of the lames only: the inner faces stay plain and full thickness
        d = np.full(len(X), 1e9)
        out = np.zeros(len(X), bool)
        for lm in lames:
            d = np.minimum(d, lm(X[:, 0], X[:, 1], X[:, 2]))
            out |= lm.outward(X)
        return (d < 0.22) & out & (X[:, 2] < z_top - 0.45)

    def lame_group(X):
        th = np.arctan2(X[:, 0] - tc[0], -(X[:, 1] - tc[1]))
        return np.mod(np.round(th / dth), N_SLOTS)
    hw_l = lames[0].hw

    def lame_fade(X):  # plain, full-thickness hems and side edges
        th = np.arctan2(X[:, 0] - tc[0], -(X[:, 1] - tc[1]))
        rel = np.mod(th - lame_group(X) * dth + math.pi, 2 * math.pi) - math.pi
        r = np.hypot(X[:, 0] - tc[0], X[:, 1] - tc[1])
        edge = (hw_l - np.abs(rel)) * r
        return np.clip((X[:, 2] - z_bot) / 0.35, 0.0, 1.0) * np.clip((edge - 0.08) / 0.25, 0.0, 1.0)
    lamellar(f, lame_zone, (tc[0], tc[1], z_bot - 1.3 * gw), (0, 0, 1.0), (0, -1.0, 0), ph, pw, gw, amp, lw, group=lame_group,
             gang=lambda gi: gi * dth, ring=False, fade=lame_fade)
    f.apply(flap, "add", 0.15)
    fz = flap.L
    lw_ = flap.Lw
    f.add(SectorShell(lw_.a + lw_.w * (lw_.L - 0.35), lw_.a + lw_.w * lw_.L, lw_.ra + (lw_.rb - lw_.ra) * (lw_.L - 0.35) / lw_.L,
                      lw_.rb, lt + 0.3, lw_.u, lw_.hw + 0.02, rr=0.12), k=0.05)  # weighted hem
    for x in (-0.95, 0.95):  # raised binding down both edges of the flap
        pts = [flap.W(x * flap.r0 * flap.hw, z, -0.05) for z in np.linspace(0.7, fz - 0.4, 8)]
        tube(f, pts, rf(0.24), k=0.06)
    sigil(f, lambda x, y, lift=0.0: flap.W(x, fz * 0.58 - y, lift), 0.6, rays=8, lift=-0.03,
          r_line=config.fdm_pick(0.18, 0.5), ray_len=0.42)

    # belt and buckle at the waist, over the tops of the lames
    wc = np.array([pel[0], pel[1], pel[2] + 2.22 * s])
    belt = surface_ring(f, wc, Rp @ np.array([0, 0.1, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4, n=48, out=0.0, t_max=7.0)
    add_strap(f, belt, wc, config.fdm_min(0.85 * s, 1.3), config.fdm_min(0.6, 1.0), k=0.16)
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(front + nq * 0.22, (0.65, 0.6, config.fdm_min(0.2, 0.5)), 0.1, Mb), k=0.05)
        f.sub(Box(front + nq * 0.45, (0.38, 0.32, 0.2), 0.05, Mb), k=0.03)
        rside = max(belt, key=lambda q: q @ _n(Rp @ np.array([-1.0, 0.6, 0])))  # pouch on the right hip
        nq = grad(f, rside)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mp = np.stack([uu, np.cross(nq, uu), nq], 1)
        pc = rside + nq * 0.6 - np.array([0, 0, 0.8])
        f.add(Box(pc, (0.8, 0.9, 0.48), 0.32, Mp), k=0.12)
        f.add(Box(pc + nq * 0.4 + np.array([0, 0, 0.42]), (0.84, 0.5, config.fdm_min(0.14, 0.5)), 0.16, Mp), k=0.05)

    # ---- pauldrons, laced vambraces, greaves
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        out = _n(Rc @ np.array([sx * 1.0, 0.05, 0.6]))
        pauldron(f, sh + out * 0.55, out, up=up_c, r=1.8 * s, lames=2)
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        axf = _n(wr - el)
        Lf = float(np.linalg.norm(wr - el))
        v0, v1 = el + axf * 0.38 * Lf, wr + axf * 0.12
        f.add(Cone(v0, v1, 0.98 * s, 0.76 * s), k=0.12)
        for t_, r_ in ((0.0, 0.99), (1.0, 0.77)):
            f.add(Torus(lerp(v0, v1, t_), axf, (r_ + 0.03) * s, rf(0.2)), k=0.04)  # rolled edges
        if not config.FDM:  # criss-cross lacing up the inside of the vambrace
            inner = bk._perp(np.array([-sx * 0.6, 0.2, 0.8]), axf)
            sd = np.cross(axf, inner)
            for i in range(4):
                a = lerp(v0, v1, 0.12 + 0.2 * i)
                b = lerp(v0, v1, 0.22 + 0.2 * i)
                rr_ = (0.98 - 0.22 * (0.17 + 0.2 * i)) * s + 0.04
                for sg in (-1, 1):
                    p0 = a + (inner * math.cos(0.32) + sd * sg * math.sin(0.32)) * rr_
                    p1 = b + (inner * math.cos(0.32) - sd * sg * math.sin(0.32)) * rr_
                    f.add(Cone(p0, p1, 0.11), k=0.03)
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        axs = _n(an - kn)
        Ls = float(np.linalg.norm(an - kn))
        kfw = bk._perp(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]), axs)
        gt = config.fdm_pick(0.6, 1.05)
        g0, g1 = kn + axs * 0.55 * s, kn + axs * 0.5 * Ls
        greave = SectorShell(g0, g1, 1.12 * s, 0.95 * s, gt, kfw, 1.85, rr=0.2)
        f.add(Cone(g0, g1, (1.12 * s - gt / 2) * 0.98, (0.95 * s - gt / 2) * 0.98), k=0.2)  # padding under the plate
        f.add(greave, k=0.12)
        ridge = [greave.W(0.0, z, -0.05) for z in np.linspace(0.3, greave.L - 0.2, 6)]
        tube(f, ridge, rf(0.22), k=0.12)  # centre ridge
        for z in (0.12, greave.L - 0.1):  # rolled top and bottom edges
            pts = [greave.W(x, z, -gt * 0.5) for x in np.linspace(-1.7, 1.7, 9) * (1.1 * s)]
            tube(f, pts, rf(0.2), k=0.05)
        f.add(Ellipsoid(kn + kfw * 0.75 * s, np.array([1.05, 0.55, 1.0]) * s, _basis(kfw, (0, 0, 1.0))[:, [0, 2, 1]]), k=0.15)  # knee cop
        f.add(Sphere(kn + kfw * 1.25 * s, rf(0.3)), k=0.08)  # boss on the cop
        for t_ in (0.3, 0.72):  # straps round the back of the calf
            c0 = lerp(g0, g1, t_)
            ring = surface_ring(f, c0, axs, -kfw, 0.0, n=11, arc=(-1.35, 1.35), t_max=3.5)
            add_strap(f, ring, c0, config.fdm_min(0.42, 1.1), config.fdm_min(0.22, 0.8), closed=False, k=0.06, max_gap=1.5)

    # ---- head, ears, helm
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in ears:
        f.apply(q, op, k)
    for op, q, k in helm:
        f.apply(q, op, k)

    # ---- shield on the left forearm, the hand on its grip behind
    el, wr = J[("elbow", 1)], J[("wrist", 1)]
    fa = lerp(el, wr, 0.6)
    sc_c = fa + sh_n * (1.1 * s + config.fdm_pick(0.85, 1.2) / 2 + 0.3) + np.array([0, 0, -0.6])
    shield(f, sc_c, sh_n, seed + 5)
    axf = _n(wr - el)
    for t_ in (0.3, 0.85):
        f.add(Torus(lerp(el, wr, t_), axf, 1.08 * s, rf(0.3)), k=0.06)  # enarmes
    for op, q, k in fb_l + fd_l:
        f.apply(q, op, k)

    # ---- sword, levelled past the shield's right edge, in a knuckled grip
    longsword(f, tip, -u, (1.0, 0.0, 0.15), blade=BLADE, grip=GRIP)
    INFO["sword_tip"] = float(tip[2] - H)
    for op, q, k in fb_r:
        f.apply(q, op, k)

    # ---- skin texture on the face
    hc = J["head"]
    idx = np.nonzero(np.abs(f.d) < 0.35)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    near = np.linalg.norm(Pk - hc, axis=1) < 2.9 * J["hs"]
    idx = tuple(i[near] for i in idx)
    Pk = Pk[near]
    nA = Noise3(0.7, seed + 3)
    f.d[idx] = (f.d[idx] + 0.035 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)

    standard(f, H, seed)
    base_dressing(f, H, seed)

    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the helm crest, sword and standard rise above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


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
