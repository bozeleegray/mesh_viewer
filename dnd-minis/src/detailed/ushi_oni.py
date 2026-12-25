"""Ushi-oni, Large, 50 mm base: the ox demon of western Japanese folklore, a monster with the horned head of
an ox on the body of a huge spider that haunts rocky coasts and river mouths, poisons with its breath and
devours fishermen. It crouches on the shore rocks at the water's edge, forelegs raised to strike, its ox head
low and lowing, horns swept forward, a fang-filled maw under its muzzle, a ruff of coarse hair round its
neck, and a tiger-banded, bristly spider abdomen behind. A fisherman's broken oar and a fish basket lie on the
rocks.

Built directly as one signed-distance field in the 50 mm frame: a cephalothorax and a big tiger-banded
abdomen with coarse hair, bristles and spinnerets; eight segmented legs (coxa, femur, patella, tibia,
metatarsus, tarsus) with joint bands, hair and hooked claws, the front pair raised high and out to strike; an
ox head with a long muzzle, nostrils and a nose ring, heavy brow, small fierce eyes, ears, smooth horns sweeping
forward, a toothed maw with tusks and drool, chelicera-like fangs under the jaw and a long, shaggy ruff;
layered shore rocks with barnacles, seaweed and a tidal pool; a broken oar and a basket of fish.

FDM: every surface grows by 0.2 mm.

Base (rocky): wet shore rocks.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Ushi-oni", "diam": 50.0, "size": "L", "height": 24.0, "color": (92, 74, 64)}
TAGS = {"category": "monster", "race": "ushi-oni", "creature_type": "monstrosity", "role": "brute",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["ox head", "spider body", "eight legs", "horns", "fangs", "hair ruff"],
        "pose": "crouched on shore rocks, forelegs raised"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=5521):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 27.0), config.vox(0.145 if config.FDM else 0.137))
    nz = Noise3(0.8, seed)
    fine = Noise3(0.3, seed + 1)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    hide = lambda X, Y, Z: 0.15 * nz(X, Y, Z) + 0.06 * fine(X, Y, Z)
    rock = lambda X, Y, Z: 0.35 * nz(X * 0.6, Y * 0.6, Z * 0.6) + 0.1 * fine(X, Y, Z)
    # ---- shore rocks: stacked, flat-faced strata with barnacles, seaweed and a tidal pool
    strata = lambda X, Y, Z: 0.12 * nz(X * 0.7, Y * 0.7, Z * 2.0) + 0.04 * fine(X, Y, Z)
    rocks = [(-2.0, 2.0, 9.0, 7.0, 4.4, 10, 3), (9.0, -6.0, 5.0, 4.0, 3.4, -30, 2), (-12.0, -6.0, 4.5, 3.5, 2.9, 40, 2),
             (12.5, 9.0, 5.0, 4.0, 2.0, 15, 1)]
    for (x, y, a, b, c, rz, nl) in rocks:
        for k in range(nl):  # each layer a little smaller and twisted, so the edges step like bedded rock
            sh = 1.0 - 0.22 * k
            zc = G - 0.6 + (c / nl) * (k + 0.5)
            off = np.array([0.5 * k * math.cos(rz), -0.4 * k, 0.0])
            f.add(Displace(Box(np.array([x, y, zc]) + off, np.array([a * sh, b * sh, c / nl * 0.5 + 0.3]), min(0.9, c / nl * 0.45),
                               rot_matrix(rng.uniform(-3, 3), rng.uniform(-3, 3), rz + 9 * k)), strata, 0.2), k=0.35)
    pool = np.array([12.5, 9.0, G + 1.45])
    f.sub(Ellipsoid(pool + np.array([0, 0, 0.55]), (3.4, 2.6, 0.95), rot_matrix(0, 0, 15)), k=0.3)  # tidal pool basin
    f.add(Ellipsoid(pool + np.array([0, 0, -0.35]), (3.3, 2.5, 0.5), rot_matrix(0, 0, 15)), k=0.0)  # still water
    for r_ in (0.7, 1.4):
        f.add(Torus(pool + np.array([-0.6, 0.3, 0.13]), (0, 0, 1.0), r_, 0.1), k=0.03)  # ripples
    for j in range(16):  # barnacles on the rock flanks and tops
        x, y, a, b, c, rz, nl = rocks[j % 4]
        ang = rng.uniform(0, 2 * math.pi)
        R2 = rot_matrix(0, 0, rz)
        q = np.array([x, y, 0]) + R2 @ np.array([a * 0.78 * math.cos(ang), b * 0.78 * math.sin(ang), 0])
        bp = np.array([q[0], q[1], G - 0.6 + c * rng.uniform(0.55, 0.9)])
        if np.hypot(bp[0] - pool[0], bp[1] - pool[1]) < 3.6:
            continue
        f.add(Cone(bp, bp + np.array([0, 0, 0.75]), 0.75, 0.42), k=0.1)
        f.sub(Sphere(bp + np.array([0, 0, 0.95]), 0.3), k=0.03)  # opening
    for j in range(7):  # strands of seaweed draped over the rock edges
        x, y, a, b, c, rz, nl = rocks[j % 3]
        ang = rng.uniform(0, 2 * math.pi)
        d = np.array([math.cos(ang), math.sin(ang), 0])
        top = np.array([x, y, G + c - 0.7]) + d * min(a, b) * 0.55
        Q = spline([top, top + d * 1.6 + np.array([0, 0, 0.2]), top + d * 2.6 + np.array([0.4, 0.3, -c * 0.55]),
                    np.array([x, y, G]) + d * (max(a, b) + 1.2) + np.array([0.5, -0.3, 0.0])], 4)
        Q = [np.array([q_[0], q_[1], max(q_[2], G - 0.1)]) for q_ in Q]
        f.add(Displace(Tube(Q, [rf(0.38)] * len(Q)), lambda X, Y, Z: 0.08 * fine(X * 3, Y * 3, Z * 3), 0.08), k=0.15)
    # ---- cephalothorax and abdomen
    th = np.array([0.0, -1.5, G + 8.5])
    f.add(Displace(Ellipsoid(th, (5.0, 5.5, 3.4), rot_matrix(12, 0, 0)), hide, 0.22), k=0.8)
    ab = np.array([0.0, 8.8, G + 10.0])
    Ra = rot_matrix(-22, 0, 0)

    def tiger(X, Y, Z):
        """Tiger bands: raised chevron stripes round the abdomen, with coarse hair texture along it."""
        dx, dy, dz = X - ab[0], Y - ab[1], Z - ab[2]
        qx = Ra[0, 0] * dx + Ra[1, 0] * dy + Ra[2, 0] * dz
        qy = Ra[0, 1] * dx + Ra[1, 1] * dy + Ra[2, 1] * dz
        ph = qy / 8.0 * 5.2 * math.pi + 1.4 * np.abs(qx) / 7.0 * math.pi + 0.5 * nz(X * 0.5, Y * 0.5, Z * 0.5)
        band = np.clip((np.sin(ph) - 0.15) / 0.45, 0, 1)
        hair = 0.07 * nz(X * 2.2, Y * 0.5, Z * 2.2) + 0.03 * fine(X * 2, Y * 2, Z * 2)
        return -0.38 * band + hair
    f.add(Displace(Ellipsoid(ab, (7.0, 8.0, 6.2), Ra), tiger, 0.46), k=1.2)
    f.add(Cone(th + np.array([0, 4.0, 0.3]), ab - Ra @ np.array([0, 6.5, 0]), 2.6, 2.6), k=1.0)  # pedicel
    for j in range(22):  # coarse bristles along the back and flanks
        t = rng.uniform(-0.6, 0.75)
        s_ = rng.uniform(-0.75, 0.75)
        p = ab + Ra @ np.array([7.0 * s_ * math.sqrt(1 - t * t), 8.0 * t, 6.2 * math.sqrt(max(1 - t * t - s_ * s_, 0.05)) * 0.98])
        d = _n(p - ab + np.array([0, 3.0, 0.5]))
        f.add(Cone(p - d * 0.2, p + d * rng.uniform(1.0, 1.7), 0.4, rf(0.3)), k=0.12)
    sp = ab + Ra @ np.array([0, 8.0, -1.2])
    for sx in (-1, 0, 1):  # spinnerets
        f.add(Cone(sp + np.array([sx * 0.9, -0.6, 0.0]), sp + np.array([sx * 1.2, 0.9, -0.3]), 0.6, 0.4), k=0.3)
    # ---- eight segmented legs: coxa, femur, patella, tibia, metatarsus, tarsus, with joint bands and hair;
    # the front pair raised high and out to the sides, clear of the horns, the claws poised to strike
    legs = [(-1, 0, None), (1, 0, None),
            (-1, 1, (-19.0, -6.0, 0.0)), (1, 1, (19.5, -5.0, 0.0)),
            (-1, 2, (-19.0, 6.0, 0.0)), (1, 2, (18.5, 8.0, 0.0)),
            (-1, 3, (-14.0, 17.0, 0.0)), (1, 3, (13.5, 18.0, 0.0))]

    def hairs(a_, b_, r_, n, out_hint, L=1.0):
        ax = _n(b_ - a_)
        u = _n(np.cross(ax, np.array([0, 0, 1.0])) if abs(ax[2]) < 0.9 else np.cross(ax, np.array([1.0, 0, 0])))
        v = np.cross(ax, u)
        for k in range(n):
            t = (k + 0.5) / n
            ang = k * 2.4 + rng.uniform(-0.3, 0.3)
            o = math.cos(ang) * u + math.sin(ang) * v
            if np.dot(o, out_hint) < -0.3:
                o = -o
            p = a_ + (b_ - a_) * t
            f.add(Cone(p + o * (r_ * 0.8), p + o * (r_ + 0.6 * L) + ax * (0.9 * L), 0.33, rf(0.3)), k=0.08)

    for sx, i, foot in legs:
        root = th + np.array([sx * 3.8, -3.0 + 2.2 * i, -0.4])
        side = np.array([sx, 0, 0.0])
        if i == 0:
            cox = root + np.array([sx * 1.6, -0.8, 0.9])
            knee = root + np.array([sx * 6.8, -2.6, 8.2])
            pat = knee + np.array([sx * 0.9, -1.2, 0.5])
            ank = pat + np.array([sx * 1.1, -5.2, 0.3])
            mt = ank + np.array([-sx * 0.3, -3.0, -1.9])
            ft = mt + np.array([-sx * 0.3, -1.4, -1.5])
        else:
            ft = np.array(foot, float) + np.array([0, 0, G + 0.5])
            cox = root + _n(np.array([ft[0] - root[0], ft[1] - root[1], 0])) * 1.6 + np.array([0, 0, 0.6])
            mid = (root + ft) / 2
            knee = np.array([mid[0] * 1.08 + sx * 1.5, mid[1], max(root[2], ft[2]) + 7.0 - 1.0 * i])
            pat = knee + _n(ft - knee) * 1.3 + np.array([0, 0, 0.3])
            ank = ft + (pat - ft) * 0.55
            mt = ft + (pat - ft) * 0.18 + _n(np.array([ft[0], ft[1], 0])) * 0.3
        f.add(Displace(Tube([root, cox], [1.7, 1.6]), hide, 0.2), k=0.6)  # coxa
        f.add(Tube(spline([cox, (cox + knee) / 2 + np.array([0, 0, 0.6]), knee], 3), list(np.linspace(1.5, 1.25, 7))), k=0.15)  # femur
        f.add(Tube([knee, pat], [1.2, 1.1]), k=0.12)  # patella
        f.add(Tube([pat, ank], [1.05, 0.88]), k=0.12)  # tibia
        f.add(Tube([ank, mt], [0.82, 0.68]), k=0.1)  # metatarsus
        f.add(Tube([mt, ft], [0.62, 0.5]), k=0.1)  # tarsus
        for jt, r_ in ((cox, 1.62), (knee, 1.28), (pat, 1.12), (ank, 0.9), (mt, 0.7)):  # joint bands
            nxt = {id(cox): knee, id(knee): pat, id(pat): ank, id(ank): mt, id(mt): ft}[id(jt)]
            f.add(Torus(jt, _n(nxt - jt), r_, 0.2), k=0.06)
        d = _n(ft - mt)
        claw = ft + d * 0.6 + (np.array([0, 0, -0.5]) if i else np.array([0, -0.5, -0.4]))
        f.add(Cone(ft, claw, 0.48, rf(0.3)), k=0.08)  # hooked claw
        hairs(cox, knee, 1.35, 9, side + np.array([0, 0, 0.5]), 1.1)
        hairs(pat, ank, 0.95, 6, side, 0.9)
    # ---- the ox head, low and forward, with a longer muzzle
    hc = th + np.array([0, -8.2, 3.2])
    Rh = rot_matrix(-18, 0, 0)
    SC = 1.3
    P = lambda v: hc + Rh @ (np.asarray(v, float) * SC)
    f.add(Displace(Ellipsoid(P((0, 0, 0.4)), (4.42, 4.29, 4.03), Rh), hide, 0.2), k=0.6)  # skull
    f.add(Displace(Ellipsoid(P((0, -3.0, -0.6)), (3.4, 3.0, 2.7), Rh), hide, 0.2), k=1.0)  # upper muzzle
    f.add(Displace(Ellipsoid(P((0, -4.6, -1.1)), (3.3, 3.2, 2.55), Rh), hide, 0.2), k=1.0)  # long muzzle
    f.add(Ellipsoid(P((0, -6.4, -1.2)), (3.1, 1.3, 2.3), Rh), k=0.6)  # nose pad
    for sx in (-1, 1):
        f.sub(Ellipsoid(P((sx * 0.95, -7.3, -1.0)), (0.62, 0.78, 0.85), Rh @ rot_matrix(0, sx * 15, 0)), k=0.15)  # nostrils
    f.add(Torus(P((0, -7.25, -1.6)), Rh @ np.array([0, 1.0, 0]), 0.98, rf(0.4)), k=0.1)  # nose ring
    f.add(Ellipsoid(P((0, -0.9, 2.3)), (4.16, 1.69, 1.23), Rh), k=0.6)  # heavy brow
    for sx in (-1, 1):
        e = P((sx * 2.2, -2.2, 1.35))
        f.sub(Ellipsoid(e, (0.98, 0.78, 0.65), Rh), k=0.12)
        f.add(Sphere(e + Rh @ np.array([sx * 0.05, 0.26, 0]), 0.66), k=0.04)  # small fierce eye
        f.add(Ellipsoid(P((sx * 3.7, 0.6, 1.4)), (1.82, 0.72, 1.04), Rh @ rot_matrix(0, sx * 25, sx * 25)), k=0.3)  # ear
        hp = [P((sx * 2.4, 0.2, 2.8)), P((sx * 5.2, -0.2, 3.4)), P((sx * 6.9, -2.2, 5.2)), P((sx * 6.4, -5.0, 6.9)),
              P((sx * 5.0, -6.6, 7.2))]
        Q = spline(hp, 5)
        n = len(Q)
        f.add(Tube(Q, [1.6 * (1 - i / (n - 1)) ** 0.8 + rf(0.32) * (i / (n - 1)) for i in range(n)]), k=0.4)  # smooth horn sweeping forward
        for i in (1, 2):
            f.add(Torus(Q[i], _n(Q[i + 1] - Q[i - 1]), 1.6 * (1 - i / (n - 1)) ** 0.8, 0.17), k=0.06)  # growth rings at the root
    mc = P((0, -5.0, -2.7))
    f.sub(Ellipsoid(mc, (2.9, 2.6, 0.95), Rh), k=0.2)  # gaping maw
    for x in np.linspace(-2.0, 2.0, 7):  # teeth along the upper jaw
        tb = mc + Rh @ np.array([x, -1.6 + 0.35 * abs(x), 0.75])
        f.add(Cone(tb, tb + Rh @ np.array([0, -0.1, -1.0 + 0.15 * abs(x)]), 0.42, rf(0.3)), k=0.05)
    for x in (-1.7, 1.7):  # lower tusks
        tb = mc + Rh @ np.array([x, -1.4, -0.8])
        f.add(Cone(tb, tb + Rh @ np.array([0, -0.2, 1.1]), 0.48, rf(0.3)), k=0.05)
    dr = mc + Rh @ np.array([0.8, -2.2, -0.6])
    Qd = spline([dr, dr + np.array([0.1, -0.3, -1.5]), dr + np.array([0.0, -0.2, -3.0])], 3)
    f.add(Tube(Qd, list(np.linspace(0.5, rf(0.36), len(Qd)))), k=0.12)  # drool
    f.add(Sphere(Qd[-1] + np.array([0, 0, -0.2]), rf(0.5)), k=0.1)
    for sx in (-1, 1):  # chelicera fangs under the jaw
        a = P((sx * 1.3, -3.6, -2.9))
        f.add(Ellipsoid(a, (0.91, 1.17, 1.04), Rh), k=0.2)
        f.add(Tube(spline([a, a + Rh @ np.array([sx * 0.26, -0.8, -1.8]), a + Rh @ np.array([-sx * 0.4, -1.7, -2.7])], 3),
                   [0.8, 0.72, 0.62, 0.55, 0.48, 0.42, rf(0.34)]), k=0.12)
    # a long, shaggy ruff of coarse hair round the neck, falling back over the thorax
    for tier, (rr, L, z0) in enumerate(((3.3, 4.8, 0.0), (3.7, 3.4, 0.4))):
        for j in range(15):
            a = j * 2 * math.pi / 15 + tier * 0.2 + rng.uniform(-0.1, 0.1)
            d = np.array([math.cos(a), 0.0, math.sin(a)])
            if d[2] < -0.55:
                continue
            p0 = P((rr * d[0], 1.6 + 0.4 * tier, rr * 0.95 * d[2] + z0))
            p1 = p0 + np.array([d[0] * 2.0, L * 0.55, d[2] * 1.2 + 0.4])
            p2 = p0 + np.array([d[0] * 2.8 + rng.uniform(-0.4, 0.4), L, d[2] * 1.0 - 1.6])
            Qr = spline([p0, p1, p2], 3)
            f.add(Displace(Tube(Qr, list(np.linspace(0.85, rf(0.36), len(Qr)))), lambda X, Y, Z: 0.05 * fine(X * 3, Y * 3, Z * 3), 0.05), k=0.25)
    HEAD_TOP = float(max(P((6.9, -2.2, 5.2))[2] + 2.0, ab[2] + 7.0) + 1.0 - H)
    # ---- a broken oar and a fish basket, large enough to read at the table
    f.add(Box(np.array([-6.5, -17.0, G + 0.35]), np.array([5.6, 0.62, 0.5]), 0.2, rot_matrix(0, 4, 18)), k=0.2)  # oar shaft
    f.add(Box(np.array([-12.6, -19.2, G + 0.3]), np.array([2.4, 1.35, 0.42]), 0.2, rot_matrix(0, 4, 18)), k=0.2)  # blade
    for j in range(3):  # splintered break at the shaft's end
        f.add(Cone(np.array([-1.3, -15.1, G + 0.4]) + np.array([0, (j - 1) * 0.35, 0]),
                   np.array([-0.2 + 0.3 * j, -14.6 + (j - 1) * 0.5, G + 0.5]), 0.36, rf(0.3)), k=0.08)
    bc = np.array([8.5, -16.5, G + 2.3])
    f.add(Cone(bc - np.array([0, 0, 1.9]), bc + np.array([0, 0, 1.2]), 2.0, 2.55), k=0.15)
    f.add(Torus(bc + np.array([0, 0, 1.15]), (0, 0, 1.0), 2.05, 0.5), k=0.1)  # rolled rim
    for z in (-1.1, -0.35, 0.4, 1.05):
        f.add(Torus(bc + np.array([0, 0, z]), (0, 0, 1.0), 2.25 + 0.17 * z, 0.16), k=0.03)  # weave bands
    for j in range(12):  # upright withies
        a = j * 2 * math.pi / 12
        f.add(Tube([bc + np.array([2.05 * math.cos(a), 2.05 * math.sin(a), -1.8]), bc + np.array([2.55 * math.cos(a), 2.55 * math.sin(a), 1.15])], [0.14, 0.14]), k=0.03)
    for j, (dx, rz) in enumerate(((0.3, 20), (-0.5, -35))):  # fish over the rim
        fc = bc + np.array([dx, -0.3 * j, 1.3])
        f.add(Ellipsoid(fc, (0.65, 2.2, 0.6), rot_matrix(0, 30 - 20 * j, rz)), k=0.1)
        tail = fc + rot_matrix(0, 30 - 20 * j, rz) @ np.array([0, -2.4, 0])
        f.add(Ellipsoid(tail, (0.9, 0.35, 0.45), rot_matrix(0, 30 - 20 * j, rz)), k=0.1)
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the horns or the abdomen, whichever is higher, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ushi_oni.py",
#  "items": [
#   {"id": "detail:ushi_oni", "name": "Ushi-oni", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/ushi_oni.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["eight legs", "fangs", "hair ruff", "horns", "ox head", "spider body"],
#     "origin": ["japanese"],
#     "pose": ["crouched on shore rocks, forelegs raised"],
#     "race": ["ushi-oni"],
#     "role": ["brute"]}}
#  ]}
# ///
