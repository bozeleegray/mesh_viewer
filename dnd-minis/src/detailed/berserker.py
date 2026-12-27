"""Berserker (#1047), Medium, 25 mm base: a northern bear-warrior gone over into the rage.

- Pose: storming over a beaten foe's shield, the left foot stamping it into the mud; the greataxe swung back and up in the
  right fist, the left hand thrown out, open, daring the next one. He is roaring. He has not noticed the two arrows.
- Bear pelt: the bear's upper jaw juts over his brow, its fangs hang above his eyes, the forepaws lie over his
  shoulders with the claws on his chest, and the hide streams out behind him.
- Bare torso with a long scar across it, a forked, braided beard, arm rings, leather bracers, a fur kilt on a broad belt
  with a ring buckle, a drinking horn at the hip, cloth leg wraps and low boots.
- Greataxe: a broad bearded blade, a spike behind the eye, a bound grip.
- Base: heath with stones, the round shield split to the boss, a dropped helmet, a broken spear.

FDM: thicker hide, haft, fingers and beard; the plain lock fur; no teeth in the man's mouth.

SRD 5.2 (CC-BY-4.0) gives the size, hit points and weapon. The sculpt is an original design. Limbs are the swept sections of
the Ghoul, the face is the human kit's, the fur is the Bugbear's, the arrows and stones are the Knight's.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. Heights are above the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base, heightfield
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix, smax
from detailed.assassin import Sheet
from detailed.bugbear import StrandFur
from detailed.canine import FurRegion, _basis, _n, _smoothstep, fur_pass
from detailed.death_knight import _finger, _local
from detailed.folk import Torus
from detailed.ghoul import _frame, _hand, _Seg
from detailed.human import boot_ops, head_ops
from detailed.knight import _arrow, _block
from detailed.loft import no_specks
from detailed.orc_warrior import AxeBlade
from detailed.undead import Tube, ik, spline

META = {"name": "Berserker", "diam": 25.0, "size": "M", "height": 23.6, "color": (158, 126, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "berserker",
        "weapons": ["greataxe"], "gear": ["bear pelt", "arm rings", "bracers", "ring belt", "drinking horn", "leg wraps", "split shield",
        "broken spear", "helmet"], "armor": "hide",
        "features": ["bear-head hood", "braided beard", "open mouth", "scars", "muscular", "arrow wounds"],
        "pose": "storming over a fallen shield, greataxe swung back, left hand thrown out, roaring"}
INFO = {}
pick = config.fdm_pick
UP = np.array([0, 0, 1.0])
V = lambda *a: np.array(a, float)  # noqa: E731

# ------------------------------------------------------------------ rig
O, RT = V(0.1, -0.2, 12.2), rot_matrix(0, 0, -24) @ rot_matrix(13, 0, 0)   # waist; left shoulder forward, leaning in
W = lambda *p: O + RT @ V(*p)  # noqa: E731
D_ = lambda *p: RT @ V(*p)  # noqa: E731
STEP = 1.55                                                              # top of the shield under the left foot
HIP = {-1: V(-1.65, 0.75, 11.0), 1: V(1.75, -0.2, 11.0)}
ANK = {-1: V(-3.7, 5.2, 1.3), 1: V(2.7, -4.0, STEP + 1.3)}
TOE = {-1: _n((-0.7, -0.75, 0)), 1: _n((0.1, -1.0, 0))}
KNEE = {-1: ik(HIP[-1], ANK[-1], 5.6, 5.6, V(-0.7, -1, 0.1)), 1: ik(HIP[1], ANK[1], 5.6, 5.5, V(0.35, -1, 0.3))}
SH = {s: W(s * 3.75, 0.1, 5.7) for s in (-1, 1)}
HAND = {-1: V(-6.7, 0.7, 20.4), 1: V(7.0, -5.3, 18.4)}                     # the right grips the haft, the left is the wrist
EL = {-1: ik(SH[-1], HAND[-1], 4.5, 4.6, V(-0.8, 0.5, -0.9)), 1: ik(SH[1], HAND[1], 4.5, 4.4, V(0.5, 0.5, -0.9))}
AX = _n(V(0.14, 0.42, 0.9))                                              # haft, from the butt to the eye
EYE = HAND[-1] + AX * 7.6
HC = W(0.1, -1.35, 9.2)
RH = rot_matrix(0, 0, -2) @ rot_matrix(-13, 0, 0)
HS = 0.9
P = lambda x, y, z: HC + RH @ (V(x, y, z) * HS)  # noqa: E731
RB = rot_matrix(-19, 0, 0)                                               # the bear's head is pushed back on his own
B = lambda x, y, z: P(*(RB @ V(x, y, z) + V(0, 0.45, 0.15)))  # noqa: E731


# ------------------------------------------------------------------ bear pelt (furred before the man is added)
def _hood(f):
    E = lambda c, r, R=np.eye(3): Ellipsoid(B(*c), V(*r) * HS, RH @ RB @ R)  # noqa: E731
    F = lambda c, r: Ellipsoid(P(*c), V(*r) * HS, RH)  # noqa: E731
    f.add(E((0, 0.75, 1.0), (2.6, 2.75, 2.35)))                                     # skull of the bear over his own
    f.add(E((0, -1.75, 2.35), (1.75, 1.5, 1.0)), k=0.6)                               # forehead
    f.add(E((0, -2.8, 1.95), (1.15, 1.55, 0.8), rot_matrix(8, 0, 0)), k=0.5)            # muzzle
    for s in (-1, 1):
        f.add(E((s * 0.95, -2.2, 1.75), (0.75, 1.5, 0.62)), k=0.35)                    # upper lip
        f.add(E((s * 1.05, -1.75, 2.95), (0.62, 0.8, 0.4), rot_matrix(0, s * 22, 0)), k=0.3)   # brow
        f.add(F((s * 2.15, 0.6, -0.9), (0.75, 1.55, 2.2)), k=0.5)                    # cheek of the hide beside his face
        f.add(E((s * 1.95, 0.7, 3.05), (0.95, 0.6, 0.95), rot_matrix(0, s * 28, 0)), k=0.25)      # ears
        f.sub(E((s * 2.05, 0.1, 3.2), (0.52, 0.42, 0.52), rot_matrix(0, s * 28, 0)), k=0.12)
    f.add(F((0, 1.9, -1.4), (2.2, 1.5, 2.4)), k=0.8)                                   # neck of the hide
    f.sub(F((0, -2.7, -0.75), (1.8, 2.8, 2.15)), k=0.25)                                 # room for the face


def _cape(f):
    nu, nv = 110, 150
    u, v = np.meshgrid(np.linspace(-1, 1, nu), np.linspace(0, 1, nv), indexing="ij")
    hem = np.interp(u, (-1, -0.8, -0.55, -0.35, -0.12, 0.1, 0.35, 0.6, 0.82, 1), (0.98, 1.0, 0.82, 0.9, 0.85, 0.95, 0.84, 0.88, 1.0, 0.97))
    q = v * hem
    c = np.array(spline([W(0, 1.7, 7.3), W(0.1, 2.75, 4.6), W(0.3, 3.7, 1.6), V(1.6, 6.0, 8.6), V(2.7, 7.6, 5.0)], 20))
    t = np.linspace(0, 1, len(c))
    C = np.stack([np.interp(q, t, c[:, i]) for i in range(3)], -1)
    wd = np.interp(q, (0, 0.15, 0.45, 0.75, 1), (2.6, 3.5, 3.5, 3.9, 4.5))
    sd = _n(V(RT[0, 0], RT[1, 0], 0) + V(0, 0.12, 0))
    bk = np.cross(UP, sd)
    fold = 0.55 * np.sin(5.2 * u + 1.6 * q) * q
    S = C + (wd * u)[..., None] * sd + (fold - 0.9 * u * u * (1 - 0.6 * q))[..., None] * bk
    f.add(Sheet(S, pick(1.15, 1.5)), k=0.3)
    for i in (0, nu - 1):                                                       # hind paws at the corners
        a, b = S[i, int(nv * 0.8)], S[i, -1]
        d = _n(b - a)
        f.add(Cone(a, b + d * 0.7, 0.85, 0.75), k=0.35)
        f.add(Ellipsoid(b + d * 0.9, (0.95, 0.72, 0.75), _frame(d, bk)), k=0.2)
    return S


def _mantle(f):
    """Shoulders of the hide, and the forelegs hanging down over the chest. Returns the paws."""
    out = []
    for s in (-1, 1):
        f.add(Ellipsoid(W(s * 2.35, 0.95, 6.35), (2.2, 1.8, 1.15), RT @ rot_matrix(0, s * 16, 0)), k=0.6)
        q = spline([W(s * 2.4, 0.4, 7.0), W(s * 2.75, -1.35, 6.6), W(s * 2.85, -2.45, 5.3), W(s * 2.75, -2.75, 4.1)], 6)
        f.add(Tube(q, list(np.linspace(1.0, 0.68, len(q)))), k=0.25)
        d = _n(q[-1] - q[-3])
        f.add(Ellipsoid(q[-1] + d * 0.35, (0.98, 0.68, 0.8), _frame(d, D_(0, -1, 0))), k=0.15)
        out.append((q[-1] + d * 0.35, d))
    return out


def _kilt(f):
    nu, nv = 300, 80
    g, v = np.meshgrid(np.linspace(0, 2 * math.pi, nu), np.linspace(0, 1, nv), indexing="ij")
    q = v * (1 - 0.14 * np.abs(np.sin(4.5 * g + 0.6)) - 0.12 * np.sin(2 * g + 1))
    fold = 0.24 * np.sin(8 * g) * q
    x = (2.4 + 1.6 * q + fold) * np.sin(g) + 0.15
    y = -(1.9 + 1.7 * q + fold) * np.cos(g) + 0.15
    # over the lifted, leading thigh the hide rides forward
    y = y - 0.9 * q * np.exp(-((g - 0.5) / 0.6) ** 2)
    f.add(Sheet(np.stack([x, y, 11.9 - 4.3 * q], -1), pick(1.1, 1.45)), k=0.1)


def _pelt(f, seed):
    _hood(f)
    S = _cape(f)
    paws = _mantle(f)
    _kilt(f)
    a = pick(0.2, 0.13)
    mid, end = S[S.shape[0] // 2, 60], S[S.shape[0] // 2, -1]
    back = [(W(-1.8, 2.6, 5.5), V(0.2, 6.2, 6.0), 3.2), (W(1.8, 2.6, 5.5), V(5.0, 6.2, 6.0), 3.2)]
    regs = [StrandFur(back, _n(end - mid), 0.55, 1.6, a, seed + 1, strand=0.26),
            StrandFur([(W(-3.4, 0.6, 6.4), W(3.4, 0.6, 6.4), 2.4)], D_(0, 0.1, -1), 0.5, 1.2, a, seed + 2, strand=0.26),
            StrandFur([(P(0, 1.0, 1.4), P(0, 1.4, -2.0), 3.3)], RH @ _n(V(0, 0.75, -0.7)), 0.45, 1.2, a, seed + 3, strand=0.24),
            StrandFur([(B(0, -1.6, 2.4), B(0, -2.9, 2.2), 1.7)], RH @ V(0, 1, 0.1), 0.35, 0.8, a * 0.45, seed + 4, strand=0.22),
            StrandFur([(V(-2.6, 0, 11), V(-2.6, 0, 8), 3.0), (V(2.6, 0, 11), V(2.6, -0.6, 8), 3.0)], (0, 0, -1), 0.5, 1.4, a, seed + 5, strand=0.26)]
    fur_pass(f, regs, FurRegion([], (0, 0, 1), 1.0, 1.0, 0.0, seed), quiet=[(B(0, -4.1, 2.0), B(0, -4.1, 2.0), 0.7)], band=0.9)
    # nose, dead eyes, fangs
    f.add(Ellipsoid(B(0, -4.2, 2.3), V(0.62, 0.42, 0.42) * HS, RH @ RB), k=0.08)
    for s in (-1, 1):
        f.sub(Sphere(B(s * 0.27, -4.58, 2.25), pick(0.13, 0.15)), k=0.04)
        f.sub(Ellipsoid(B(s * 0.98, -2.6, 2.8), V(0.3, 0.42, 0.24) * HS, RH @ RB), k=0.08)
        f.add(Cone(B(s * 0.72, -3.5, 1.6), B(s * 0.74, -3.65, 0.45), pick(0.45, 0.54), pick(0.33, 0.52)), k=0.05)
        for y in (-2.75, -2.15) if not config.FDM else ():
            f.add(Cone(B(s * 1.12, y, 1.45), B(s * 1.1, y, 0.85), 0.36, 0.3), k=0.04)
    # claws
    for i in (0, -1):
        b, d = S[i, -1], _n(S[i, -1] - S[i, int(S.shape[1] * 0.8)])
        paws.append((b + d * 0.9, d))
    for c, d in paws:
        fr = D_(0, -1, 0) if c[1] < 2 else V(0.2, 1, 0)
        M = _frame(d, fr)
        for j in (-1.5, -0.5, 0.5, 1.5) if not config.FDM else (-1, 0, 1):
            p = c + M @ V(j * pick(0.42, 0.62), 0.15, 0.55)
            f.add(Cone(p, p + M @ V(j * 0.06, 0.18, 0.62), pick(0.36, 0.55), pick(0.34, 0.53)), k=0.05)
            e = p + M @ V(j * 0.06, 0.18, 0.62)
            f.add(Cone(e, e + M @ V(0, -0.22, 0.4), pick(0.34, 0.53), pick(0.24, 0.5)), k=0.02)


# ------------------------------------------------------------------ the man
def _trunk(f):
    E = lambda c, r, R=np.eye(3): Ellipsoid(W(*c), r, RT @ R)  # noqa: E731
    o = OpList()
    o.add(Ellipsoid(V(0.1, 0.2, 11.0), (2.75, 2.0, 1.8)), 0.0)
    o.add(E((0, 0, 1.4), (2.6, 1.85, 2.4)), 0.9)
    o.add(E((0, 0, 4.1), (3.15, 2.15, 2.6)), 1.0)
    for s in (-1, 1):
        o.add(E((s * 2.55, 0.45, 3.5), (1.0, 1.45, 2.5), rot_matrix(0, -s * 14, 0)), 0.6)       # lats
        o.add(E((s * 1.45, -1.5, 4.75), (1.62, 0.95, 1.2), rot_matrix(6, -s * 10, 0)), 0.3)       # pectorals
        o.add(Cone(W(s * 0.8, 0.6, 7.3), W(s * 3.2, 0.2, 6.2), 1.1, 0.95), 0.6)                    # trapezius
        for i, z in enumerate((2.55, 1.6, 0.65)):                                               # belly
            o.add(E((s * 0.58, -1.62 + 0.04 * i, z), (0.58, 0.45, 0.5)), 0.13)
        for z in (3.25, 2.6, 1.95):                                                            # serratus
            o.add(E((s * 2.35, -1.15, z), (0.3, 0.6, 0.32), rot_matrix(25, 0, -s * 35)), 0.15)
        o.add(E((s * 1.75, -1.15, 1.0), (0.8, 0.75, 1.5), rot_matrix(0, s * 10, 0)), 0.35)       # obliques
        o.add(Cone(W(s * 0.35, -1.85, 5.95), W(s * 2.9, -0.7, 6.35), 0.36, 0.34), 0.25)           # collarbones
    o.add(Cone(W(0, 0.1, 6.1), P(0, 0.1, -1.2), 1.35, 1.2), 0.6)
    f.apply_ops(o.ops)
    # scar: a sunk line with raised lips from the right pectoral to the left hip
    pts = []
    for t in np.linspace(0, 1, 11):
        p = f.surface_point(W(-1.6 + 2.9 * t, -0.6, 4.4 - 3.4 * t), D_(0, -1, 0), t_max=4.0)
        if p is not None:
            pts.append(p)
    if len(pts) > 2:
        f.add(Tube([p + D_(0, 0.12, 0) for p in pts], [pick(0.3, 0.34)] * len(pts)), k=0.1)
        f.sub(Tube([p + D_(0, -0.14, 0) for p in pts], [pick(0.15, 0.2)] * len(pts)), k=0.05)


def _legs(f):
    J = {"s": 1.0}
    for s in (-1, 1):
        h, k, a = HIP[s], KNEE[s], ANK[s]
        fr = _n(_n(k - h) - _n(a - k) + 0.3 * TOE[s])
        f.add(_Seg(h, k, fr, [(0, 1.7, 1.75, 0), (0.3, 1.62, 1.7, 0.1), (0.7, 1.2, 1.25, 0.05), (1, 1.02, 1.05, 0)]), k=0.5)
        f.add(_Seg(k, a, fr, [(0, 1.0, 1.05, 0), (0.28, 1.12, 1.28, -0.2), (0.65, 0.85, 0.92, -0.08), (1, 0.75, 0.78, 0)]), k=0.25)
        f.add(Ellipsoid(k + fr * 0.55, (0.72, 0.5, 0.75), _frame(_n(k - h) + _n(a - k), fr)), k=0.25)
        for i in range(3 if s < 0 else 0):                      # trouser creases behind the knee and over the thigh
            c = h + (k - h) * (0.55 + 0.15 * i)
            f.sub(Torus(c - fr * 0.35, _n(k - h) + 0.35 * fr, 1.42 - 0.13 * i, 0.12), k=0.12)
        # leg wraps: a flat band wound up the calf, crossed by a cord
        ax = _n(a - k)
        for i in range(6):
            t = 0.24 + 0.115 * i
            r = float(np.interp(t, (0.2, 0.3, 0.65, 1), (1.18, 1.2, 0.93, 0.82)))
            c = k + (a - k) * t - fr * 0.13
            tilt = _n(ax + 0.22 * np.cross(ax, fr))
            f.add(Cone(c - tilt * 0.14, c + tilt * 0.2, r + pick(0.04, 0.06), r - 0.04), k=0.07)
        c = k + (a - k) * 0.17
        f.add(Torus(c - fr * 0.1, ax, 1.08, pick(0.33, 0.45)), k=0.08)
        J[("knee", s)], J[("ankle", s)], J[("toe", s)] = k, a, TOE[s]
        body, det = boot_ops(J, s, cuff=False, top=0.2, ground=a[2] - 1.3)
        f.apply_ops(body)
        f.apply_ops(det)


def _belt(f):
    c = V(0.1, 0.05, 12.15)
    n = _n(V(0.02, -0.12, 1))
    ext = V(4.2, 4.0, 1.8)

    def band(X, Y, Z):
        x, y, z = X - c[0], Y - c[1], (X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z - c[2]) * n[2]
        r = np.sqrt((x / 3.15) ** 2 + (y / 2.65) ** 2)
        edge = 0.1 * _smoothstep(0.42, 0.55, np.abs(z))
        return smax((r - 1) * 2.8 - 0.25 - edge, np.abs(z) - 0.74, 0.3) * 0.85
    f.add(Func(band, c - ext, c + ext), k=0.05)
    b = c + V(0, -2.95, 0.36)
    f.add(Torus(b, V(0, -1, 0.1), 0.72, pick(0.3, 0.42)), k=0.05)
    f.add(Cone(b + V(0, 0, 0.72), b + V(0.1, -0.12, -0.75), pick(0.24, 0.42)), k=0.05)
    # drinking horn hung at the right hip
    q = spline([c + V(-3.0, -1.5, 0.1), c + V(-3.6, -2.0, -1.2), c + V(-3.7, -2.7, -2.4), c + V(-3.3, -3.5, -3.2)], 5)
    f.add(Tube(q, list(np.linspace(0.8, pick(0.28, 0.5), len(q)))), k=0.06)
    f.add(Torus(q[0], _n(q[1] - q[0]), 0.68, pick(0.24, 0.36)), k=0.05)
    f.add(Torus(q[7], _n(q[8] - q[6]), 0.55, pick(0.22, 0.34)), k=0.05)


def _arms(f):
    for s in (-1, 1):
        sh, e, h = SH[s], EL[s], HAND[s]
        wr = e + (h - e) * (0.8 if s < 0 else 1.0)
        inn = _n(_n(h - e) - _n(e - sh))                       # inside of the elbow: the biceps side
        ua, fa = _n(e - sh), _n(wr - e)
        f.add(_Seg(sh, e, inn, [(0, 1.2, 1.25, 0), (0.25, 1.05, 1.15, 0.02), (0.52, 0.95, 1.18, 0.1), (0.8, 0.78, 0.85, 0.0), (1, 0.82, 0.76, -0.05)]), k=0.45)
        lat = _n(D_(s, 0, 0.7) - ua * (D_(s, 0, 0.7) @ ua))
        f.add(Ellipsoid(sh + ua * 0.55 + lat * 0.35, (1.2, 1.1, 1.65), _frame(ua, lat)), k=0.3)          # deltoid
        f.add(Ellipsoid(sh + ua * 1.95 - inn * 0.5, (0.72, 0.62, 1.4), _frame(ua, inn)), k=0.25)        # triceps
        f.add(_Seg(e, wr, inn, [(0, 0.8, 0.76, 0), (0.24, 1.02, 0.92, 0.1), (0.55, 0.82, 0.74, 0.03), (0.88, 0.6, 0.55, 0), (1, 0.6, 0.54, 0)]), k=0.3)
        f.add(Ellipsoid(e - inn * 0.55, (0.36, 0.3, 0.42), _frame(_n(ua + fa), inn)), k=0.2)
        # arm ring and bracer
        c = sh + (e - sh) * 0.7
        for t in (-0.2, 0.2):
            f.add(Torus(c + ua * t + inn * 0.03, ua, 0.98, pick(0.21, 0.36)), k=0.05)
        L = np.linalg.norm(wr - e)
        f.add(_Seg(e + fa * L * 0.42, e + fa * L * 0.86, inn, [(0, 1.02, 0.95, 0.04), (0.5, 0.88, 0.82, 0.03), (1, 0.8, 0.74, 0)]), k=0.05)
        for t in (0.42, 0.86):
            f.add(Torus(e + fa * L * t + inn * 0.03, fa, 0.98 - 0.42 * (t - 0.42), pick(0.19, 0.34)), k=0.05)
        if not config.FDM:
            sd = np.cross(fa, inn)
            for i in range(4):                                         # lacing on the outside
                t = 0.5 + 0.09 * i
                p = e + fa * L * t - inn * (0.93 - 0.35 * (t - 0.42))
                f.add(Cone(p - sd * 0.38 - fa * 0.12, p + sd * 0.38 + fa * 0.12, 0.13), k=0.04)
    o = OpList()
    fd = _n(HAND[1] - EL[1])
    _hand(o, HAND[1], _n(fd + V(0.1, -0.35, 0.25)), V(-0.45, -0.75, 0.55), s=1.2, spread=15.0, curl=17.0, talon=0.32, thumb_curl=14.0)
    f.apply_ops(o.ops)


def _axe(f):
    rh = config.r_haft(0.52)
    butt = HAND[-1] - AX * 6.2
    out = _n(V(-0.75, -0.6, 0) - AX * (V(-0.75, -0.6, 0) @ AX))              # the edge leads the swing
    nrm = np.cross(AX, out)
    M = np.stack([out, nrm, AX], 1) if np.linalg.det(np.stack([out, nrm, AX], 1)) > 0 else np.stack([out, -nrm, AX], 1)
    f.add(Tube([butt, EYE + AX * 1.7], [rh * 1.08, rh]), k=0.03)
    f.add(Ellipsoid(butt, (0.78, 0.7, 0.75), M), k=0.08)
    for t in np.arange(-1.9, 2.3, pick(0.42, 0.75)):                          # bound grip
        f.add(Torus(HAND[-1] + AX * t, _n(AX + 0.18 * out), rh + 0.02, pick(0.17, 0.26)), k=0.05)
    f.add(Box(EYE, (0.85, 0.78, 1.25), 0.3, M), k=0.1)
    for z in (-1.25, 1.2):
        f.add(Box(EYE + AX * z, (0.98, 0.9, pick(0.24, 0.4)), 0.12, M), k=0.05)
    edge = [(3.7, 3.55), (3.05, 4.35), (1.7, 4.95), (0.2, 5.15), (-1.4, 5.0), (-3.0, 4.45), (-4.3, 3.5)]
    prof = [(1.05, 0.4), (1.25, 1.5), (2.1, 2.7)] + edge + [(-3.2, 2.95), (-2.1, 2.15), (-1.35, 1.35), (-1.05, 0.4)]
    f.add(AxeBlade(EYE, AX, out, nrm, prof, pick(1.45, 1.7), pick(0.95, 1.3), 3.0, pick(0.6, 1.0), 0.24, 9), k=0.12)
    for a, b, r in ((1.0, 5.1, 0.3), (-0.6, 5.2, 0.2), (-2.3, 4.72, 0.26)):       # nicks
        f.sub(Sphere(EYE + AX * a + out * (b + 0.12), r), k=0.03)
    if not config.FDM:                                                      # a line cut along the cheek of the blade
        for s in (-1, 1):
            q = [EYE + AX * a * 0.62 + out * (b - 1.75) + nrm * s * 0.58 for a, b in edge]
            f.sub(Tube(q, [0.17] * len(q)), k=0.03)
    q = spline([EYE - out * 0.6, EYE - out * 1.7 + AX * 0.1, EYE - out * 2.9 - AX * 0.5], 5)
    f.add(Tube(q, list(np.linspace(0.72, pick(0.24, 0.5), len(q)))), k=0.12)        # spike behind the eye
    # right fist
    h, el = HAND[-1], EL[-1]
    fo = h - el
    ft = _n(fo - AX * (fo @ AX))
    bck = np.cross(AX, ft)
    bck = bck * (1 if bck @ V(-1, 0.2, 0) > 0 else -1)
    M = np.stack([bck, ft, AX], 1)
    if np.linalg.det(M) < 0:
        M[:, 0] *= -1
    f.add(Ellipsoid(h + bck * 0.78 - ft * 0.35, (0.56, 1.0, 1.05), M), k=0.15)
    f.add(Cone(el + fo * 0.78, h + bck * 0.65 - ft * 0.5, 0.6, 0.66), k=0.2)
    for i in range(4):
        z = 0.84 - 0.56 * i
        f.apply_ops(_finger([h + AX * z + bck * (0.86 * math.cos(g)) + ft * (0.92 * math.sin(g)) for g in (0.3, 1.25, 2.25, 3.2)], pick(0.32, 0.42)))
    f.apply_ops(_finger([h + AX * 0.85 - ft * 0.7 + bck * 0.3, h + AX * 0.95 - ft * 0.86 - bck * 0.45, h + AX * 0.55 - bck * 0.95], pick(0.35, 0.5)))


def _face(f):
    J = {"s": HS, "hs": HS, "head": HC, "Rh": RH}
    body, det, _ = head_ops(J, ears=False, hair=None)
    f.apply_ops(body)
    E = lambda c, r, R=np.eye(3): Ellipsoid(P(*c), V(*r) * HS, RH @ R)  # noqa: E731
    f.add(E((0, -0.85, -2.5), (1.35, 1.3, 0.95)), k=0.3)                        # the jaw dropped wide open
    f.add(E((0, -1.75, -3.1), (0.8, 0.6, 0.5)), k=0.25)
    f.apply_ops(det[:-2])                                                   # without the kit's closed lips
    f.sub(E((0, -2.15, -1.95), (0.8, 1.05, 0.72)), k=0.12)
    f.add(E((0, -1.65, -2.45), (0.45, 0.65, 0.2)), k=0.08)                      # tongue
    if not config.FDM:
        for z, up in ((-1.45, -1), (-2.55, 1)):
            for a in np.radians((-48, -24, 0, 24, 48)):
                p = P(0.66 * math.sin(a), -1.42 - 0.72 * math.cos(a), z)
                f.add(Box(p, (0.15, 0.13, 0.17), 0.05, RH @ rot_matrix(0, 0, math.degrees(a))), k=0.03)
    for s in (-1, 1):
        f.add(Tube([P(s * 0.22, -2.4, 0.18), P(s * 0.75, -2.38, 0.5), P(s * 1.3, -1.95, 0.55)], [0.26, 0.28, 0.2]), k=0.08)  # knitted brows
        f.add(Tube([P(s * 0.1, -2.6, -1.1), P(s * 0.8, -2.5, -1.2), P(s * 1.25, -2.15, -2.0), P(s * 1.35, -1.9, -3.0)],
                   [pick(0.3, 0.42), pick(0.36, 0.46), pick(0.33, 0.46), pick(0.26, 0.44)]), k=0.08)                          # moustache
    # beard: locks from the jaw line, two braids bound with rings swinging to his left
    f.add(E((0, -1.55, -3.6), (1.3, 0.85, 0.8)), k=0.25)
    for i, a in enumerate(np.linspace(-1, 1, 9)):
        r = P(1.55 * a, -2.05 + 1.35 * a * a, -3.0 + 1.5 * a * a)
        ln = 1.45 - 0.5 * abs(a) + 0.25 * (i % 2)
        w = 0.2 * (1 if i % 2 else -1)
        q = spline([r, r + V(0.25 + w, -0.3, -ln * 0.5), r + V(0.45 - w * 0.5, -0.3, -ln)], 5)
        f.add(Tube(q, list(np.interp(np.linspace(0, 1, len(q)), (0, 0.4, 1), (0.36, pick(0.38, 0.5), pick(0.18, 0.44))))), k=pick(0.07, 0.14))
    for s in (-1, 1):
        c = np.array(spline([P(s * 0.45, -2.2, -3.4), P(s * 1.0 + 0.25, -2.9, -4.4), P(s * 1.25 + 0.6, -3.0, -5.6)], 14))
        n = len(c)
        # plait: strands crossing over in turn, a row of slanted lobes on either side of the middle
        f.add(Tube(c, [pick(0.34, 0.5)] * n), k=0.03)
        for i in range(2, n - 2, pick(3, 5)):
            t = _n(c[i + 1] - c[i - 1])
            sx = 1 if (i // pick(3, 5)) % 2 else -1
            e = _n(np.cross(t, V(0, -1, 0))) * sx
            f.add(Ellipsoid(c[i] + e * 0.2, (pick(0.32, 0.45), pick(0.44, 0.55), pick(0.52, 0.6)), _frame(_n(t - 0.75 * e), V(0, -1, 0))), k=0.03)
        d = _n(c[-1] - c[-4])
        f.add(Cone(c[-1] - d * 0.2, c[-1] + d * 0.25, pick(0.5, 0.6)), k=0.04)
        f.add(Cone(c[-1] + d * 0.2, c[-1] + d * 1.05, pick(0.36, 0.5), pick(0.18, 0.44)), k=0.06)


# ------------------------------------------------------------------ ground
def _ground(f, seed):
    def fl(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)
        h = heightfield("earth", X, Y, seed) + 0.12
        return Z - np.maximum(h, 0.02) * np.clip((11.4 - np.hypot(X, Y)) / 0.8, 0, 1)
    f.add(Func(fl, (-12, -12, -0.7), (12, 12, 1.2)), k=0.05)
    n1 = Noise3(1.6, seed)
    f.add(Func(lambda X, Y, Z: (np.sqrt(((X - 4.6) / 5.0) ** 2 + ((Y + 4.2) / 4.6) ** 2 + (Z / 0.95) ** 2) - 1) * 0.9 + 0.12 * n1(X, Y, Z),
               (-1.5, -10, -0.5), (10.5, 1.5, 1.5)), k=0.4)                       # mud heaped under the shield
    _block(f, V(-7.6, 1.2, 0.7), V(1.7, 1.4, 1.2), rot_matrix(8, -10, 30), 11)
    _block(f, V(-8.6, -2.0, 0.4), V(1.0, 0.9, 0.8), rot_matrix(-12, 8, 10), 12)
    _block(f, V(7.4, 4.3, 0.5), V(1.5, 1.1, 1.0), rot_matrix(10, 12, -25), 13)
    # round shield, planked, with a boss; an axe has split it to the boss
    R = rot_matrix(3, 4, 0) @ rot_matrix(0, 0, 32)
    c = V(5.3, -4.0, STEP - 0.52)

    def disc(X, Y, Z):
        u, v, w = _local(X, Y, Z, c, R)
        r = np.hypot(u, v)
        top = 0.45 - pick(0.13, 0.12) * np.exp(-((((u + 0.6) % 1.2) - 0.6) / pick(0.1, 0.15)) ** 2) * (r < 3.75)
        top = top + 0.2 * _smoothstep(3.6, 3.75, r)
        d = smax(np.maximum(w - top, -w - 0.9), r - 4.25, 0.12)
        gash = np.abs(u - 0.6 - 0.25 * np.sin(2.4 * v)) - np.interp(v, (-4.4, -1.2, -1.1), (0.62, 0.16, -0.4))
        return np.maximum(d, -np.maximum(gash, v + 1.1)) * 0.9
    f.add(Func(disc, c - 4.7, c + 4.7), k=0.04)
    f.add(Ellipsoid(c + R @ V(0, 0, 0.4), (1.15, 1.15, 0.95), R), k=0.06)
    f.add(Torus(c + R @ V(0, 0, 0.45), R[:, 2], 1.3, pick(0.24, 0.36)), k=0.05)
    for a in np.arange(12) * math.pi / 6 + 0.2:
        f.add(Sphere(c + R @ V(3.98 * math.cos(a), 3.98 * math.sin(a), 0.55), pick(0.34, 0.52)), k=0.05)
    # helmet on its side: bowl, brow band, ridge, nasal
    h, Rm = V(-5.6, -6.2, 1.05), rot_matrix(0, 0, 35) @ rot_matrix(-28, 14, 0)
    Q = lambda *p: h + Rm @ V(*p)  # noqa: E731
    f.add(Ellipsoid(Q(0, 0, 0.2), (1.75, 2.0, 1.85), Rm), k=0.05)
    f.add(Torus(Q(0, 0, 0.0), Rm[:, 2], 1.82, pick(0.32, 0.42)), k=0.05)
    f.add(Tube([Q(0, 2.05 * math.cos(a), 0.2 + 1.9 * math.sin(a)) for a in np.linspace(0, math.pi, 13)], [pick(0.3, 0.42)] * 13), k=0.05)
    f.add(Tube([Q(-1.85 * math.cos(a), 0, 0.2 + 1.88 * math.sin(a)) for a in np.linspace(0, math.pi, 13)], [pick(0.27, 0.42)] * 13), k=0.05)
    f.add(Cone(Q(0, -2.0, 0.1), Q(0, -2.15, -1.3), pick(0.42, 0.52), pick(0.34, 0.5)), k=0.08)
    # broken spear
    r = pick(0.36, 0.55)
    a, b = V(0.0, 9.2, 0.55), V(5.0, 8.4, 0.6)
    f.add(Cone(a, b, r), k=0.05)
    d = _n(b - a)
    f.add(Ellipsoid(b + d * 1.3, (0.75, pick(0.4, 0.5), 1.6), _frame(d, UP)), k=0.1)
    rng = np.random.default_rng(seed)
    for _ in range(14):
        g, q = rng.uniform(0, 2 * math.pi), rng.uniform(5, 10.2)
        s = rng.uniform(0.3, 0.6)
        f.add(Ellipsoid(V(q * math.cos(g), q * math.sin(g), 0.2), (s * 1.2, s, s * 0.9), rot_matrix(*rng.uniform(-30, 30, 3))), k=0.08)


# ------------------------------------------------------------------ build
def build(seed=1047):
    _, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 34.0), config.vox(pick(0.088, 0.092)))
    _pelt(f, seed)
    _trunk(f)
    _legs(f)
    _belt(f)
    _arms(f)
    _face(f)
    _axe(f)
    _ground(f, seed)
    _arrow(f, SH[1] + V(0.9, -0.5, 0.75), V(0.45, -0.5, 0.95), 3.7)
    th = HIP[-1] + (KNEE[-1] - HIP[-1]) * 0.72
    _arrow(f, th + V(-0.8, -0.7, 0.2), V(-0.95, -0.6, 0.35), 3.6)
    if config.FDM:
        f.d -= 0.06      # grow every surface a little, as the roster's FDM_GROW does
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.12)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids"] = f.fill_voids()
    INFO["ears"] = float(B(1.95, 0.7, 4.0)[2])
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    INFO["dropped"] = [(round(q.volume(), 3), [round(x, 1) for x in q.bounding_box()]) for q in parts[1:]]
    print(INFO)
    if parts[1:] and parts[1].volume() > 0.05:
        raise RuntimeError("detached piece")
    return no_specks(parts[0].simplify(config.vox(0.004)))


def measure_height(m):
    """Ears of the bear's head above the base top (the axe rises beside it)."""
    return INFO["ears"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/berserker.py",
#  "items": [
#   {"id": "detail:berserker", "name": "Berserker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.6, "preview": "dnd-minis/previews/detail/berserker.jpg", "hp": 67, "armor_class": 13, "challenge": 2.0, "stat_block": "Berserker (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["slashing"],
#     "environment": ["arctic", "forest", "mountain"],
#     "features": ["arrow wounds", "bear-head hood", "braided beard", "muscular", "open mouth", "scars"],
#     "gear": ["arm rings", "bear pelt", "bracers", "broken spear", "drinking horn", "helmet", "leg wraps", "ring belt", "split shield"],
#     "pose": ["storming over a fallen shield, greataxe swung back, left hand thrown out, roaring"],
#     "race": ["human"],
#     "role": ["berserker"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
