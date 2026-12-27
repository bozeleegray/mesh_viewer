"""Tzitzimitl, Medium, 25 mm base: a star demon of Aztec myth, crawling head first down the stone of an eclipsed sun.

The Tzitzimimeh were the stars seen round the sun in an eclipse, skeletal women with clawed hands and feet, in skirts
bordered with skulls and crossed bones. If the bow fire of the New Fire ceremony could not be lit at the end of a 52-year
round, they would climb down head first out of the sky and devour the last of men.

Detail pass, sculpted from scratch:
- Pose: she comes over the rim of a standing sun stone like a spider, spine to the viewer, knees splayed above it, one
  foot still on the rim and the other gripping the face. Her head is craned back to look out, the jaws gaping. One hand
  closes on the fire board and puts the new fire out, the other rakes forward.
- Body: skull with a flint knife for a tongue, a brow band of star eyes and dishevelled curling hair; a knobbed spine, shoulder
  blades and separate ribs; small skulls at the knees and elbows, as the codices draw them; talons for hands and feet.
- Dress: a necklace of hearts and a severed hand; a skirt that trails over the rim and down the back of the stone, with
  skull-and-crossbones panels and a hem of shells, tied by a belt with a skull at the back.
- Sun stone: bands of rays, star eyes and day signs in front; behind, a rayed sun with the moon across it. The rim is
  broken and the stone cracked.
- Base: a stepped plinth on the temple floor, the altar of the new fire with its board and drill, a tipped bowl of
  hearts, an obsidian-edged club and a skull.
In FDM the bones, hair and cloth are thicker, the ribs and fingers fewer and the small skulls simpler.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, the stone faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Noise3, OpList, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.hone_onna import _bone, _hand
from detailed.rusalka import _limb
from detailed.tengu import Sheet
from detailed.yokai_kit import A, axes, finish, ground, lay, new_field, rod

META = {"name": "Tzitzimitl", "diam": 25.0, "size": "M", "height": 24.9, "color": (206, 198, 182)}
TAGS = {"category": "monster", "race": "tzitzimitl", "creature_type": "undead", "role": "star demon",
        "weapons": ["claws", "flint tongue"], "gear": ["skirt", "necklace of hearts"], "armor": "none",
        "features": ["skeleton", "skirt", "skull and crossbones", "claws", "fire drill", "sun stone"],
        "pose": "crawling head first down an eclipsed sun stone, one claw on the new fire"}
TOP = None

R_SUN = 10.3
SUN = Local((0.0, 4.3, 11.9), rot_matrix(-6, 0, 0))  # local x right, -y out of the front face, z up
PEL = Local((0.2, 0.9, 18.9), rot_matrix(160, 0, 6))
CH = Local((-0.1, -1.9, 12.9), rot_matrix(146, 0, -5))
HD = Local((0.1, -7.3, 9.6), rot_matrix(-4, 9, 7), 1.12)
SH = {-1: CH.p((-3.3, 0.5, 2.3)), 1: CH.p((3.3, 0.5, 2.3))}
EL = {-1: A(-8.4, -3.6, 9.4), 1: A(8.3, -4.4, 12.2)}
WR = {-1: A(-5.6, -7.3, 5.6), 1: A(6.4, -6.4, 8.0)}
HIP = {-1: PEL.p((-2.2, 0, -0.5)), 1: PEL.p((2.2, 0, -0.5))}
KN = {-1: A(-6.6, -1.2, 23.4), 1: A(8.3, -2.2, 20.2)}
AN = {-1: A(-7.9, 3.6, 19.6), 1: A(9.0, 2.0, 14.6)}
ALTAR = Local((-5.6, -7.0, 0.0), rot_matrix(0, 0, -28))


# ------------------------------------------------------------------ the sun stone
def _eye(r, a, r0, n, off, s):
    """Distance in the plane to the nearest of n discs on the circle r0."""
    q = (a - off + math.pi / n) % (2 * math.pi / n) - math.pi / n
    return np.sqrt((r * np.cos(q) - r0) ** 2 + (r * np.sin(q)) ** 2) - s, q


def _step(d, h, w=0.32):
    """Relief of height h where d < 0, with sloping sides."""
    return h * np.clip(0.5 - d / w, 0, 1)


def _front(r, a):
    """Relief of the front face: rim band, rays and star eyes, day signs, inner rings."""
    h = _step(np.abs(r - 9.75) - 0.5, 0.42) + _step(np.abs(r - 7.0) - 0.2, 0.34) + _step(np.abs(r - 4.4) - 0.2, 0.34)
    q = (a + math.pi / 8) % (math.pi / 4) - math.pi / 8  # eight rays
    w = np.clip((9.35 - r) / 2.2, 0, 1) * 1.3
    ray = np.maximum(np.abs(r * np.sin(q)) - w, 7.0 - r)
    h = np.maximum(h, _step(ray, 0.45) - _step(np.abs(ray + 0.5) - 0.06, 0.24, 0.24))
    e, _ = _eye(r, a, 8.3, 8, math.pi / 8, 0.78)
    h = np.maximum(h, _step(e, 0.42) - _step(np.abs(e + 0.38) - 0.06, 0.3, 0.22))
    m = 20
    q = (a % (2 * math.pi / m)) - math.pi / m
    i = np.floor((a % (2 * math.pi)) / (2 * math.pi / m))
    x, y = r * np.sin(q), r - 5.7
    cell = np.maximum(np.abs(x) - 0.68, np.abs(y) - 0.82)
    k = i % 4
    sign = np.where(k == 0, np.abs(np.sqrt(x * x + y * y) - 0.34) - 0.1,
                    np.where(k == 1, np.minimum(np.abs(y - 0.32), np.abs(y + 0.32)) - 0.1,
                             np.where(k == 2, np.abs(np.abs(x) - 0.45 * (0.6 - y)) - 0.1, np.minimum(np.abs(x), np.abs(y)) - 0.1)))
    return np.maximum(h, _step(cell, 0.38) - _step(np.maximum(sign, cell + 0.16), 0.26, 0.2))


def _back(r, a):
    """Relief of the back: a rayed sun with the moon across it, stars round the edge."""
    X, Z = r * np.cos(a), r * np.sin(a)
    h = _step(np.abs(r - 9.8) - 0.45, 0.4)
    q = (a + math.pi / 18) % (math.pi / 9) - math.pi / 18
    ray = np.maximum(np.abs(r * np.sin(q)) - np.clip((8.9 - r) / 2.6, 0, 1) * 0.95, 6.2 - r)
    h = np.maximum(h, np.maximum(_step(ray, 0.42), _step(r - 6.3, 0.55) - _step(np.abs(r - 5.6) - 0.12, 0.25)))
    moon = np.sqrt((X - 1.7) ** 2 + (Z + 2.0) ** 2) - 5.3
    h = np.where(moon < 0.35, _step(moon + 0.05, 0.95, 0.6), h)
    e = np.sqrt((X - 1.7) ** 2 + (Z + 2.0) ** 2)
    return h - _step(np.abs(e - 4.4) - 0.08, 0.24, 0.26)


def _sun_stone(f, seed):
    ns = Noise3(1.5, seed)
    L = SUN

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X - L.c[0], Y - L.c[1], Z - L.c[2]], -1) @ L.R
        x, y, z = q[..., 0], q[..., 1], q[..., 2]
        r, a = np.sqrt(x * x + z * z), np.arctan2(z, x)
        h = np.where(y < 0, _front(r, a), _back(r, a))
        n = ns(X, Y, Z)
        edge = r - R_SUN - 0.12 * n
        # broken rim: two bites
        for bx, bz, s in ((7.9, 7.6, 1.9), (-10.1, -2.2, 1.5)):
            edge = np.maximum(edge, s - np.maximum(np.abs(x - bx) * 0.8 + np.abs(z - bz) * 0.55, np.abs(z - bz)) + 0.35 * n)
        return smax(edge * 0.8, (np.abs(y) - 1.05 - h - 0.05 * n) * 0.62, 0.16)
    m = R_SUN + 0.4
    f.add(Func(fn, L.c - (m, 3.2, m), L.c + (m, 3.2, m)))
    # plinth in two steps
    f.add(Box((0, 4.9, 0.8), (8.9, 3.7, 0.95), 0.15), k=0.05)
    f.add(Box((0, 4.6, 2.2), (7.3, 2.9, 0.75), 0.15), k=0.05)
    for y, o in ((1.2, -1), (8.6, 1)):
        for i in range(6):  # stepped frets, front and back
            x = -6.5 + 2.6 * i
            f.sub(Box((x, y, 1.0), (0.95, 0.26, 0.52), 0.05), k=0.06)
            f.add(Box((x - 0.35, y - o * 0.1, 0.72), (0.5, 0.3, 0.3), 0.05), k=0.06)
            if config.FDM:
                continue
            f.add(Box((x + 0.2, y - o * 0.1, 0.98), (0.42, 0.3, 0.5), 0.05), k=0.06)
    for y, o in ((1.7, -1), (7.5, 1)):
        for x in (-5.8, -3.5, -1.2, 1.2, 3.5, 5.8):  # discs of jade
            f.add(Ellipsoid((x, y, 2.3), (0.52, 0.3, 0.52)), k=0.05)
            f.sub(Sphere((x, y + o * 0.42, 2.3), 0.27), k=0.05)
    crack = config.fdm_pick(0.16, 0.24)
    for P in ([(7.4, 6.2), (6.3, 4.9), (6.6, 3.4), (5.0, 2.2), (4.9, 0.6)], [(-8.9, -2.3), (-7.4, -2.9), (-6.6, -4.3), (-4.8, -4.6), (-4.0, -6.0)],
              [(5.9, -2.6), (6.6, -4.4), (5.4, -5.6), (5.6, -7.4)]):
        f.sub(_limb([L.p((x, -1.45, z)) for x, z in P], [crack * 1.6] + [crack] * (len(P) - 2) + [crack * 0.5], 3), k=0.04)


# ------------------------------------------------------------------ skulls
def _small_skull(f, c, n, s, up=(0, 0, 1.0)):
    """Little skull at c looking along n, about 2.6 s wide."""
    pick = config.fdm_pick
    n = _n(n)
    z = A(up) - n * float(n @ A(up))
    z = _n(z)
    L = Local(c, np.stack([np.cross(-n, z), -n, z], 1), s)
    o = OpList()
    o.add(L.ell((0, 0.1, 0.35), (1.3, 1.3, 1.2)), 0.05)
    o.add(L.ell((0, -0.55, -0.75), (0.85, 0.75, 0.75)), 0.2)
    for x in (-1, 1):
        o.add(L.ell((x * 0.85, -0.7, -0.2), (0.4, 0.4, 0.3)), 0.1)
        o.sub(L.ell((x * 0.52, -1.25, 0.18), (pick(0.36, 0.4), 0.6, 0.4)), 0.04)
    o.sub(L.ell((0, -1.35, -0.38), (0.16, 0.35, 0.24)), 0.03)
    o.sub(L.box((0, -1.35, -0.92), (0.7, 0.28, pick(0.09, 0.13)), 0.0), 0.03)
    if not config.FDM:
        for x in (-0.3, 0.0, 0.3):
            o.sub(L.box((x, -1.4, -0.92), (0.06, 0.22, 0.34), 0.0), 0.02)
    f.apply_ops(o.ops)


def _head(f):
    pick = config.fdm_pick
    L = HD
    fr = lambda q: max(q * L.s, pick(0.33, 0.44))  # noqa: E731
    lb = lambda P, q: _limb([L.p(v) for v in P], [fr(v) for v in q], 5)  # noqa: E731
    o = OpList()
    o.add(L.ell((0, 0.4, 0.7), (1.62, 1.9, 1.6)), 0.1)
    o.add(L.ell((0, -0.6, 0.35), (1.3, 1.05, 1.15)), 0.3)
    o.add(L.ell((0, -1.05, -0.75), (0.9, 0.8, 0.7)), 0.25)
    for s in (-1, 1):
        o.sub(L.ell((s * 1.75, -0.65, 0.35), (0.42, 0.65, 0.75)), 0.2)
        o.add(L.ell((s * 0.72, -1.25, 0.72), (0.76, 0.44, 0.26), rot_matrix(0, s * 16, s * 20)), 0.14)  # brow, pulled down in the middle
        o.add(lb([(s * 0.75, -1.4, -0.42), (s * 1.24, -1.05, -0.4), (s * 1.54, -0.3, -0.25), (s * 1.5, 0.5, -0.2)], [0.27, 0.33, 0.27, 0.26]), pick(0.1, 0.3))
        o.sub(L.ell((s * 0.7, -1.5, 0.12), (0.47, 0.7, 0.5), rot_matrix(0, -s * 14, 0)), 0.08)
        o.sub(L.cone((s * 0.17, -1.95, -0.62), (s * 0.02, pick(-1.35, -1.6), -0.15), pick(0.18, 0.2), 0.12), 0.04)
    f.apply_ops(o.ops)
    for s in (-1, 1):  # star eyes glaring out of the sockets
        f.add(L.sphere((s * 0.68, -1.12, 0.1), 0.27), k=0.02)
    # the jaw dropped wide: a horseshoe hinged under the cheekbones
    J = Local(L.p((0, 0.1, -0.6)), L.R @ rot_matrix(30, 0, 0), L.s)
    jb = lambda P, q: _limb([J.p(v) for v in P], [fr(v) for v in q], 6)  # noqa: E731
    o = OpList()
    for s in (-1, 1):
        o.add(jb([(s * 1.28, 0.0, 0.1), (s * 1.24, -0.05, -1.2), (s * 0.95, -1.0, -1.75), (0, -1.75, -1.85)], [0.34, 0.42, 0.42, 0.46]), 0.12)
    o.add(J.ell((0, -0.75, -1.8), (0.85, 0.95, 0.36)), 0.15)  # floor of the mouth
    r = pick(0.25, 0.33)
    n = pick(5, 3)
    for i in range(n):
        b = (i - (n - 1) / 2) * pick(0.4, 0.58)
        y = 0.42 * b * b
        o.add(L.cone((b, -1.62 + y, -1.0), (b, -1.66 + y, -1.62), r, r * 0.85), 0.02)
        o.add(J.cone((b, -1.72 + y, -1.8), (b, -1.74 + y, -1.2), r, r * 0.85), 0.02)
    f.apply_ops(o.ops)
    f.add(L.ell((0, -0.1, -1.5), (0.8, 0.75, 1.0)), k=0.15)  # throat
    # flint knife for a tongue, with an eye and teeth cut in it as in the codices
    a, b = L.p((0, -0.6, -1.75)), L.p((0.1, -2.9, -3.0))
    f.add(FlatCone(a, b, 0.66, pick(0.24, 0.48), pick(0.74, 1.08), L.R @ A(1.0, 0, 0)), k=0.05)
    # brow band of star eyes
    P = [L.p(_n(A(math.sin(w), -math.cos(w), 0)) * A(1.66, 2.0, 0) + A(0, 0.42, 1.18 + 0.12 * math.cos(w))) for w in np.linspace(-2.1, 2.1, 17)]
    f.add(_limb(P, [pick(0.32, 0.45)] * 17, 2), k=0.05)
    for w in pick((-1.35, -0.68, 0.0, 0.68, 1.35), (-1.2, 0.0, 1.2)):
        d = A(math.sin(w), -math.cos(w), 0)
        c = L.p(d * A(1.78, 2.12, 0) + A(0, 0.42, 1.38 + 0.12 * math.cos(w)))
        n3 = _n(L.R @ d)
        f.add(Ellipsoid(c, (0.62, 0.62, 0.4), axes(n3)), k=0.03)
        f.sub(Torus(c + n3 * 0.42, n3, 0.36, 0.13), k=0.04)
    # dishevelled, curling hair standing off the crown and falling behind the jaws
    n = pick(17, 11)
    for i in range(n):
        w = -2.55 + 5.1 * i / (n - 1)  # from her right ear over the crown to the left
        q = 0.1 + 0.25 * (i % 3)
        a = L.p((1.45 * math.sin(w * 0.62), 0.5 + q, 0.7 + 1.45 * math.cos(w * 0.62)))
        d = _n(L.R @ A(math.sin(w * 0.72), 0.25 + 0.3 * (i % 2), math.cos(w * 0.72)))
        l = 2.6 + 0.9 * math.sin(i * 2.4) + 0.5 * abs(w) * 0.6
        side = 1 if w > 0 else -1
        t = _n(np.cross(d, (0, -1.0, 0)) * -side)
        P = [a, a + d * l * 0.45 + t * 0.25, a + d * l * 0.8 - A(0, 0, 0.25), a + d * l + t * 0.75 - A(0, 0.25, 0.7), a + d * l * 0.88 + t * 1.25 - A(0, 0.5, 0.95)]
        r = pick(0.5, 0.62)
        f.add(rod(P, [r * 1.25, r * 1.1, r, r * 0.85, r * 0.6], 6), k=0.08)


# ------------------------------------------------------------------ body
def _ribs_open(f):
    """Rib cage seen from behind: ribs springing from the spine round a recessed core, shoulder blades."""
    pick = config.fdm_pick
    L, rad = CH, A(2.95, 2.1, 3.4)
    f.add(L.ell((0, -0.1, -0.1), rad * A(0.78, 0.74, 0.86)), k=0.05)
    m = pick(8, 5)
    r = pick(0.33, 0.5)
    for i in range(m):
        z = rad[2] * (0.78 - 1.55 * i / (m - 1))
        w = max(math.sqrt(max(1 - (z / rad[2]) ** 2, 0.1)), 0.66)
        for s in (-1, 1):
            P = []
            for t in np.linspace(0, 1, 9):
                a = math.pi * (1 - t) + 0.12 * t
                P.append(L.p((s * rad[0] * w * math.sin(a), -rad[1] * w * math.cos(a), z + 0.45 - rad[2] * 0.36 * t ** 0.8)))
            f.add(_limb(P, [r] * 9, 3), k=0.05)
    for s in (-1, 1):  # shoulder blades with their spines
        c = L.p((s * 1.95, 1.85, 1.3))
        M = L.R @ rot_matrix(6, 0, -s * 24) @ rot_matrix(0, -s * 14, 0)
        B = Local(c, M)
        f.add(FlatCone(B.p((0, 0, 0.75)), B.p((-s * 0.1, 0, -1.5)), 0.95, 0.35, pick(0.62, 0.95), M @ A(1.0, 0, 0)), k=0.06)
        f.add(_limb([B.p((-s * 0.8, 0.3, 0.45)), B.p((0.2 * s, 0.5, 0.75)), SH[s]], [0.33, 0.38, 0.5], 4), k=0.08)
        f.add(_limb([SH[s], L.p((s * 1.6, -1.1, 2.9)), L.p((0, -1.7, 2.5))], [0.4, 0.34, 0.36], 4), k=0.06)


def _spine(f):
    pick = config.fdm_pick
    P = [PEL.p((0, 0.9, 0.3)), PEL.p((0, 1.3, 2.0)), CH.p((0, 1.35, -3.0)), CH.p((0, 1.75, -0.6)), CH.p((0, 1.6, 1.6)), CH.p((0, 1.1, 3.4)), HD.p((0, 1.7, 0.2))]
    crv = _limb(P, [pick(0.6, 0.72)] * 7, 8)
    f.add(crv, k=0.08)
    f.add(_limb([PEL.p((0, 0.3, 0.6)), CH.p((0, 0.2, -2.6))], [1.0, 0.95], 4), k=0.3)  # dried gut under the ribs
    from scipy.interpolate import CubicSpline
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    C = CubicSpline(s, np.array(P))
    step = pick(0.92, 1.25)
    for q in np.arange(0.8, s[-1] - 0.9, step):
        p, t = C(q), _n(C(q, 1))
        out = _n(A(0, -1.0, 0.15) - t * float(t @ A(0, -1.0, 0.15)))
        sd = np.cross(out, t)
        f.add(Ellipsoid(p, (0.92, 0.7, 0.33), np.stack([sd, out, t], 1)), k=0.05)
        neck = q > s[-1] - 4.0  # shorter spines on the neck
        f.add(Cone(p, p + out * (0.95 if neck else 1.35) - t * 0.35, pick(0.38, 0.54), pick(0.36, 0.52)), k=0.06)


def _mask(f, c, n, s, up=(0, 0, 1.0)):
    _small_skull(f, c, n, s * config.fdm_pick(1.0, 1.1), up)


def _limbs(f):
    pick = config.fdm_pick
    r = pick(0.5, 0.62)
    for s in (-1, 1):
        _bone(f, SH[s], EL[s], r * 1.05, knob=1.45)
        d = _n(WR[s] - EL[s])
        o = axes(d)[:, 0]
        _bone(f, EL[s] + o * 0.32, WR[s] + o * 0.34, pick(0.36, 0.5))
        _bone(f, EL[s] - o * 0.32, WR[s] - o * 0.34, pick(0.36, 0.5))
        _bone(f, HIP[s], KN[s], r * 1.25, knob=1.4)
        d = _n(AN[s] - KN[s])
        o = axes(d)[:, 0]
        _bone(f, KN[s] + o * 0.3, AN[s] + o * 0.2, pick(0.52, 0.6))
        _bone(f, KN[s] - o * 0.62, AN[s] - o * 0.42, pick(0.34, 0.5))
        f.add(Sphere(HIP[s], 1.05), k=0.15)
        out = _n(_n(KN[s] - HIP[s]) + _n(KN[s] - AN[s]))
        _mask(f, KN[s] + out * 0.35, _n(out + A(0, -1.3, 0)), 0.82)
        out = _n(_n(EL[s] - SH[s]) + _n(EL[s] - WR[s]))
        _mask(f, EL[s] + out * 0.3, _n(out + A(0, -1.2, 0)), 0.7)
    q = pick(0.37, 0.52)
    _hand(f, WR[-1], _n(A(0.35, -0.55, -0.9)), A(0.2, 0.75, -0.5), q, 1.3, 0.55, 0.92, side=-1)
    _hand(f, WR[1], _n(A(0.02, -0.55, -0.8)), A(-0.1, 0.6, -0.6), q, 1.55, 0.55, 1.08, side=1)
    _hand(f, AN[-1], _n(A(-0.15, 0.75, -0.42)), A(0, -0.5, -0.9), q * 1.05, 1.3, 0.62, 0.95, side=1)
    _hand(f, AN[1], _n(A(0.05, 0.32, -1.0)), A(0, 1.0, 0.1), q * 1.05, 1.4, 0.42, 1.0, side=-1)


# ------------------------------------------------------------------ dress
def _motif(f, p, n, s=1.0):
    """Skull and crossbones in low relief at p."""
    pick = config.fdm_pick
    n = _n(n)
    sd = _n(np.cross((0, 0, 1.0), n))
    up = np.cross(n, sd)
    _small_skull(f, p + up * 0.85 * s - n * 0.35, n, 0.72 * s, up)
    for x in (-1, 1):
        d = _n(sd * x + up * 0.55)
        c = p - up * 0.75 * s + n * 0.04
        _bone(f, c - d * 1.15 * s, c + d * 1.15 * s, 0.3, knob=pick(1.5, 1.0))


def _skirt(f):
    pick = config.fdm_pick
    f.add(PEL.ell((0, -0.1, -0.4), (2.75, 2.1, 2.3)), k=0.2)
    f.add(_limb([PEL.p((0, 0, -0.8)), A(0.2, 1.9, 21.3), A(0.3, 5.2, 22.0)], [2.2, 1.7, 1.0], 6), k=0.4)
    from scipy.interpolate import PchipInterpolator
    # path of the cloth: waist, over the hips, over the rim, down the back
    Q = A([[-1.5, 17.5], [-2.0, 19.2], [-1.0, 21.4], [2.2, 22.8], [5.4, 22.9], [7.2, 21.4], [7.65, 18.0], [7.6, 14.0], [7.9, 9.0]])
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(Q, axis=0), axis=1))])
    s /= s[-1]
    py, pz = PchipInterpolator(s, Q[:, 0]), PchipInterpolator(s, Q[:, 1])
    wd = PchipInterpolator([0, 0.15, 0.35, 0.6, 1.0], [2.2, 2.6, 2.9, 4.1, 5.2])
    dy, dz = py.derivative(), pz.derivative()

    def fn(u, v):
        x = (u - 0.5) * 2
        v = v * (1 - 0.025 * np.abs(np.sin(5.2 * x + 0.6)) - 0.05 * x * x)
        ny, nz = -dz(v), dy(v)
        m = np.sqrt(ny * ny + nz * nz) + 1e-9
        ny, nz = ny / m, nz / m
        amp = 0.3 + 0.2 * np.clip((v - 0.3) / 0.5, 0, 1)
        fold = -amp * np.abs(np.sin(2.9 * math.pi * x + 0.5 * np.sin(3 * v))) + 0.25
        drop = 2.1 * np.clip(1 - v / 0.42, 0, 1) * np.abs(x) ** 2.4 + 0.55 * np.clip((v - 0.2) / 0.3, 0, 1) * np.abs(x) ** 3
        off = fold - drop
        return 0.2 + x * wd(v), py(v) + ny * off, pz(v) + nz * off
    f.add(Sheet(fn, pick(0.42, 0.58), 26.0), k=0.12)
    # belt with a skull at the back
    B = PEL
    P = [B.p((2.35 * math.sin(w), 2.0 * math.cos(w) + 0.1, 1.15)) for w in np.linspace(0, 2 * math.pi, 25)]
    for k in (-0.32, 0.32):
        f.add(_limb([p + B.R[:, 2] * k for p in P], [pick(0.4, 0.5)] * 25, 2), k=0.05)
    c = B.p((0, 2.35, 1.0))
    _small_skull(f, c, A(0, -1.0, 0.1), pick(1.0, 1.1))
    if not config.FDM:  # a border of beads down both edges and a panel in front
        for x in (-1, 1):
            for v in np.linspace(0.12, 0.93, 26):
                q = np.stack(fn(A(0.5 + 0.47 * x), A(v))).ravel()
                f.add(Sphere(q + _n(A(x * 0.5, q[1] - 3.0, q[2] - 17.0)) * 0.3, 0.37), k=0.04)
    p = f.surface_point(A(0.2, 1.0, 20.2), (0, -1.0, 0.15), 6.0)
    _motif(f, p + A(0, 0.1, 0.25), (0, -1.0, 0.35), 0.95)
    # panels and shells on the back
    for x, z in ((-2.9, 14.4), (0.2, 14.9), (3.3, 14.4)):
        p = f.surface_point(A(x, 7.3, z), (0, 1.0, 0), 3.0)
        if p is not None:
            _motif(f, p - A(0, 0.1, 0), (0, 1.0, 0), 0.92)
    n = pick(9, 7)
    for i in range(n):
        x = 0.2 + (i / (n - 1) - 0.5) * 9.4
        z = 10.35 + 0.06 * (x - 0.2) ** 2
        p = f.surface_point(A(x, 7.3, z), (0, 1.0, 0), 3.0)
        if p is None:
            continue
        f.add(Sphere(p + A(0, -0.05, 0.1), pick(0.4, 0.5)), k=0.04)
        f.add(Ellipsoid(p + A(0, 0.0, -0.85), (pick(0.42, 0.52), pick(0.42, 0.52), 0.85)), k=0.05)
        if not config.FDM:
            f.sub(Cone(p + A(0, 0.45, -0.4), p + A(0, 0.45, -1.35), 0.1), k=0.02)


def _heart(f, c, d, s):
    """Heart: two lobes tapering along d, with the stumps of its vessels."""
    M = axes(d)
    u = M[:, 0]
    r = max(0.5 * s, 0.42)
    for x in (-1, 1):
        f.add(Cone(c + u * x * 0.3 * s, c + _n(d) * 1.05 * s, r, max(0.24 * s, 0.32)), k=0.1)
    f.add(Cone(c, c - _n(d) * 0.75 * s, 0.34, 0.34), k=0.06)


def _necklace(f):
    pick = config.fdm_pick
    P = [CH.p((2.3, 0.3, 3.3)), A(2.7, -5.0, 6.6), A(1.5, -5.7, 4.9), A(0, -5.9, 4.3), A(-1.5, -5.7, 4.9), A(-2.7, -5.0, 6.6), CH.p((-2.3, 0.3, 3.3))]
    f.add(rod(P, [pick(0.36, 0.55)] * 7, 6), k=0.05)
    _heart(f, A(1.75, -5.8, 4.2), A(0.1, -0.1, -1.0), 1.05)
    _heart(f, A(-1.75, -5.8, 4.2), A(-0.1, -0.1, -1.0), 1.05)
    # severed hand, fingers down
    c = A(0, -6.0, 3.4)
    f.add(Ellipsoid(c, (0.72, 0.42, 0.72)), k=0.1)
    for x in pick((-0.5, -0.17, 0.17, 0.5), (-0.42, 0.42)):
        f.add(Cone(c + A(x, 0, -0.4), c + A(x * 1.25, -0.1, -1.6 + abs(x) * 0.5), pick(0.27, 0.45), pick(0.25, 0.42)), k=0.03)
    f.add(Cone(c + A(0.55, 0, 0), c + A(1.1, -0.05, -0.55), pick(0.29, 0.45)), k=0.05)


# ------------------------------------------------------------------ base
def _altar(f):
    """The altar of the new fire: fire board and drill, the ember going out under her claw."""
    pick = config.fdm_pick
    L = ALTAR
    f.add(L.box((0, 0, 0.5), (3.1, 2.4, 0.75), 0.12), k=0.04)
    f.add(L.box((0, 0, 1.45), (2.6, 1.9, 0.6), 0.12), k=0.04)
    for x in (-1.6, 0.0, 1.6):  # discs along the front (the sign of jade)
        for y in (-1.95,):
            c = L.p((x, y, 1.4))
            n = L.R @ A(0, -1.0, 0)
            f.add(Ellipsoid(c, (0.5, 0.5, 0.26), axes(n)), k=0.03)
            f.sub(Sphere(c + n * 0.34, 0.24), k=0.03)
    f.add(L.box((0.1, 0, 2.2), (2.2, 0.62, 0.4), 0.1, rot_matrix(0, 0, 8)), k=0.04)  # fire board
    for x in (-1.6, -0.8):
        f.sub(Sphere(L.p((x, -0.2, 2.65)), 0.3), k=0.04)
    f.add(rod([L.p((1.5, 0.1, 2.3)), L.p((2.0, 0.5, 5.6))], [pick(0.4, 0.55)] * 2, 3), k=0.05)  # drill
    f.add(L.ell((2.02, 0.5, 5.6), (0.55, 0.55, 0.4)), k=0.05)
    for i, (x, y) in enumerate(((0.6, -0.9), (-0.5, -1.0), (1.2, -1.1), (-1.3, 0.95), (0.4, 1.0))):  # tinder
        w = i * 1.3
        d = A(math.cos(w), math.sin(w), 0.12) * 0.7
        f.add(_limb([L.p(A(x, y, 2.2) - d), L.p(A(x, y, 2.3) + d)], [pick(0.33, 0.5)] * 2, 2), k=0.05)


def _floor(f):
    pick = config.fdm_pick
    # tipped bowl, hearts rolling out
    c = A(2.6, -9.0, 1.0)
    n = _n(A(-0.75, -0.45, 0.42))
    M = axes(n)
    f.add(Ellipsoid(c, (1.55, 1.55, 1.25), M), k=0.05)
    f.sub(Func(lambda X, Y, Z: -((X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z - c[2]) * n[2]) + 0.25, c - 2.6, c + 2.6), k=0.03)
    f.sub(Ellipsoid(c + n * 0.35, (1.0, 1.0, 0.85), M), k=0.05)
    f.add(Torus(c + n * 0.2, n, 1.36, pick(0.33, 0.5)), k=0.04)
    for x, y, w in ((0.2, -10.2, 0.4), (-1.0, -8.9, 2.4), (1.1, -8.6, 4.0)):
        _heart(f, lay(f, x, y, 0.4), A(math.cos(w), math.sin(w), -0.1), 1.0)
    # obsidian-edged club against the plinth
    a, b = A(5.4, -8.4, 0.7), A(8.6, -1.0, 1.9)
    d = _n(b - a)
    s = _n(np.cross(d, (0, 0, 1.0)))
    f.add(Cone(a, a + d * 2.6, pick(0.42, 0.55)), k=0.05)
    f.add(Sphere(a, 0.62), k=0.05)
    M = np.stack([s, d, np.cross(s, d)], 1)
    f.add(Box(a + d * 5.0, (0.85, 2.7, pick(0.42, 0.55)), 0.12, M), k=0.06)
    f.add(Box(a + d * 5.0 - A(0, 0, 0.7), (0.5, 2.3, 0.7), 0.1, M), k=0.1)  # rests on rubble
    for i in range(5):
        for x in (-1, 1):
            f.add(Box(a + d * (3.0 + i * 1.0) + s * x * 0.95, (0.42, 0.4, pick(0.3, 0.5)), 0.06, M), k=0.02)
    # chips fallen from the rim, a skull
    for x, y, r, w in ((10.0, -2.7, 0.8, 1), (9.4, -4.6, 0.6, 2), (3.9, -5.8, 0.7, 3), (-10.6, -1.2, 0.9, 4), (-9.6, 0.0, 0.6, 5), (-0.6, -2.6, 0.7, 6), (2.4, -3.2, 0.5, 7)):
        f.add(Box(A(x, y, r * 0.45), (r, r * 0.8, r * 0.7), 0.08, rot_matrix(18 * math.sin(w), 14 * math.cos(w * 2), 50 * w)), k=0.05)
    _small_skull(f, A(-1.5, -5.4, 1.0), A(-0.3, -1.0, 0.25), 1.0, (0.25, 0, 1.0))


def build(seed=1507):
    global TOP
    D = META["diam"]
    R = base_dims(D)[0]
    f = new_field(D, 27.0, config.fdm_pick(0.085, 0.088))
    f.add(ground(R, "flagstone", seed), k=0.0)
    _sun_stone(f, seed)
    _altar(f)
    _floor(f)
    _skirt(f)
    _ribs_open(f)
    _spine(f)
    _limbs(f)
    _necklace(f)
    _head(f)
    f.d -= config.fdm_pick(0.03, 0.085)
    m = finish(f, D)
    TOP = float(m.bounding_box()[5] - base_dims(D)[1])
    return m


def measure_height(m):
    """Highest point (the raised knee) above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tzitzimitl.py",
#  "items": [
#   {"id": "detail:tzitzimitl", "name": "Tzitzimitl", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.9, "preview": "dnd-minis/previews/detail/tzitzimitl.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["temple"],
#     "features": ["claws", "fire drill", "skeleton", "skirt", "skull and crossbones", "sun stone"],
#     "gear": ["necklace of hearts", "skirt"],
#     "origin": ["latin american"],
#     "pose": ["crawling head first down an eclipsed sun stone, one claw on the new fire"],
#     "race": ["tzitzimitl"],
#     "region": ["aztec"],
#     "role": ["star demon"],
#     "weapons": ["claws", "flint tongue"]}}
#  ]}
# ///
