"""Bake-kani, Medium, 25 mm base: the monster crab of Japanese (Yamanashi) folklore, which appears at a ruined
mountain temple in the guise of a monk and poses a riddle to the travelling priests who stay the night, killing any
who cannot answer, until one sees through it ("a crab, with two big legs and eight small, walking sideways with
eyes that look to the heavens") and strikes it with his tokko. It looms over the temple veranda, a huge armoured
crab rearing up with claws raised, eye stalks lifted, a tattered monk's kesa still draped over its shell, the
priest's dropped vajra and a candle on the boards.

Built directly as one signed-distance field in the 25 mm frame: a broad carapace reared toward the viewer with
spines and tubercles along its front edge; two great, heavy chelae raised (tall keeled palms, thick fingers with
serrated cutting edges, after `giant_crab._chela`); eight walking legs in a wide crab splay, each with a high,
arched knee and a curved, pointed dactyl; eye stalks rising from the front margin so the eyes peer over its
edge; mouthparts. The kesa is a cloth draped over the shell: a shell-hugging layer over the top that falls in
folds down the sides and back to a ragged hem, sewn from a patchwork of rectangular panels in brick-bond columns
(seams, alternate panels standing proud) with a border along its diagonal front edge. The veranda is laid in
irregular boards (uneven widths, butt joints, ragged ends, slightly warped and out of level), one of them broken
through to the ground with splintered ends and its snapped piece fallen into the hole; a shoji frame with a
broken corner lies fallen on the boards; a candle stand and the priest's tokko.

Base (flagstone): a ruined temple veranda.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.giant_crab import _chela, _seg
from detailed.undead import Tube, spline

META = {"name": "Bake-kani", "diam": 25.0, "size": "M", "height": 14.0, "color": (150, 60, 40)}
TAGS = {"category": "monster", "race": "bake_kani", "creature_type": "monstrosity", "role": "riddling monster",
        "weapons": [], "gear": ["kesa", "tokko", "candle stand", "shoji frame"], "armor": "none",
        "features": ["giant crab", "carapace", "raised pincers", "serrated chelae", "eye stalks",
                     "patchwork monk's kesa", "broken veranda", "fallen shoji"],
        "pose": "rearing over a veranda with claws raised"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _ell(x, y, z, a, b, c):
    """Approximate distance to an axis-aligned ellipsoid (z may be 0 for an ellipse)."""
    k0 = np.sqrt((x / a) ** 2 + (y / b) ** 2 + (z / c) ** 2)
    k1 = np.sqrt((x / a ** 2) ** 2 + (y / b ** 2) ** 2 + (z / c ** 2) ** 2) + 1e-6
    return k0 * (k0 - 1.0) / k1


def _kesa(cc, Rm, radii, seed):
    """Cloth draped over the carapace (centre cc, rotation Rm, radii): offset over the top, falling in folds below
    the shell's rim to a ragged hem; patchwork seams in the panel columns; cut along a diagonal front edge."""
    A, B, C = (r + 0.3 for r in radii)
    t = config.fdm_pick(0.8, 0.85)
    nz = Noise3(0.9, seed + 5)

    def fn(X, Y, Z):
        dx, dy, dz = X - cc[0], Y - cc[1], Z - cc[2]
        lx = Rm[0, 0] * dx + Rm[1, 0] * dy + Rm[2, 0] * dz
        ly = Rm[0, 1] * dx + Rm[1, 1] * dy + Rm[2, 1] * dz
        lz = Rm[0, 2] * dx + Rm[1, 2] * dy + Rm[2, 2] * dz
        dn = np.clip(-lz, 0.0, None)                   # depth below the rim
        th = np.arctan2(ly / B, lx / A)
        fold = 0.2 * np.sin(13 * th + 0.8 * np.sin(4 * th)) * np.minimum(dn / 0.8, 1.0)
        flare = 0.22 * dn
        zz = np.maximum(lz, 0.0)
        d_out = _ell(lx, ly, zz, A + flare, B + flare, C) - fold
        d_in = _ell(lx, ly, zz, A + flare - t, B + flare - t, C - t) - fold
        # patchwork: columns across the shell, panels in brick bond (rows run down the back over the rim)
        s = ly + dn
        col = np.floor((lx + 20.0) / 1.55)
        gx = np.abs(((lx + 20.0) % 1.55) - 0.775)
        sr = s + 0.6 * (col % 2)
        row = np.floor((sr + 20.0) / 1.25)
        gy = np.abs(((sr + 20.0) % 1.25) - 0.625)
        g = np.minimum(0.775 - gx, 0.625 - gy)
        seam = 0.1 * np.clip(1.0 - g / 0.11, 0.0, 1.0)
        proud = -0.07 * (((col + row) % 3) == 0)
        # region: below the hem, or in front of the diagonal front edge, is bare shell
        hem = -2.1 - 0.35 * np.sin(3 * th + 1.0) - 0.3 * nz(X, Y, Z) + 0.45 * np.clip(np.sin(9 * th + 2) - 0.6, 0, None) / 0.4
        r_hem = hem - lz
        front = -2.0 + 0.45 * lx + 0.2 * nz(X * 2, Y * 2, Z * 2)
        r_front = front - ly
        border = -0.09 * ((r_front > -0.55) & (r_front < -0.12))
        cloth = np.maximum(d_out + seam + proud + border, -d_in)
        return np.maximum(cloth, np.maximum(r_hem, r_front))

    lo = cc - np.array([radii[0] + 2.5, radii[1] + 2.5, radii[2] + 3.5])
    hi = cc + np.array([radii[0] + 2.5, radii[1] + 2.5, radii[2] + 2.0])
    return Func(fn, lo, hi)


def _leg(ops, det, root, tip, knee_h, r0):
    """Walking leg in a crab splay: merus rising steeply to a high knee, carpus and propodus falling outward, and
    a curved, pointed dactyl planted on the boards."""
    root, tip = np.asarray(root, float), np.asarray(tip, float)
    out = _n((tip - root) * np.array([1, 1, 0]))
    L = np.linalg.norm((tip - root)[:2])
    knee = root + out * 0.4 * L
    knee[2] = knee_h
    carp = root + out * 0.55 * L
    carp[2] = knee_h - 0.25
    ankle = root + out * 0.8 * L
    ankle[2] = 0.5 * knee_h + 0.5 * tip[2] + 0.4
    fl = config.fdm_pick(0.66, 0.95)
    pl = _n(np.cross(out, [0, 0, 1.0]))

    def vup(a, b):
        return _n(np.cross(_n(b - a), pl))
    _seg(ops, root, knee, r0 * fl, r0, vup(root, knee), 0.3, waist=0.75, swell=0.45)
    _seg(ops, knee, carp, r0 * 0.72 * fl, r0 * 0.74, vup(knee, carp), 0.08, waist=0.8)
    _seg(ops, carp, ankle, r0 * 0.66 * fl, r0 * 0.7, vup(carp, ankle), 0.08, waist=0.82, swell=0.4)
    # dactyl: bows outward and hooks down to a point on the boards
    tp = tip + np.array([0, 0, 0.08])
    mid = 0.5 * (ankle + tp) + out * 0.35 + np.array([0, 0, 0.35])
    pts = spline([ankle, mid, tp], 4)
    r_a = max(r0 * 0.52, config.r_haft(0.45))
    r_t = config.fdm_pick(0.3, 0.5)
    n = len(pts)
    ops.add(Tube(pts, [r_t + (r_a - r_t) * (1 - i / (n - 1)) ** 0.5 for i in range(n)]), 0.08)
    if not config.FDM:  # spines along the top of the merus
        for t in (0.3, 0.5, 0.7):
            p = root + (knee - root) * t + np.array([0, 0, r0 * 0.6])
            det.append(("add", Cone(p - np.array([0, 0, 0.1]), p + out * 0.25 + np.array([0, 0, 0.35]), 0.3, 0.3), 0.05))
    return knee


def build(seed=7777):
    global HEAD_TOP
    rng = np.random.default_rng(seed)
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.5), config.vox(config.fdm_pick(0.078, 0.09)))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    T = G + 0.5
    RC = R_top - 1.0
    # ---- veranda: a sub-floor and irregular boards over it
    f.add(Box(np.array([0, 0, (H - 0.5 + T - 0.42) / 2]), (12.5, 12.5, (T - 0.42 - H + 0.5) / 2), 0.05), k=0.0)
    xs = [-RC - 0.4]
    while xs[-1] < RC:
        xs.append(xs[-1] + rng.uniform(1.6, 2.7))
    broken = None
    for i in range(len(xs) - 1):
        x0, x1 = xs[i], xs[i + 1]
        xc, hw = 0.5 * (x0 + x1), 0.5 * (x1 - x0) - 0.09
        ye = math.sqrt(max(RC ** 2 - min(abs(x0), abs(x1)) ** 2, 1.0)) + 0.6
        y_lo, y_hi = -ye + rng.uniform(0.0, 0.9), ye - rng.uniform(0.0, 0.9)  # ragged board ends
        cuts = sorted(rng.uniform(y_lo + 2.5, y_hi - 2.5, size=rng.integers(1, 3))) if y_hi - y_lo > 6 else []
        ys = [y_lo] + list(cuts) + [y_hi]
        is_broken = broken is None and 1.2 < xc < 4.2
        for j in range(len(ys) - 1):
            a, b = ys[j] + 0.08, ys[j + 1] - 0.08
            if is_broken and a < -7.0:   # the front segment of this board is broken through
                broken = (xc, hw, a, b)
                a = -6.6
            dz = rng.uniform(-0.08, 0.08)
            Rb = rot_matrix(rng.uniform(-0.9, 0.9), rng.uniform(-1.4, 1.4), rng.uniform(-0.8, 0.8))
            f.add(Box(np.array([xc, 0.5 * (a + b), T - 0.37 + dz]), (hw, 0.5 * (b - a), 0.37), 0.07, Rb), k=0.0)
    if broken is not None:
        xc, hw, a, b = broken
        # hole through the sub-floor down to the ground, under the missing piece
        f.sub(Box(np.array([xc, 0.5 * (a - 6.6), H + 0.5]), (hw + 0.05, 0.5 * (-6.6 - a) - 0.1, 0.55), 0.1), k=0.05)
        for j in range(5):  # splintered end of the standing piece
            x = xc - hw + 0.3 + (2 * hw - 0.6) * j / 4
            ln = (0.4, 1.0, 0.6, 1.3, 0.5)[j]
            p = np.array([x, -6.6, T - 0.3])
            f.add(Cone(p + np.array([0, 0.2, 0]), p + np.array([rng.uniform(-0.15, 0.15), -ln, -0.05]),
                       rf(0.32), rf(0.12)), k=0.03)
        # the snapped piece fallen into the hole, one end on the ground and one on the hole's edge
        bp = np.array([xc + 0.15, 0.5 * (a - 6.6) - 0.3, H + 0.55])
        f.add(Box(bp, (hw - 0.25, 1.4, 0.32), 0.07, rot_matrix(-12, 3, 6)), k=0.0)
        for j in range(4):
            x = bp[0] - hw + 0.5 + (2 * hw - 1.0) * j / 3
            p = np.array([x, bp[1] + 1.3, bp[2] + 0.3])
            f.add(Cone(p, p + np.array([0, (0.5, 0.9, 0.4, 0.7)[j], 0.15]), rf(0.3), rf(0.12)), k=0.03)
    # ---- fallen shoji frame, lying askew at the front left with a broken corner
    sc = np.array([-4.4, -6.2, T - 0.15])
    Rs = rot_matrix(3, -2, 22)
    sw, sh_, rw, rt = 2.55, 1.7, 0.36, 0.33
    fr_ = OpList()
    for sy in (-1, 1):
        fr_.add(Box(sc + Rs @ np.array([0, sy * (sh_ - rw), rt]), (sw, rw, rt), 0.06, Rs), 0.0)
    for sx in (-1, 1):
        fr_.add(Box(sc + Rs @ np.array([sx * (sw - rw), 0, rt]), (rw, sh_, rt), 0.06, Rs), 0.0)
    kb = config.fdm_pick(0.3, 0.4)
    for x in (-0.85, 0.85):
        fr_.add(Box(sc + Rs @ np.array([x, 0, rt * 0.9]), (kb, sh_ - 0.1, rt * 0.8), 0.04, Rs), 0.0)
    for y in (-0.45, 0.45):
        fr_.add(Box(sc + Rs @ np.array([0, y, rt * 0.9]), (sw - 0.1, kb, rt * 0.8), 0.04, Rs), 0.0)
    f.apply_ops(fr_.ops)
    corner = sc + Rs @ np.array([sw - 0.6, -sh_ + 0.5, rt])
    f.sub(Box(corner, (0.9, 0.75, 0.8), 0.1, rot_matrix(0, 0, 47)), k=0.05)
    p = sc + Rs @ np.array([sw - rw, -0.1, rt])  # the snapped stile stub
    f.add(Cone(p, p + Rs @ np.array([0.2, -0.7, 0.0]), rf(0.34), rf(0.14)), k=0.03)
    # ---- carapace, reared up toward the viewer
    cc = np.array([0.0, 1.2, T + 4.4])
    rad = (4.8, 3.7, 1.8)
    Rm = rot_matrix(-22, 0, 0)
    f.add(Displace(Ellipsoid(cc, rad, Rm), lambda X, Y, Z: 0.12 * nz(X * 2, Y * 2, Z * 2), 0.15), k=0.3)
    f.add(Ellipsoid(cc + Rm @ np.array([0, 0.3, -1.1]), (3.9, 2.9, 1.2), Rm), k=0.8)  # sternum
    for sx in (-1, 1):  # front-lateral shoulders
        f.add(Ellipsoid(cc + Rm @ np.array([sx * 2.2, -1.2, 0.0]), (2.7, 2.3, 1.5), Rm @ rot_matrix(0, 0, sx * 25)), k=0.8)
    # ---- the kesa draped over the shell
    f.add(_kesa(cc, Rm, rad, seed), k=0.15)
    # ---- spines and tubercles along the bare front edge
    for j in range(9):
        a = math.radians(-64 + 16 * j)
        dvec = Rm @ np.array([math.sin(a), -math.cos(a), 0.15])
        p = f.surface_point(cc, dvec)
        if p is None:
            continue
        ln = 0.9 if abs(j - 4) > 1 else 0.6
        f.add(Cone(p - dvec * 0.4, p + _n(dvec + np.array([0, -0.2, 0.25])) * ln, 0.42, rf(0.2)), k=0.08)
    for (x, y) in ((-1.4, -2.4), (1.4, -2.4), (0, -2.0), (-2.6, -1.7), (2.6, -1.7)):
        f.add(Sphere(cc + Rm @ np.array([x, y, 1.0]), 0.42), k=0.2)
    # ---- eight walking legs, splayed wide with high knees
    ops, det = OpList(), []
    for sx in (-1, 1):
        for i, ang in enumerate((-22, 10, 40, 66)):
            a = math.radians(ang)
            dirv = np.array([sx * math.cos(a), math.sin(a), 0.0])
            dy = -1.5 + i * 1.2
            root = cc + np.array([sx * 3.9, dy, -0.9 + 0.4 * dy])
            tip = np.array([0.0, cc[1], T]) + dirv * (9.8 - 0.3 * i)
            r_ = math.hypot(tip[0], tip[1])
            if r_ > RC - 0.5:
                tip[:2] *= (RC - 0.5) / r_
            _leg(ops, det, root, tip, cc[2] + 2.6 - 0.3 * i, 0.78 - 0.05 * i)
    # ---- two great chelae, raised and open toward the viewer
    zz = np.array([0, 0, 1.0])
    jaws = []
    PR = 2.3
    for sx in (-1, 1):
        sh = cc + np.array([sx * 3.6, -2.6, -0.3])
        el = np.array([sx * 6.7, cc[1] - 4.0, T + 5.0])
        wr = np.array([sx * 5.9, cc[1] - 5.9, T + 7.4])
        _seg(ops, sh, el, 0.95, 1.25, _n(np.cross(el - sh, [1.0, 0, 0])), 0.4, waist=0.78)  # merus
        _seg(ops, el, wr, 1.1, 1.15, zz, 0.3, waist=0.8, swell=0.6)                         # carpus
        for t in (0.35, 0.65):
            p = el + (wr - el) * t
            det.append(("add", Cone(p, p + np.array([sx * 0.7, -0.2, 0.7]), 0.42, rf(0.25)), 0.12))
        d = _n(np.array([-sx * 0.55, -0.25, 0.8]))
        up = _n(np.array([sx * 0.85, -0.45, 0.1]))  # the gape opens outward, the broad palm faces the viewer
        opn = 34 if sx < 0 else 26
        _chela(ops, det, wr, d, up, 3.2, PR, 3.0, opn, rng)
        jaws.append((wr, d, up, opn))
    f.apply_ops(ops.ops)
    # ---- serrated cutting edges on both fingers of each chela
    tipr = config.fdm_pick(0.17, 0.5)
    o2 = OpList()
    for kind, prim, k in det:
        (o2.add if kind == "add" else o2.sub)(prim, k)
    for wr, d, up, opn in jaws:
        uc = _n(up - np.dot(up, d) * d)
        end = wr + d * 3.2
        for root_, ang, sign, r0f in ((end - uc * PR * 0.5 - d * 0.35, -6, -1, PR * 0.52), (end + uc * PR * 0.46 - d * 0.35, opn, 1, PR * 0.48)):
            aa = math.radians(ang)
            dd = d * math.cos(aa) + uc * math.sin(aa)
            nn = -d * math.sin(aa) + uc * math.cos(aa)
            edge = nn if sign < 0 else -nn
            curl = -sign * 0.26 * 3.0
            for k_ in range(8):
                t_ = 0.12 + 0.7 * k_ / 7
                c_ = root_ + dd * 3.45 * t_ + nn * curl * t_ ** 2.2
                r_ = tipr + (r0f - tipr) * (1 - t_) ** 0.55
                b_ = c_ + edge * r_ * 0.75
                ln = (0.55 if k_ % 2 == 0 else 0.35) * (1.0 - 0.35 * t_)
                o2.add(Cone(b_ - edge * 0.15, b_ + edge * ln + dd * 0.1, rf(0.26), rf(0.1)), 0.04)
    f.apply_ops(o2.ops)
    # ---- eye stalks rising from the front margin, the eyes peering over its edge
    for sx in (-1, 1):
        b = cc + Rm @ np.array([sx * 1.0, -2.9, 0.9])
        m_ = b + np.array([sx * 0.25, -0.45, 1.1])
        e = b + np.array([sx * 0.45, -1.1, 2.0])
        f.add(Tube(spline([b, m_, e], 3), [0.5, 0.45, 0.42, 0.4, 0.38, 0.36, 0.35]), k=0.12)
        f.add(Ellipsoid(e + np.array([0, -0.1, 0.15]), (0.55, 0.55, 0.62)), k=0.06)
        f.sub(Tube([e + np.array([-0.7, -0.38, 0.25]), e + np.array([0.7, -0.38, 0.25])], [0.08, 0.08]), k=0.02)  # pupil slit
    fr = cc + Rm @ np.array([0, -3.4, -0.4])
    f.add(Ellipsoid(fr + np.array([0, 0.2, -0.6]), (1.1, 0.55, 0.75)), k=0.25)  # mouthparts
    for j in range(4):
        f.add(Box(fr + np.array([-0.45 + 0.3 * j, -0.2, -0.65]), (rf(0.12) if not config.FDM else 0.15, 0.13, 0.5), 0.04), k=0.02)
    # ---- candle stand and the priest's dropped tokko
    cs = np.array([6.3, -6.0, T])
    f.add(Cone(cs, cs + np.array([0, 0, 0.5]), 0.9, 0.6), k=0.05)
    f.add(Tube([cs + np.array([0, 0, 0.4]), cs + np.array([0, 0, 2.6])], [0.3, 0.3]), k=0.03)
    f.add(Tube([cs + np.array([0, 0, 2.6]), cs + np.array([0, 0, 3.8])], [0.42, 0.42]), k=0.03)  # candle
    tk = np.array([-0.6, -9.0, T + 0.3])
    f.add(Tube([tk + np.array([-0.6, 0, 0]), tk + np.array([0.6, 0, 0])], [0.35, 0.35]), k=0.03)
    for sx in (-1, 1):
        f.add(Cone(tk + np.array([sx * 0.6, 0, 0]), tk + np.array([sx * 1.4, 0, 0]), 0.42, rf(0.2)), k=0.03)
    # ---- clip to the base
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - RC).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    HEAD_TOP = float(m.bounding_box()[5] - H)
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the raised claws above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bake_kani.py",
#  "items": [
#   {"id": "detail:bake_kani", "name": "Bake-kani", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/bake_kani.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain", "ruins", "temple"],
#     "features": ["broken veranda", "carapace", "eye stalks", "fallen shoji", "giant crab", "patchwork monk's kesa", "raised pincers", "serrated chelae"],
#     "gear": ["candle stand", "kesa", "shoji frame", "tokko"],
#     "origin": ["japanese"],
#     "pose": ["rearing over a veranda with claws raised"],
#     "race": ["bake_kani"],
#     "role": ["riddling monster"]}}
#  ]}
# ///
