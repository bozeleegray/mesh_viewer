"""Tsuchigumo, Large, 50 mm base: the giant earth-spider yokai of Japanese legend that lairs in mountain
caves. It has a tiger-striped spider's body and long legs, and the face of an oni. When Minamoto no Raiko
cut it open, the skulls of the people it had eaten poured out of its belly. Here it rears its front legs
over the last one who came for it, skulls already rolling out of the cut in its side.

Detail pass (modelled from scratch; it was the Phase Spider's smooth body with a small mask on the front):
- Body and legs: swept forms (`Swept`) in tiers of pointed locks of fur (`fur_tiers`), with smooth tiger
  stripes that run to points down the abdomen and ring the legs; spines on the shanks, paired claws.
- Head: an oni's, large enough to read at arm's length: knotted brow, glaring eyes with six small spider's
  eyes above them, flared nose, roaring mouth with tusks and a tongue, ringed horns, a mane and a beard, and
  a spider's hooked fangs at the corners of the jaw.
- Belly: a long gash with curled lips in its left side; skulls inside it, falling, and heaped on the floor.
- Base: a cave floor under a torn orb web, stalagmites tied to the spinnerets by a thread, a victim
  wrapped in silk with the face pressing through, a samurai's kabuto and his sword stuck in the ground.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _n, _smoothstep
from detailed.folk import Torus
from detailed.loft import Loft, lock, no_specks
from detailed.loft import cord as _cord
from detailed.mushhushshu import Swept
from detailed.parts import skull_ops

META = {"name": "Tsuchigumo", "diam": 50.0, "size": "L", "height": 22.0, "color": (158, 122, 88)}
TAGS = {"category": "monster", "race": "tsuchigumo", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "legs", "tusks"], "gear": ["kabuto", "katana"], "armor": "none",
        "features": ["spider body", "oni face", "horns", "tusks", "mane", "striped legs", "webs", "skulls"],
        "pose": "rearing, front legs raised"}
TOP = None

HEAD = (0.0, -9.0, 12.6)  # centre of the skull above the base top
# abdomen: x, y, z, half width, height above and depth below the line
ABDOMEN = [(0, 1.6, 11.2, 1.7, 1.5, 1.5), (0, 3.4, 12.0, 4.0, 3.6, 3.2), (0, 6.6, 13.2, 6.0, 5.6, 5.0), (0, 10.6, 14.2, 6.9, 6.6, 6.0),
           (0, 14.6, 14.4, 6.0, 5.7, 5.6), (0, 17.6, 13.9, 3.9, 3.6, 3.9), (0, 19.4, 13.3, 1.8, 1.6, 1.9)]
# standing legs: side, hip y, foot x, foot y, knee height
LEGS = [(1, -4.6, 18.6, -11.4, 16.5), (1, -2.4, 22.0, -2.6, 17.5), (1, -0.4, 20.6, 7.4, 16.8),
        (-1, -4.6, -19.6, -9.6, 16.8), (-1, -2.4, -22.2, 1.0, 17.5), (-1, -0.4, -18.4, 11.6, 17.4)]


def cord(pts, rs):
    """`loft.cord`, never thinner than 1.1 mm on FDM."""
    return _cord(pts, [config.fdm_pick(r, max(r, 0.55)) for r in rs])


def fur_tiers(p, th, n_round, gap):
    """Relief 0..1 of one tier of pointed locks per unit of p, n_round locks to the circumference, points toward
    +p; `gap` (0..1) is the part of the tier left bare between the points and the next roots: the stripe."""
    k = np.floor(p)
    x = p - k
    q = n_round * th / (2 * math.pi) + 0.5 * np.mod(k, 2)
    cell = np.round(q)
    v = q - cell + 0.2 * x * np.sin(cell * 2.7 + k * 1.9)  # locks lean a little to either side
    y = np.abs(v)
    end = (1 - gap) * (1 - 0.4 * np.clip(y / 0.5, 0, 1) ** 1.2) * (0.92 + 0.08 * np.sin(cell * 4.3 + k))
    u = x / np.maximum(end, 0.05)
    strands = config.fdm_pick(0.1, 0.0) * np.cos(v * 6 * math.pi)
    h = (0.12 + 0.88 * np.clip(u, 0, 1)) * (1 - 0.55 * np.clip(y / 0.5, 0, 1.1) ** 1.6 + strands)
    return h * _smoothstep(0.0, config.fdm_pick(0.2, 0.3), 1.08 - u)


class Furred(Swept):
    """Swept form in tiers of fur with smooth stripes between them. tiers(s, th) gives (tier coordinate, gap)."""

    def __init__(self, rows, dorsal, n_round, amp, tiers):
        super().__init__(rows, dorsal)
        self.n_round, self.amp, self.tiers = n_round, amp, tiers
        self.pad = amp

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        d, j, th = self.coords(P)
        near = np.abs(d) < 1.2
        j, th = j[near], th[near]
        s = self.s[j] + ((P[near] - self.c[j]) * self.T[j]).sum(1)
        p, gap = self.tiers(s, th)
        d[near] -= self.amp * fur_tiers(p, th, self.n_round, gap)
        return d.reshape(X.shape)


def abdomen_tiers(s, th):
    a = np.abs(th)  # stripes run to points down the sides and lean back
    p = s / 2.55 - 0.16 * a ** 1.5
    return p, 0.5 * np.clip(1 - a / (2.0 + 0.4 * np.sin(np.floor(p) * 2.2)), 0, 1) ** 0.6


def leg_tiers(s, th):
    return s / 2.3, np.full_like(s, 0.36)


def body_tiers(s, th):
    return s / 1.7, np.full_like(s, 0.05)


def leg_ops(pts, H, spines=True):
    """One leg through nine joints (hip, coxa, femur, before the knee, knee, tibia x2, ankle, tip)."""
    pts = np.asarray(pts, float) + (0, 0, H)
    r = np.array([1.75, 1.45, 1.55, 1.2, 1.38, 1.2, 1.0, 0.78, 0.55])
    chord = pts[-1] - pts[0]
    dorsal = _n(np.cross((0, 0, 1.0), (chord[0], chord[1], 0)))
    leg = Furred([(*p, a, a, a) for p, a in zip(pts, r)], dorsal, config.fdm_pick(6, 5), 0.32, leg_tiers)
    ops = [("add", leg, 0.5)]
    n = len(leg.c)
    rs = config.fdm_pick(0.3, 0.52)
    if spines:
        for u, a in ((0.40, 20), (0.52, -25), (0.60, 25), (0.68, -25), (0.76, 25), (0.30, -20)):
            i = int(u * n)
            for side in (-1, 1):  # spines on the outer (upper) face, leaning to the tip
                up = np.cross(leg.T[i], leg.U[i])
                up = up if up[2] > 0 or abs(up[2]) < 0.2 else -up
                d = _n(up * math.cos(math.radians(a)) + side * leg.U[i] * 0.75)
                q = leg.c[i] + d * leg.r[i, 0] * 0.8
                ops.append(("add", Cone(q, q + d * 1.0 + leg.T[i] * 0.9, 0.42, rs), 0.08))
    tip, T = leg.c[-1], leg.T[-1]
    for side in (-1, 1):  # paired claws
        d = _n(T + side * dorsal * 0.55)
        ops.append(("add", cord([tip - T * 0.3, tip + d * 0.8, tip + d * 1.4 - (0, 0, 0.35)], [0.5, 0.42, rs]), 0.08))
    return ops


def standing(side, hy, fx, fy, zk):
    h = np.array([side * 2.6, hy, 9.4])
    d = np.array([fx, fy, 0.0]) - (h[0], h[1], 0)
    rows = ((0, 9.4), (0.12, 10.6), (0.27, zk - 2.6), (0.38, zk - 0.3), (0.47, zk), (0.62, zk * 0.68), (0.77, zk * 0.36), (0.9, 2.6), (0.985, 0.75))
    return [(h[0] + d[0] * u, h[1] + d[1] * u, z) for u, z in rows]


RAISED = [(2.4, -6.2, 10.2), (4.2, -6.6, 12.0), (6.4, -7.2, 15.4), (8.0, -8.0, 18.6), (9.3, -9.2, 20.4), (10.6, -12.4, 20.9), (11.2, -15.4, 19.4),
          (11.2, -17.6, 16.8), (10.6, -18.8, 13.6)]


def head_ops(C, R):
    """Oni's head facing local -Y. Returns (flesh ops, mane ops, detail ops)."""
    P = lambda *q: C + R @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(*q), rad, R if rr is None else R @ rr)  # noqa: E731
    rf = config.r_feature
    b = [("add", E((0, 0.2, 0.5), (3.6, 3.4, 3.4)), 0.0), ("add", E((0, -2.0, -0.9), (2.5, 1.7, 1.0)), 0.6),
         ("add", E((0, -1.5, -4.3), (2.3, 2.3, 0.95), rot_matrix(14, 0, 0)), 0.4)]
    for s in (-1, 1):
        b += [("add", E((s * 2.5, -1.7, -0.5), (1.15, 1.1, 0.8)), 0.45), ("add", E((s * 2.45, -0.1, -2.6), (0.85, 1.5, 2.0)), 0.5)]
    b.append(("sub", E((0, -2.6, -2.65), (2.0, 2.7, 1.15), rot_matrix(6, 0, 0)), 0.25))  # roaring mouth
    for s in (-1, 1):
        b.append(("sub", Sphere(P(s * 1.5, -3.5, 0.8), 1.12), 0.15))
        b.append(("add", Sphere(P(s * 1.5, -2.9, 0.75), 0.95), 0.0))
        b.append(("add", cord([P(s * 0.35, -3.7, 1.25), P(s * 1.3, -3.55, 2.05), P(s * 2.5, -2.75, 2.85), P(s * 3.3, -1.5, 3.5)], [0.62, 0.66, 0.58, 0.38]), 0.22))
        b.append(("add", cord([P(s * 0.7, -3.4, -0.2), P(s * 1.5, -3.4, -0.45), P(s * 2.5, -2.7, 0.05)], [0.3, 0.34, 0.3]), 0.15))  # lower lid
        b.append(("add", cord([P(s * 0.9, -3.6, -0.75), P(s * 1.9, -3.2, -1.3), P(s * 2.5, -2.3, -2.6)], [0.42, 0.45, 0.35]), 0.2))  # snarl fold
        b.append(("add", E((s * 0.85, -3.95, -0.6), (0.6, 0.62, 0.5)), 0.2))
        b.append(("add", cord([P(s * 0.2, -3.2, 2.25), P(s * 0.9, -2.85, 2.95), P(s * 1.7, -2.0, 3.5)], [0.28, 0.32, 0.28]), 0.18))  # forehead furrow
    b.append(("add", E((0, -3.8, -0.25), (0.75, 1.0, 0.85)), 0.25))
    for z in (0.62, 1.15):
        b.append(("add", E((0, -3.85, z), (0.75, 0.42, 0.22)), 0.1))  # knotted root of the nose
    for s in (-1, 1):
        b.append(("sub", Sphere(P(s * 0.6, -4.5, -0.85), 0.3), 0.08))
        b.append(("sub", Sphere(P(s * 1.42, -3.95, 0.72), 0.36), 0.04))  # pupils
    d = []
    for s in (-1, 1):  # horns, ears, tusks, spider's fangs, small eyes
        hp = [P(s * 1.9, -1.3, 3.2), P(s * 2.9, -1.4, 4.9), P(s * 3.5, -1.0, 6.7), P(s * 3.2, -0.9, 8.3), P(s * 2.5, -1.2, 9.5)]
        hr = [1.05, 0.88, 0.68, 0.5, rf(0.3)]
        horn = cord(hp, hr)
        d.append(("add", horn, 0.25))
        for u in (0.12, 0.22, 0.32, 0.42, 0.52):
            c, T, _, _, r = horn.at(u)
            d.append(("add", Torus(c, T, r[0] * 0.92, config.fdm_pick(0.22, 0.3)), 0.08))
        ear = Loft([(*P(s * 3.2, -0.2, 0.2), 0.45, 0.9, 0.9), (*P(s * 4.4, 0.3, 0.9), 0.42, 0.95, 0.8), (*P(s * 5.9, 1.0, 2.1), rf(0.34), rf(0.36), rf(0.36))], (0, 0, 1), blade=True)
        d.append(("add", ear, 0.2))
        d.append(("add", cord([P(s * 1.55, -3.0, -3.85), P(s * 1.8, -3.75, -2.9), P(s * 1.85, -3.75, -1.7)], [0.58, 0.48, rf(0.24)]), 0.08))
        d.append(("add", cord([P(s * 1.05, -3.2, -1.3), P(s * 1.1, -3.6, -2.0), P(s * 1.05, -3.6, -2.75)], [0.46, 0.4, rf(0.24)]), 0.06))
        fang = cord([P(s * 2.7, -0.9, -3.4), P(s * 3.7, -2.7, -3.6), P(s * 3.3, -4.5, -4.6), P(s * 2.1, -5.3, -5.7)], [1.05, 0.95, 0.68, rf(0.3)])
        d.append(("add", fang, 0.3))
        for x, y, z, r in ((0.42, -2.55, 3.3, 0.38), (1.0, -1.85, 3.85, 0.34), (0.38, -1.75, 4.0, 0.32)):
            d.append(("add", Sphere(P(s * x, y, z), config.fdm_pick(r, r + 0.08)), 0.02))
    for x in (-0.55, 0.0, 0.55):
        d.append(("add", Cone(P(x, -3.4, -1.35), P(x, -3.6, -1.95), config.fdm_pick(0.3, 0.52), rf(0.24)), 0.04))
    for x in (-1.0, -0.36, 0.36, 1.0):
        d.append(("add", Cone(P(x, -3.55 + 0.25 * x * x, -3.75), P(x, -3.75 + 0.25 * x * x, -3.05), config.fdm_pick(0.32, 0.52), rf(0.24)), 0.04))
    k = config.fdm_pick(1.0, 1.65)  # thickness of the tongue
    tongue = ((0, 0.2, -3.4, 0.9, 0.4, 0.5), (0.05, -2.2, -3.3, 0.85, 0.38, 0.45), (0.2, -4.2, -3.7, 0.78, 0.36, 0.4),
              (0.4, -5.0, -4.9, 0.62, 0.34, 0.36), (0.4, -5.0, -6.1, config.fdm_pick(0.4, 0.55), 0.32, 0.32))
    d.append(("add", Loft([(*P(x, y, z), w, u * k, v * k) for x, y, z, w, u, v in tongue], (0, -0.6, 1)), 0.12))
    m = []
    rng = np.random.default_rng(4)
    for ring, (y, rad, L, n) in enumerate(((-0.9, 3.45, 3.8, 15), (0.7, 3.6, 4.8, 17), (2.2, 2.9, 5.2, 13))):
        for i in range(n):  # mane: rings of locks from the cheeks over the crown, swept back
            a = math.radians(-48 + 276 * (i + 0.5 * (ring % 2)) / (n - 0.5))
            o = np.array([math.cos(a), 0, math.sin(a)])
            q = P(*(o * rad * 0.93 + (0, y, 0.4)))
            side = R @ np.cross(o, (0, 1.0, 0))
            m.append(("add", lock(q, R @ (o * 0.85 + (0, 0.55, 0)), L * rng.uniform(0.85, 1.15), 0.62, side, R @ (o * 0.15 + np.array([0, 1.0, -0.35])), t=0.36, wob=rng.uniform(-0.14, 0.14)), 0.12))
    for i, x in enumerate((-1.7, -0.9, 0.0, 0.9, 1.7)):  # beard
        m.append(("add", lock(P(x, -2.7 + 0.35 * abs(x), -4.75), R @ np.array([x * 0.2, -0.5, -1.0]), 2.9 - 0.5 * abs(x), 0.5, R @ np.array([1.0, 0, 0]), R @ np.array([0, 0.5, -1.0]), wob=0.12 * (-1) ** i), 0.12))
    return b, m, d


SKULLS = [  # x, y, z, yaw, pitch, roll: in the wound, falling, heaped
    (6.0, 9.2, 13.0, 75, 10, 15), (6.3, 11.8, 12.0, 100, -15, -20), (6.6, 10.4, 10.4, 60, 25, 10), (7.7, 12.4, 9.8, 120, 20, 30),
    (8.0, 11.0, 8.3, 80, -20, 40), (8.9, 12.9, 7.4, 60, 15, -30), (9.2, 11.4, 6.1, 95, 10, 5), (9.4, 13.8, 5.2, 130, -20, 20), (10.6, 12.2, 4.3, 70, 10, -15),
    (8.4, 12.0, 3.6, 40, 0, 0), (9.2, 15.2, 3.2, 150, 10, 10), (11.8, 13.9, 2.9, 95, -5, 20), (12.4, 11.6, 1.6, 60, 0, -10), (8.0, 14.0, 1.6, 0, 0, 0), (7.2, 16.4, 1.4, 160, 5, 15),
    (10.0, 17.6, 1.4, 140, -10, 0), (12.6, 16.2, 1.4, 110, 10, 25), (14.6, 14.0, 1.3, 80, 0, -20), (10.6, 14.6, 1.5, 0, 0, 0), (10.4, 11.6, 1.6, 30, 0, 0), (14.6, 16.6, 1.3, 95, 0, 12), (8.6, 20.4, 1.2, 170, -20, 30)]


def skulls(H):
    ops = [("add", Ellipsoid((8.4, 14.9, H + 0.2), (2.6, 2.7, 1.9)), 0.0)]  # core of the heap, so that no pocket is sealed under it
    for x, y, z, yaw, pit, rol in SKULLS:
        ops += skull_ops((x, y, H + z), yaw, pit, rol, scale=config.fdm_pick(0.7, 0.78))
    return ops


def beast(H, seed):
    global TOP
    f = Field((-24.4, -24.0, H - 0.9), (24.4, 24.0, H + 24.8), config.vox(config.fdm_pick(0.125, 0.128)))
    Zv = lambda p: np.asarray(p, float) + (0, 0, H)  # noqa: E731
    ops = [("add", Furred([(x, y, z + H, a, b, c) for x, y, z, a, b, c in ABDOMEN], (0, 0, 1), config.fdm_pick(24, 16), config.fdm_pick(0.46, 0.4), abdomen_tiers), 0.0),
           ("add", Furred([(0, y, z + H, a, b, c) for y, z, a, b, c in ((-8.5, 11.6, 2.8, 2.3, 2.6), (-5.6, 10.8, 4.0, 2.7, 3.0), (-2.4, 10.4, 4.1, 2.7, 2.9), (0.4, 10.4, 2.9, 2.1, 2.3), (2.2, 11.2, 1.5, 1.3, 1.3))],
                          (0, 0, 1), config.fdm_pick(16, 11), 0.36, body_tiers), 0.5)]
    f.apply_ops(ops)
    legs = []
    for lg in LEGS:
        legs += leg_ops(standing(*lg), H)
    for s in (-1, 1):
        k = np.array([s, 1, 1.0])
        pts = np.array(RAISED) * k
        if s < 0:  # the right one higher and wider
            pts = pts + np.linspace(0, 1, len(pts))[:, None] * np.array([-1.6, 1.6, 2.6])
        legs += leg_ops(pts, H)
    # spinnerets
    for x, z in ((-0.75, 12.9), (0.75, 12.9), (0.0, 13.9)):
        legs.append(("add", Cone((x, 19.2, H + z), (x * 1.3, 21.0, H + z + 0.2), 0.75, 0.48), 0.2))
    f.apply_ops(legs)
    # the cut: a deep slot down the left side with curled lips
    cut = np.array([(5.4, 7.6, 16.4), (6.9, 9.0, 14.2), (7.0, 10.6, 12.0), (6.2, 12.2, 9.9), (4.6, 13.4, 8.6)])
    f.apply_ops([("sub", cord([Zv(p) for p in cut], [0.35, 1.5, 1.9, 1.6, 0.4]), 0.25)])
    skin = Swept([(x, y, z + H, a, b, c) for x, y, z, a, b, c in ABDOMEN], (0, 0, 1))

    def on_skin(p):  # move p radially to the abdomen's surface
        o = np.array([0.0, p[1], 14.0 + H])
        d = _n(Zv(p) - o)
        ts = np.linspace(2.0, 9.0, 141)
        q = o + ts[:, None] * d
        return q[int(np.argmin(np.abs(skin.coords(q)[0])))]
    lips = []
    for sgn in (-1, 1):
        w = np.array([0.1, 1.5, 1.9, 1.6, 0.1])[:, None] * sgn * np.array([0.0, 0.83, 0.55])
        lips.append(("add", cord([on_skin(p + o) for p, o in zip(cut, w)], [0.4, 0.55, 0.62, 0.55, 0.4]), 0.25))
    f.apply_ops(lips + skulls(H))
    C, R = Zv(HEAD), rot_matrix(-6, 0, 7)
    flesh, mane, det = head_ops(C, R)
    f.apply_ops(mane[:-5])
    f.apply_ops(flesh)
    f.apply_ops(mane[-5:] + det)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - 24.0, f.d.shape)).astype(np.float32)
    f.fill_voids()
    TOP = HEAD[2] + 3.9
    m = f.to_manifold()
    # skulls at the edge of the heap touch only the floor: keep them, drop loose crumbs
    return Manifold.batch_boolean([q for q in m.decompose() if q.volume() > 2.0], OpType.Add)


def web_ops(H, rng):
    """A torn orb web lying over the floor, as raised threads."""
    r = config.fdm_pick(0.32, 0.56)
    c, n = np.array([-1.0, 1.0]), 17
    ang = np.sort(2 * math.pi * (np.arange(n) + rng.uniform(-0.25, 0.25, n)) / n)
    pt = lambda a, q: np.array([c[0] + q * math.cos(a), c[1] + q * math.sin(a), H + 0.36])  # noqa: E731
    ops = [("add", Cone(pt(a, 2.0), pt(a, 24.5), r, r), 0.0) for a in ang]
    for k, q in enumerate(np.arange(5.0, 23.0, config.fdm_pick(2.6, 3.6))):
        for i in range(n):
            if rng.random() < 0.13:
                continue
            a, b = ang[i], ang[(i + 1) % n] + (2 * math.pi if i == n - 1 else 0)
            mid = pt((a + b) / 2, q * math.cos((b - a) / 2) - 0.45)
            ops += [("add", Cone(pt(a, q), mid, r, r), 0.08), ("add", Cone(mid, pt(b, q), r, r), 0.08)]
    return ops


def kabuto(c, M):
    """Samurai's helmet: ribbed bowl, lamed neck guard, turned-back wings, peak and stag-beetle crest."""
    P = lambda *q: c + M @ np.asarray(q, float)  # noqa: E731
    ops = []
    for i, (rr, z) in enumerate(((2.75, 0.55), (3.1, 0.05), (3.45, -0.45))):  # neck guard, wide at the back
        for j in range(15):
            a0, a1 = (math.radians(-55 + 290 * k / 15) for k in (j, j + 1))
            ops.append(("add", Cone(P(rr * math.cos(a0), rr * math.sin(a0), z), P(rr * math.cos(a1), rr * math.sin(a1), z), 0.36), 0.04))
    ops.append(("add", Ellipsoid(P(0, 0, 0.8), (2.65, 2.85, 2.45), M), 0.05))
    for i in range(12):
        a = math.pi * 2 * i / 12
        q = [P(2.68 * math.cos(a) * math.cos(e), 2.88 * math.sin(a) * math.cos(e), 0.8 + 2.48 * math.sin(e)) for e in np.linspace(0.05, 1.35, 6)]
        ops.append(("add", cord(q, [config.fdm_pick(0.17, 0.3)] * 6), 0.04))
    ops.append(("add", Torus(P(0, 0, 3.2), M[:, 2], 0.5, 0.28), 0.05))
    ops.append(("add", Ellipsoid(P(0, -2.9, 0.6), (2.0, 1.0, config.fdm_pick(0.42, 0.62)), M @ rot_matrix(18, 0, 0)), 0.1))
    ops.append(("add", Sphere(P(0, -2.95, 1.5), 0.62), 0.05))
    r = config.r_haft(0.4)
    for s in (-1, 1):
        ops.append(("add", Ellipsoid(P(s * 2.75, -1.9, 0.9), (0.95, config.fdm_pick(0.42, 0.6), 0.8), M @ rot_matrix(0, 0, -s * 25)), 0.1))
        ops.append(("add", cord([P(s * 0.2, -2.9, 1.5), P(s * 1.3, -3.2, 2.5), P(s * 1.9, -3.2, 4.0), P(s * 1.5, -3.1, 5.6)], [0.5, 0.52, 0.48, r]), 0.05))
    return ops


def katana(p, d, side):
    """Sword stuck point down at p, its grip along d; side: the direction the blade is broad in."""
    u, _, w = frame(d, side)
    v = np.cross(w, u)
    M = np.stack([u, v, w], 1)
    P = lambda *q: p + M @ np.asarray(q, float)  # noqa: E731
    t = config.fdm_pick(0.36, 0.56)
    ops = [("add", Loft([(*P(0, -0.35, -1.0), t, 0.75, 0.75), (*P(0, 0, 3.0), t, 0.75, 0.75), (*P(0, -0.1, 6.6), t, 0.75, 0.75)], v, blade=True), 0.0),
           ("add", Ellipsoid(P(0, 0, 6.7), (1.35, 1.35, config.fdm_pick(0.44, 0.62)), M), 0.05), ("add", Cone(P(0, 0, 6.7), P(0, 0.25, 11.0), 0.6, 0.55), 0.05), ("add", Sphere(P(0, 0.25, 11.0), 0.66), 0.05)]
    for i in range(6):  # crossed wrapping
        z = 7.5 + 0.62 * i
        ops.append(("add", Torus(P(0, 0.05 * i, z), M @ _n((0, 0.55 * (-1) ** i, 1)), 0.55, 0.2), 0.03))
    return ops


def cocoon(H):
    """A victim wrapped in silk, lying on his back, the face pressing through and one hand free."""
    c, M = np.array([-8.2, -17.0, H + 1.35]), rot_matrix(0, 0, -24)
    P = lambda *q: c + M @ np.asarray(q, float)  # noqa: E731
    E = lambda q, rad: Ellipsoid(P(*q), rad, M)  # noqa: E731
    body = Loft([(*P(6.2, 0, 0.2), 0.75, 0.7, 0.9), (*P(5.4, 0, 0.3), 0.95, 1.15, 1.3), (*P(3.0, 0, 0), 1.25, 1.15, 1.3), (*P(0.2, 0, 0.1), 1.65, 1.4, 1.5), (*P(-2.2, 0, 0.2), 2.05, 1.65, 1.6),
                 (*P(-3.3, 0, 0.2), 1.4, 1.2, 1.4), (*P(-4.6, 0, 0.45), 1.35, 1.35, 1.5), (*P(-6.0, 0, 0.3), 0.8, 0.8, 1.0)], (0, 0, 1))
    ops = [("add", body, 0.0)]
    r = config.fdm_pick(0.22, 0.32)
    for u, tilt in ((0.06, 20), (0.13, -25), (0.2, 25), (0.27, -20), (0.34, 25), (0.42, -25), (0.5, 20), (0.57, -20), (0.64, 25), (0.97, 0)):
        cc, T, U, S, rr = body.at(u)
        q = []
        for a in np.linspace(-115, 115, 13):
            sl = math.tan(math.radians(tilt)) * math.sin(math.radians(a)) * rr[0]
            c2, _, U2, S2, r2 = body.at(np.clip(u + sl / 12.5, 0, 1))
            q.append(c2 + S2 * math.sin(math.radians(a)) * r2[0] + U2 * math.cos(math.radians(a)) * (r2[1] if abs(a) < 90 else r2[2]))
        ops.append(("add", cord(q, [r] * 13), 0.06))
    f0 = np.array([-4.7, 0, 1.45])  # face: brow, nose, cheeks, open mouth, eye hollows
    ops += [("add", E(f0 + (0.0, 0, 0.1), (1.25, 1.0, 0.6)), 0.25), ("add", E(f0 + (-0.05, 0, 0.6), (0.5, 0.28, 0.42)), 0.1), ("add", E(f0 + (-0.6, 0, 0.55), (0.24, 0.85, 0.28)), 0.12)]
    for s in (-1, 1):
        ops.append(("sub", Sphere(P(*(f0 + (-0.2, s * 0.48, 0.82))), 0.36), 0.08))
    ops.append(("sub", Ellipsoid(P(*(f0 + (0.78, 0, 0.7))), (0.34, 0.4, 0.5), M), 0.08))
    rf = config.r_feature
    w = [P(-1.4, -1.6, 0.6), P(-1.0, -2.3, 1.8), P(-1.1, -2.4, 3.3)]  # forearm and clawing hand
    ops.append(("add", cord(w, [0.62, 0.55, 0.48]), 0.15))
    ops.append(("add", E((-1.1, -2.4, 3.8), (0.62, 0.36, 0.62)), 0.15))
    for i, dx in enumerate((-0.75, -0.25, 0.25, 0.75)):
        a = P(-1.1 + dx * 0.65, -2.4, 4.1)
        ops.append(("add", cord([a, a + M @ np.array([dx * 0.45, 0.0, 0.8]), a + M @ np.array([dx * 0.6, 0.45, 1.3])], [rf(0.3), rf(0.3), rf(0.28)]), 0.03))
    return ops


def ground(H, seed):
    rng = np.random.default_rng(seed)
    ops = web_ops(H, rng)
    rock = Noise3(1.3, seed + 3)
    st = [(-12.4, 17.6, 2.2, 11.5), (-9.2, 19.6, 1.5, 6.2), (-15.6, 15.4, 1.3, 5.0), (-4.6, 20.9, 1.1, 3.0), (1.6, 21.8, 1.5, 1.9), (17.0, 11.0, 1.3, 1.6), (-21.8, -5.0, 1.0, 1.9), (21.8, 2.6, 1.1, 1.8), (-17.6, -14.6, 1.2, 1.7), (15.6, -15.6, 1.5, 1.8)]
    f = Field((-24.4, -24.4, H - 0.9), (24.4, 24.4, H + 15.0), config.vox(0.125))
    for x, y, r, z in st:  # stalagmites: stacked, dripped drums
        n = max(3, int(z / 1.3))
        q = [(x + 0.12 * math.sin(i * 2.1), y + 0.12 * math.cos(i * 1.7), H - 0.5 + (z + 0.5) * i / n) for i in range(n + 1)]
        rr = [max(0.5, r * (1 - 0.78 * (i / n) ** 0.8) * (1 + 0.1 * (-1) ** i)) for i in range(n + 1)]
        L = cord(q, rr)
        f.add(Displace(L, lambda X, Y, Z: 0.22 * rock(X, Y, Z * 0.6), 0.25), 0.4)
    r = config.r_haft(0.42)
    top = np.array([-12.4, 17.6, H + 10.6])
    f.apply_ops(ops)
    ex = [("add", cord([np.array([0.0, 20.6, H + 13.9]), np.array([-6.2, 20.4, H + 10.6]), top], [0.6, r, 0.6]), 0.2)]
    for e in ((-20.4, 11.0), (-6.0, 22.6)):
        ex.append(("add", cord([top - (0, 0, 1.2), (top + (*e, H)) / 2 - (0, 0, 0.6), np.array([*e, H + 0.1])], [0.6, r, 0.7]), 0.2))
    ex += cocoon(H) + kabuto(np.array([5.2, -18.6, H + 1.0]), rot_matrix(-6, 8, 14)) + katana(np.array([12.4, -17.4, H + 0.2]), (0.22, 0.12, 1.0), (0.5, 0.9, 0))
    f.apply_ops(ex)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - 23.8, f.d.shape)).astype(np.float32)
    f.fill_voids()
    return f.to_manifold()


def build(seed=1032):
    D = META["diam"]
    _, H, _ = base_dims(D)
    base, _ = textured_base(D, "rocky", seed=seed)
    # merge the flat runs of voxel facets, far below print resolution; the round base keeps its own facets
    slim = lambda m: m.simplify(0.01) if config.QUALITY == "print" else m  # noqa: E731
    return no_specks(base + slim(ground(H, seed)) + slim(beast(H, seed)), n=400)


def measure_height(m):
    """Crown of the head above the base top (horns and legs excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tsuchigumo.py",
#  "items": [
#   {"id": "detail:tsuchigumo", "name": "Tsuchigumo", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/tsuchigumo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "mountain"],
#     "features": ["horns", "mane", "oni face", "skulls", "spider body", "striped legs", "tusks", "webs"],
#     "gear": ["kabuto", "katana"],
#     "origin": ["japanese"],
#     "pose": ["rearing, front legs raised"],
#     "race": ["tsuchigumo"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "legs", "tusks"]}}
#  ]}
# ///
