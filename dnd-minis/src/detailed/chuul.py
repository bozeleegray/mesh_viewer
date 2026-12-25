"""Chuul, Large, 50 mm base: an armoured aberration like a monstrous lobster rearing on a drowned
ruin's shore, both great pincers raised and open, the mass of paralysing tentacles round its mouth
writhing forward, the segmented tail curled along the ground behind.

Body: a high domed cephalothorax plate with grooved seams between head, thorax and tail, a strong knobbed
midline keel and side spines, reared up at the front; six thick walking legs (`giant_crab._walking_leg`)
with joint plates and rows of spines; two thick jointed arms with knobbed joints, raised plate collars and
spined crests, ending in huge open pincers (`giant_crab._chela`) with serrated teeth along both cutting
edges. Tail: six overlapping abdominal segments meeting in crisp creases, each with an overlapping plate
edge and a shadow crease under it, curving back and down to a fan of five paddles. Head: a blunt brow
plate with small dark eyes set under it, mandibles, and eight writhing tentacles round the mouth (the
upper three reaching up and forward), curling at their ends, with suckers underneath (resin). Carapace
surface: a pitted, gnarled shell texture.

Base (rocky): wet stones, a toppled flat-ended column drum (`Cyl`) with a broken rim, wet seaweed draped
over stone and drum, smooth puddles and a skull.

Engraved HP 93 (SRD 5.1 Chuul).

Conventions: millimetres, Z up, the chuul faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.giant_crab import _chela, _walking_leg
from detailed.mummy import Band
from detailed.parts import skull_ops

META = {"name": "Chuul", "diam": 50.0, "size": "L", "height": 50.0, "color": (96, 116, 92)}
TAGS = {"category": "monster", "race": "chuul", "creature_type": "aberration", "role": "brute",
        "weapons": ["pincers", "tentacles"], "gear": [], "armor": "none",
        "features": ["carapace", "pincers", "tentacles", "segmented tail", "many legs"], "pose": "rearing, pincers raised"}
HEAD_TOP = None


class Cyl(Cone):
    """Flat-ended cylinder (a frustum) from a (radius ra) to b (radius rb); `Cone` is round-ended."""

    def __call__(self, X, Y, Z):
        ba = self.b - self.a
        L = float(np.linalg.norm(ba)) + 1e-12
        n = ba / L
        px, py, pz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        t = px * n[0] + py * n[1] + pz * n[2]
        radial = np.sqrt(np.maximum(px * px + py * py + pz * pz - t * t, 0.0))
        dr = radial - (self.ra + (self.rb - self.ra) * np.clip(t / L, 0.0, 1.0))
        dz = np.abs(t - 0.5 * L) - 0.5 * L
        return np.minimum(np.maximum(dr, dz), 0.0) + np.sqrt(np.maximum(dr, 0.0) ** 2 + np.maximum(dz, 0.0) ** 2)


def build(seed=9393):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    ops = OpList()
    det = []
    Rb = rot_matrix(-26, 0, 0)  # the front reared up
    cc = np.array([0.0, -1.0, Z(11.0)])
    Pb = lambda q: cc + Rb @ np.asarray(q, float)  # noqa: E731
    # ---- cephalothorax: a high domed plate, a belly beneath
    ops.add(Ellipsoid(Pb((0, 0, 0)), (5.6, 8.0, 4.4), Rb), 0.0)
    ops.add(Ellipsoid(Pb((0, 0.5, -2.4)), (4.6, 7.0, 2.8), Rb), 1.0)  # underside
    ops.add(Ellipsoid(Pb((0, -7.4, 0.6)), (3.4, 2.4, 2.6), Rb), 1.0)  # head
    ops.add(Ellipsoid(Pb((0, -8.2, 1.8)), (3.2, 1.2, 1.0), Rb), 0.5)  # brow plate
    # ---- tail: six overlapping segments curving back and down to a fan
    tail = [np.array([0.0, 6.5, Z(8.6)])]
    for i in range(1, 7):
        a = math.radians(8 + 14 * i)
        tail.append(tail[-1] + np.array([0.3 * math.sin(i), 2.4 * math.cos(a) + 0.6, -2.4 * math.sin(a) * 0.7]))
    for i, p in enumerate(tail):
        t = i / 6
        ops.add(Ellipsoid(p, (4.6 - 2.2 * t, 2.0, 3.0 - 1.6 * t)), 0.5 if i == 0 else 0.22)  # crisp creases between segments
    tend = tail[-1]
    tend_z = max(tend[2], Z(1.0))
    for j in range(5):  # tail fan paddles
        a = math.radians(-60 + 30 * j)
        d = np.array([math.sin(a), math.cos(a), 0.0])
        c = np.array([tend[0], tend[1], tend_z]) + d * 2.6
        c[2] = Z(0.7)
        ops.add(Band(c, (0, 0, 1), 2.4, 1.1, 0.4, side=d), 0.4)
    # ---- six walking legs
    up = np.array([0, 0, 1.0])
    for i, y in enumerate((-3.0, 0.5, 4.0)):
        for sx in (-1, 1):  # thick, armoured walking legs: joint plates and spines
            root = np.array([sx * 3.6, y, Z(7.6 - 0.5 * i)])
            tip = np.array([sx * (15.5 - 0.8 * i), y + (i - 1) * 3.5 - 1.0, Z(0.35)])
            r0 = 1.75
            kh = Z(10.5 - 0.8 * i)
            _walking_leg(ops, det, root, tip, kh, None, r0, H)
            out = _n((tip - root) * np.array([1, 1, 0]))
            L = np.linalg.norm((tip - root)[:2])
            knee = root + out * 0.46 * L
            knee[2] = kh
            carp = root + out * 0.6 * L
            carp[2] = kh - 0.35
            ankle = root + out * 0.8 * L
            ankle[2] = 0.45 * kh + 0.55 * tip[2] + 0.6
            Ry = rot_matrix(0, 0, math.degrees(math.atan2(out[1], out[0])))
            for jq, sc_ in ((knee, 1.0), (carp, 0.85), (ankle, 0.72)):
                det.append(("add", Ellipsoid(jq + up * r0 * 0.3 * sc_, np.array([0.72, 0.6, 0.52]) * r0 * sc_, Ry), 0.15))  # joint plate
            for a_, b_, ts_, zo, ln in ((root, knee, (0.3, 0.5, 0.7), 0.85, 0.8), (carp, ankle, (0.35, 0.7), 0.62, 0.6)):
                for t_ in ts_:
                    p_ = a_ + (b_ - a_) * t_ + up * r0 * zo
                    det.append(("add", Cone(p_ - up * 0.25, p_ + out * 0.3 + up * ln, rf(0.36), _tip(0.12)), 0.05))  # spines
    # ---- arms and great pincers, raised and open
    for sx in (-1, 1):
        sh = Pb((sx * 4.4, -5.6, -0.6))
        el = np.array([sx * 11.0, -8.0, Z(15.5)])
        wr = np.array([sx * 9.0, -14.0, Z(20.0)])
        ops.add(Cone(sh, el, 1.9, 1.6), 0.6)
        ops.add(Sphere(el, 1.9), 0.4)
        ops.add(Cone(el, wr, 1.6, 1.5), 0.4)
        ops.add(Sphere(wr, 1.6), 0.3)
        for a_, b_, ra, rb in ((sh, el, 1.9, 1.6), (el, wr, 1.6, 1.5)):  # arm plates: raised collars and a spined crest
            ax_ = _n(b_ - a_)
            for t_ in (0.3, 0.68):
                r_ = ra + (rb - ra) * t_
                det.append(("add", Band(a_ + (b_ - a_) * t_, ax_, r_ + 0.28, r_ + 0.28, config.fdm_pick(0.34, 0.5)), 0.08))
            top_ = _n(up - ax_ * (ax_ @ up))
            for t_ in (0.45, 0.85):
                p_ = a_ + (b_ - a_) * t_ + top_ * (ra + (rb - ra) * t_) * 0.9
                det.append(("add", Cone(p_ - top_ * 0.2, p_ + top_ * 0.9 + ax_ * 0.25, rf(0.4), _tip(0.12)), 0.05))
        for p in (el, wr):  # joint knobs
            for j in range(3):
                d = _n(rng.normal(size=3))
                det.append(("add", Sphere(p + d * 1.6, rf(0.55)), 0.2))
        d = _n(np.array([-sx * 0.25, -0.75, 0.55]))
        cu = _n(np.array([-sx * 1.0, 0.0, 0.25]))
        _chela(ops, det, wr, d, up_c := cu, 5.4, 3.0, 5.0, 36, rng)
        # serrated teeth along both cutting edges (the finger geometry as giant_crab._chela / _finger lay it out)
        uc = _n(up_c - np.dot(up_c, d) * d)
        end = wr + d * 5.4
        tipr = config.fdm_pick(0.17, 0.5)
        for root_, ang, sign, r0f in ((end - uc * 1.5 - d * 0.35, -6, -1, 1.56), (end + uc * 1.38 - d * 0.35, 36, 1, 1.44)):
            aa = math.radians(ang)
            dd = d * math.cos(aa) + uc * math.sin(aa)
            nn = -d * math.sin(aa) + uc * math.cos(aa)
            edge = nn if sign < 0 else -nn
            curl = -sign * 0.26 * 5.0
            for k_ in range(9):
                t_ = 0.14 + 0.72 * k_ / 8
                c_ = root_ + dd * 5.75 * t_ + nn * curl * t_ ** 2.2
                r_ = tipr + (r0f - tipr) * (1 - t_) ** 0.55
                b_ = c_ + edge * r_ * 0.8
                ln = (0.6 if k_ % 2 == 0 else 0.4) * (1.0 - 0.4 * t_)
                det.append(("add", Cone(b_ - edge * 0.15, b_ + edge * ln + dd * 0.12, rf(0.27), _tip(0.1)), 0.04))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(36.0)), h)
    f.apply_ops(ops.ops)
    # ---- carapace: midline keel, dorsal knobs, side spines, segment rims
    nup = Rb @ np.array([0, 0, 1.0])
    for j in range(16):  # a strong midline keel, knobbed at intervals
        t = j / 15
        q = Pb((0, -7.0 + 14.5 * t, 0))
        tp = f.surface_point(q, nup, t_max=8.0)
        if tp is not None:
            f.add(Ellipsoid(tp - nup * 0.15, np.array([config.fdm_pick(0.5, 0.62), 0.75, 0.8 - 0.25 * t]), Rb), k=0.2)
            if j % 4 == 1:
                f.add(Sphere(tp + nup * 0.45, rf(0.5 - 0.1 * t)), k=0.12)
    for sx in (-1, 1):
        for j in range(5):
            q = Pb((0, -5.0 + 2.8 * j, 0.6))
            tp = f.surface_point(q, Rb @ _n(np.array([sx * 1.0, 0, 0.15])), t_max=8.0)
            if tp is not None:
                d = Rb @ _n(np.array([sx * 1.0, 0.3, 0.4]))
                f.add(Cone(tp - d * 0.3, tp + d * 1.5, rf(0.6), _tip(0.2)), k=0.15)
    for i in range(1, len(tail)):
        p = tail[i] - np.array([0, 1.0, 0])
        tp = f.surface_point(p, (0, 0, 1), t_max=6.0)
        if tp is not None:
            w_ = 3.9 - 1.8 * i / 6
            f.add(Ellipsoid(tp - np.array([0, 0, 0.25]), (w_, 0.42, 0.55)), k=0.1)  # the overlapping plate edge
            f.sub(Ellipsoid(tp + np.array([0, 0.6, -0.35]), (w_ * 0.92, 0.2, 0.32)), k=0.04)  # the shadow crease under it
    # ---- head: small dark eyes under the brow, mandibles, mouth tentacles
    for sx in (-1, 1):
        f.add(Sphere(Pb((sx * 1.9, -9.0, 1.0)), 0.55), k=0.1)
        f.add(Cone(Pb((sx * 1.0, -9.3, -0.8)), Pb((sx * 0.4, -10.6, -1.6)), rf(0.6), _tip(0.2)), k=0.15)  # mandibles
    mouth = Pb((0, -9.4, -1.4))
    for j in range(8):  # writhing tentacles, the upper three reaching up and forward, ringed with suckers
        a = 2 * math.pi * j / 8
        o = Rb @ np.array([1.2 * math.cos(a), 0, 0.9 * math.sin(a)])
        p = mouth + o
        reach = math.sin(a) > 0.5
        d0 = _n(np.array([math.cos(a) * 0.55, -1.0, 0.85 if reach else -0.75]))
        side = _n(np.cross(d0, up))
        ph, ph2 = rng.uniform(0, 6.28), rng.uniform(0, 6.28)
        n_ = 14
        seg_l = rng.uniform(6.5, 9.0) / n_
        pts = [p]
        for i in range(n_):
            u_ = i / n_
            tg = _n(d0 + side * 0.55 * math.sin(ph + i * 0.75) + up * 0.35 * math.cos(ph2 + i * 0.6)
                    + side * (1.4 * u_ ** 2 if j % 2 else -1.4 * u_ ** 2))  # writhing, curling at the end
            q = pts[-1] + tg * seg_l
            q[2] = max(q[2], Z(1.3))
            pts.append(q)
        rs = [rf(0.78 - 0.44 * i / n_) for i in range(n_ + 1)]
        for i in range(n_):
            f.add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k=0.15 if i == 0 else 0.06)
        if not config.FDM:
            for i in range(3, n_ - 1, 2):
                tg = _n(pts[i + 1] - pts[i])
                ns = _n(np.cross(tg, side))
                if ns[2] > 0:
                    ns = -ns  # suckers on the underside
                q = pts[i] + ns * rs[i] * 0.85
                f.add(Sphere(q, 0.25), k=0.04)
                f.sub(Sphere(q + ns * 0.13, 0.12), k=0.02)
    # ---- pitted, gnarled shell texture
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.6
    n1 = Noise3(1.2, seed)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    ql = np.stack([Xb - cc[0], Yb - cc[1], Zb - cc[2]], 1) @ Rb  # body-local coordinates
    seam = np.zeros(len(ql))
    for ys in (-6.0 - 0.12 * np.abs(ql[:, 0]), np.full(len(ql), 6.4)):  # head / thorax and thorax / tail seams
        seam = np.maximum(seam, np.clip((0.2 - np.abs(ql[:, 1] - ys)) / 0.2, 0.0, 1.0))
    seam *= (ql[:, 2] > -1.6) & (np.abs(ql[:, 0]) < 6.2) & (np.abs(ql[:, 1]) < 9.0)
    f.d[band] = (f.d[band] + 0.08 * n1(Xb, Yb, Zb) + config.fdm_pick(0.22, 0.28) * seam * seam * (3 - 2 * seam)).astype(np.float32)
    for op, p, k in det:
        f.apply(p, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(cc, (0, 0, 1), t_max=10.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- shore of a drowned ruin: wet stones, a toppled column drum, a skull
    gops = [("add", Ellipsoid((-12.0, 10.5, Z(0.5)), (3.0, 2.2, 1.4), rot_matrix(0, 6, 30)), 0.0),
            ("add", Ellipsoid((-9.0, 14.0, Z(0.3)), (1.8, 1.4, 0.9)), 0.3)]
    cd = np.array([12.5, 10.0, Z(1.9)])
    ca = _n(np.array([0.5, -1.0, 0.0]))
    gops.append(("add", Cyl(cd - ca * 2.2, cd + ca * 2.2, 2.3, 2.3), 0.15))  # column drum on its side, flat-ended
    for j in range(10):  # fluting
        a = 2 * math.pi * j / 10
        u = _n(np.cross(ca, (0, 0, 1)))
        v = np.cross(ca, u)
        o = (u * math.cos(a) + v * math.sin(a)) * 2.35
        gops.append(("sub", Cone(cd - ca * 2.0 + o, cd + ca * 2.0 + o, 0.3), 0.05))
    u_ = _n(np.cross(ca, (0, 0, 1)))
    for o_ in ((0.0, 1.0), (0.7, 0.4), (-0.6, 0.7)):  # a broken edge bitten out of one rim
        gops.append(("sub", Sphere(cd + ca * 2.3 + u_ * o_[0] * 2.0 + np.array([0, 0, o_[1] * 2.0]), 0.9), 0.15))
    gops += skull_ops((-5.0, -15.5, Z(1.4)), yaw=-30, pitch=-10, scale=0.75)
    for pc, pr, pa in (((-6.0, 8.0), (3.2, 2.0), 20), ((7.0, -12.0), (2.6, 1.7), -35), ((-13.5, -4.0), (2.2, 1.5), 70)):  # smooth puddles
        gops.append(("add", Ellipsoid((pc[0], pc[1], Z(-0.12)), (pr[0], pr[1], 0.34), rot_matrix(0, 0, pa)), 0.2))
    wt = config.fdm_pick(0.33, 0.52)
    for path in ([(-15.5, 8.0, 0.25), (-13.5, 9.6, 1.4), (-11.6, 10.6, 1.9), (-9.6, 11.6, 1.2), (-8.2, 13.6, 0.25)],
                 [(10.4, 13.0, 0.25), (11.4, 11.4, 2.2), (12.6, 10.0, 4.2), (13.8, 8.6, 2.6), (15.0, 7.4, 0.3)],
                 [(-10.5, 13.5, 0.25), (-12.6, 14.2, 0.25), (-14.0, 12.6, 0.25), (-15.6, 13.2, 0.25)]):  # wet seaweed draped over stone and drum
        pp = [np.array([x_, y_, Z(z_)]) for x_, y_, z_ in path]
        for k_ in range(len(pp) - 1):
            for t_ in np.linspace(0, 1, 5)[:-1]:
                q = pp[k_] + (pp[k_ + 1] - pp[k_]) * t_
                tg = _n(pp[k_ + 1] - pp[k_])
                sd = _n(np.cross(tg, (0, 0, 1)))
                q = q + sd * 0.35 * math.sin(7.0 * (k_ + t_))
                gops.append(("add", Ellipsoid(q, (0.62, 0.62, wt), rot_matrix(0, 0, math.degrees(math.atan2(tg[1], tg[0])))), 0.15))
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the carapace above the base top (raised pincers excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chuul.py",
#  "items": [
#   {"id": "detail:chuul", "name": "Chuul", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/chuul.jpg", "hp": 93, "armor_class": 16, "challenge": 4.0, "stat_block": "Chuul (SRD 5.1)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "plane-of-water", "underdark", "water"],
#     "features": ["carapace", "many legs", "pincers", "segmented tail", "tentacles"],
#     "immunity": ["poison"],
#     "pose": ["rearing, pincers raised"],
#     "race": ["chuul"],
#     "role": ["brute"],
#     "weapons": ["pincers", "tentacles"]}}
#  ]}
# ///
