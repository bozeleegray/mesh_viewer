"""Crocodile (new monster), Large, 50 mm base: a big river crocodile crawling up a muddy bank, its
body swinging in an S-curve, the head turned toward the viewer and the tail sweeping round behind.

Body: one seamless form swept along a Catmull-Rom spline with a flattened section that changes
along it: a long tapering snout, a broad flat skull with raised eye sockets and slit-pupilled eyes
on top, a nostril dome at the tip, a thick neck, a broad belly-low body, heavy hips and a tail
that is taller than wide toward its tip. Jaws: open, with teeth along both edges (detail pass 2). Back: rows of raised oval osteoderms (scutes) in a grid over the
neck and back, two keeled rows down the tail that merge into a single crest of triangular plates.

Legs: splayed sprawling legs, each an upper leg held out sideways, an elbow or knee bent down, a
short lower leg and a webbed foot flat on the mud with clawed toes (five front, four rear).

Base (packed earth, a riverbank): a pool of still water at the front, a clump of reeds, a broken
spear shaft and pebbles.

Detail pass (#56, Personal#650): the tail crest is now upright, laterally flat plates, each a keel plate
rising to a blunt, back-raked point, taller toward the hips, so it reads in profile; the reeds are
curved stems rooted in muddy tussocks, every other one with a cattail head and spike; the broken spear
has a socket, a two-turn binding, a leaf-shaped blade with a midrib and a splintered break. The lateral
fold now sits inside the flank (it barely touched it and left hairline tunnels under it), and the belly
panel scores are shallower (they cut under the fold and left a thin flap).

Detail pass 2 (#56): the jaws gape. The skull and upper jaw are lifted 18 degrees about a hinge at the
back of the skull, the lower jaw rests its chin on the mud, conical teeth line both jaw edges, and the
mouth floor has a shallow trough with a tongue pad. The elbows and knees sit lower.

Engraved HP 19 (SRD 5.1 Crocodile).

Conventions: millimetres, Z up, the crocodile faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from manifold3d import Manifold

from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n

META = {"name": "Crocodile", "diam": 50.0, "size": "L", "height": 10.0, "color": (118, 128, 96)}
BODY_TOP = None
GAPE = 18.0  # detail pass 2: how far the upper jaw is lifted, degrees
TAGS = {"category": "monster", "race": "crocodile", "creature_type": "beast", "role": "ambusher",
        "weapons": ["bite"], "gear": ["spear"], "armor": "none",
        "features": ["scutes", "teeth", "tail crest", "slit pupils", "sprawling legs"], "pose": "crawling"}
# centreline (x, y, z above the base top), snout tip first
CTRL = [(-3.0, -21.6, 2.0), (-2.2, -16.0, 2.5), (-1.0, -11.0, 3.4), (0.0, -6.0, 4.0), (0.6, 0.0, 4.3),
        (0.8, 5.0, 4.1), (-0.6, 9.6, 3.3), (-4.6, 13.6, 2.4), (-10.0, 15.0, 1.7), (-15.0, 12.6, 1.3),
        (-18.4, 8.0, 1.05), (-19.6, 3.0, 0.95)]


def catmull(ctrl, n=400):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 30, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def profile(u):
    """Half-width and half-height of the section at u (0 snout tip, 1 tail tip)."""
    knots = [(0.0, 1.2, 0.8), (0.05, 1.7, 1.05), (0.13, 2.5, 1.45), (0.19, 3.3, 1.9), (0.24, 3.2, 2.1),
             (0.32, 4.6, 2.5), (0.42, 5.3, 2.75), (0.52, 4.9, 2.6), (0.58, 3.4, 2.35), (0.7, 1.75, 2.0),
             (0.85, 0.95, 1.45), (1.0, 0.42, 0.62)]
    k = np.array(knots)
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def frame_at(t):
    t = _n(t)
    x = _n(np.cross(t, (0, 0, 1.0)))  # to the animal's right... (sign irrelevant, symmetric)
    z = np.cross(x, t)
    return np.stack([x, t, z], 1)


def top_point(f, x, y, z0, z1):
    """First crossing into the solid walking down from (x, y, z0) to z1: the upper surface."""
    zs = np.arange(z0, z1, -f.h * 0.5)
    v = f.sample(np.stack([np.full_like(zs, x), np.full_like(zs, y), zs], 1))
    idx = np.nonzero((v[:-1] >= 0) & (v[1:] < 0))[0]
    if len(idx) == 0:
        return None
    i = idx[0]
    return np.array([x, y, zs[i] + (zs[i + 1] - zs[i]) * v[i] / (v[i] - v[i + 1])])


def _top(f, q, H):
    return top_point(f, q[0], q[1], H + 14.0, H - 0.5)


def _chain(f, P, r, op="sub", k=0.03):
    P = [p for p in P if p is not None]
    for a, b in zip(P[:-1], P[1:]):
        (f.sub if op == "sub" else f.add)(Cone(a, b, r), k=k)


def build(seed=19):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.11, 0.12))
    rh = config.r_haft
    rf = config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL])
    tang = np.gradient(pts, axis=0)
    ops = []
    step = 2
    for i in range(0, len(pts), step):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ln = np.linalg.norm(tang[i]) * step * 0.9 + 0.3
        ops.append(("add", Ellipsoid(pts[i] - np.array([0, 0, 0.25 * hh]), (w, ln, hh), Rm), 0.6))
    # ---- legs: splayed, sprawling
    feet = []
    legs = []
    for ui, front in ((0.30, True), (0.56, False)):
        i = int(ui * (len(pts) - 1))
        Rm = frame_at(tang[i])
        side_x, fwd = Rm[:, 0], Rm[:, 1]  # fwd points toward the tail (spline runs snout -> tail)
        for sx in (-1, 1):
            hip = pts[i] + side_x * sx * profile(ui)[0] * 0.75
            # detail pass 2: the elbows and knees drop lower, the limb angling down from the body wall
            knee = hip + side_x * sx * 3.3 + np.array([0, 0, -1.7]) + fwd * (-0.8 if front else 0.9)
            ankle = knee + side_x * sx * 1.2 + np.array([0, 0, -(knee[2] - H - 0.8)]) + fwd * (-1.4 if front else 0.6)
            r0 = 1.55 if front else 2.05
            ops.append(("add", Cone(hip, knee, r0, r0 * 0.7), 0.6))
            ops.append(("add", Cone(knee, ankle, r0 * 0.7, r0 * 0.5), 0.4))
            ops.append(("add", Sphere(knee, r0 * 0.75), 0.4))
            # muscle: a heavy shoulder/thigh mass at the body wall and a swelling forearm/shank
            ops.append(("add", Ellipsoid(hip + side_x * sx * 0.8 + np.array([0, 0, 0.1]), (r0 * 1.3, r0 * 1.7, r0 * 1.05)), 0.8))
            # a loose skin fold wrapped round the limb where it leaves the body wall
            ops.append(("add", Ellipsoid(hip + side_x * sx * (profile(ui)[0] * 0.3 + r0 * 0.9) + np.array([0, 0, -0.2]),
                                         (config.fdm_pick(0.45, 0.6), r0 * 1.5, r0 * 0.95), Rm), 0.35))
            ops.append(("add", Ellipsoid(0.55 * knee + 0.45 * ankle + np.array([0, 0, 0.1]), (r0 * 0.62, r0 * 0.62, r0 * 0.9)), 0.4))
            legs.append((knee, ankle, sx, front, side_x, fwd))
            feet.append(ankle)
    f = field_from_ops(ops, h, pad=2.0)
    # ---- skin: fine pebbly noise
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.8
    n1 = Noise3(0.55, seed)
    f.d[band] = (f.d[band] + config.fdm_pick(0.06, 0.1) * np.broadcast_to(n1(X, Y, Z), f.d.shape)[band]).astype(np.float32)
    # ---- feet: flat webbed foot, clawed toes splayed
    for knee, ankle, sx, front, side_x, fwd in legs:
        nt = 5 if front else 4
        sole = np.array([ankle[0], ankle[1], H + 0.45])
        f.add(Ellipsoid(sole, (1.4, 1.4, 0.55)), k=0.4)
        base_dir = _n(side_x * sx * 0.6 - fwd * (0.8 if front else 0.4))
        for k in range(nt):
            a = math.radians(-50 + 100 * k / (nt - 1))
            d = _n(np.array([base_dir[0] * math.cos(a) - base_dir[1] * math.sin(a), base_dir[0] * math.sin(a) + base_dir[1] * math.cos(a), 0]))
            tl = 2.0 + 0.5 * math.sin(math.pi * k / (nt - 1))
            t1 = sole + d * tl + np.array([0, 0, -0.1])
            f.add(Cone(sole, t1, rh(0.45), rh(0.32)), k=0.2)
            f.add(Cone(t1, t1 + d * 0.7 + np.array([0, 0, -0.15]), rh(0.3), rf(0.15)), k=0.05)  # claw
        if not config.FDM:  # webbing between the toes
            f.add(Ellipsoid(sole + base_dir * 1.1, (1.6, 1.6, 0.3)), k=0.2)
    # ---- detail pass 2: the jaws gape. Everything above the lip plane in front of the hinge at the
    # back of the skull is turned up about a crosswise axis through it (the field is resampled at the
    # rotated points), so the skull and upper jaw lift as a crocodile's do and both jaws keep their
    # full depth. U() carries a point on the upper jaw to where it now sits.
    ig = int(0.2 * (len(pts) - 1))
    Rg = frame_at(tang[ig])
    gx, gfw, gz = Rg[:, 0], -Rg[:, 1], Rg[:, 2]  # crosswise, toward the snout, up
    pg = pts[ig] - np.array([0, 0, 0.25 * profile(u[ig])[1]]) - gz * 0.08 * profile(u[ig])[1]
    gape = math.radians(config.fdm_pick(GAPE, GAPE))
    ca, sa = math.cos(gape), math.sin(gape)

    def U(p):
        q = np.asarray(p, float) - pg
        lf, lz = q @ gfw, q @ gz
        return pg + gx * (q @ gx) + gfw * (lf * ca - lz * sa) + gz * (lf * sa + lz * ca)

    i0, i1 = f._window(pg - 16.0, pg + 16.0)
    sl = tuple(slice(a, b) for a, b in zip(i0, i1))
    Xw, Yw, Zw = np.broadcast_arrays(*f.grid(i0, i1))
    Q = np.stack([Xw - pg[0], Yw - pg[1], Zw - pg[2]], -1)
    lf, lz = Q @ gfw, Q @ gz
    d0 = f.d[sl].copy()
    lower = np.where(lf > 0, np.maximum(d0, lz), d0)
    sf, sz = lf * ca + lz * sa, -lf * sa + lz * ca  # the point before it was turned up
    src = pg + sf[..., None] * gfw + sz[..., None] * gz + (Q @ gx)[..., None] * gx
    du = f.sample(src.reshape(-1, 3)).reshape(sf.shape)
    upper = np.maximum(np.maximum(du, -sz), -sf)
    f.d[sl] = np.minimum(lower, upper).astype(np.float32)
    # the fleshy gape corner closing the angle at the hinge
    wg = profile(u[ig])[0]
    f.add(Ellipsoid(pg + gfw * 0.9 + gz * 0.2, (wg * 0.75, 1.4, 0.75), Rg), k=0.5)
    # a deeper lower jaw (it was the thin bottom slice of the snout): its chin rests on the mud
    for i in range(0, ig - 2, 2):
        w, hh = profile(u[i])
        c = pts[i] - np.array([0, 0, 0.25 * hh])
        c = c + gz * float((pg - c) @ gz)
        f.add(Ellipsoid(c - gz * 0.95, (w * 0.9, 1.0, 0.95), frame_at(tang[i])), k=0.4)
    # the floor of the mouth: a shallow trough between the lower jaw's edges, and a tongue pad in it
    for i in range(6, ig - 4, 3):
        w, hh = profile(u[i])
        c = pts[i] - np.array([0, 0, 0.25 * hh])
        c = c + gz * float((pg - c) @ gz)
        f.sub(Ellipsoid(c + gz * 0.3, (w * 0.5, 1.2, 0.4), frame_at(tang[i])), k=0.15)
    it = int(0.13 * (len(pts) - 1))
    ct = pts[it] - np.array([0, 0, 0.25 * profile(u[it])[1]])
    ct = ct + gz * float((pg - ct) @ gz)
    f.add(Ellipsoid(ct - gz * 0.05, (profile(u[it])[0] * 0.45, 2.6, 0.35), frame_at(tang[it])), k=0.2)
    # ---- head details: eyes, nostrils, jawline and teeth
    ih = int(0.15 * (len(pts) - 1))
    Rh = frame_at(tang[ih])
    hx, hy = Rh[:, 0], Rh[:, 1]
    for sx in (-1, 1):
        eb = U(pts[ih] + hx * sx * 1.4 + np.array([0, 0, 1.45]))
        f.add(Sphere(eb, 0.95), k=0.3)  # raised orbit
        top = eb + gz * 0.6 - hy * 0.25
        f.add(Sphere(top, 0.55), k=0.1)  # eye
        f.sub(Ellipsoid(top + gz * 0.5, (config.fdm_pick(0.12, 0.2), 0.45, 0.12), Rh), k=0.02)  # slit pupil
    nt_ = U(pts[4] + np.array([0, 0, 0.75]))
    f.add(Ellipsoid(nt_, (1.0, 0.9, 0.5), Rh), k=0.3)  # nostril dome
    for sx in (-1, 1):
        f.sub(Sphere(nt_ + hx * sx * 0.35 + gz * 0.45, 0.22), k=0.03)
    # teeth along both jaw edges, now bared: conical, the upper row hanging from the lifted jaw, the
    # lower row standing up from the lower jaw, staggered so they would interlock
    gdn = U(pg - gz) - U(pg)
    for i in range(3, ig - 3, 2):
        if i % 4 == 1 and i % 8 != 1:
            continue  # spaced teeth: a gap after each upper tooth
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        c = pts[i] - np.array([0, 0, 0.25 * hh])
        c = c + gz * float((pg - c) @ gz)  # on the lip plane
        for sx in (-1, 1):
            e = c + Rm[:, 0] * sx * max(w * 0.8 - 0.25, 0.5)
            L = 0.4 + 0.25 * min(1.0, i / (ig * 0.6))
            if i % 4 == 3:
                tq = U(e) - gdn * 0.15
                f.add(Cone(tq, tq + gdn * L, rf(0.3), rf(0.1)), k=0.05)
            else:
                tq = e - gz * 0.15
                f.add(Cone(tq, tq + gz * L, rf(0.3), rf(0.1)), k=0.05)
    # ---- head: bony preorbital ridges, the enlarged fourth lower tooth, sensory pits on the jaws
    for sx in (-1, 1):
        rp = [_top(f, pts[ih] + hx * sx * (0.9 + 0.15 * t) - hy * (1.2 + 4.2 * t), H) for t in np.linspace(0, 1, 7)]
        rp = [q - np.array([0, 0, 0.12]) if q is not None else None for q in rp]
        _chain(f, rp, config.fdm_pick(0.32, 0.5), op="add", k=0.25)
        i4 = int(0.045 * (len(pts) - 1))
        w4, h4 = profile(u[i4])
        Rm4 = frame_at(tang[i4])
        tb = pts[i4] + Rm4[:, 0] * sx * (w4 + 0.05) + np.array([0, 0, -0.4 * h4])
        f.add(Cone(tb, tb + np.array([0, 0, 1.15]) + Rm4[:, 0] * sx * 0.15, rf(0.34), rf(0.1)), k=0.05)
        if not config.FDM:
            for i in range(6, int(0.14 * (len(pts) - 1)), 3):
                w, hh = profile(u[i])
                Rm = frame_at(tang[i])
                # one row, on the lifted upper jaw and kept off its lower edge (pits there left thin lips)
                f.sub(Sphere(U(pts[i] + Rm[:, 0] * sx * (w + 0.3) + np.array([0, 0, 0.3 * hh + 0.07 * (i % 2)])), 0.4), k=0.02)
    # ---- osteoderms: a nuchal cluster on the neck, then a shield of keeled, squared scutes in
    # transverse rows over the back, separated by grooves; two rows of upright crest scales down the
    # tail merging into a single crest
    sarc = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    at = lambda sv: int(np.argmin(np.abs(sarc - sv)))  # noqa: E731
    sh = config.fdm_pick(0.42, 0.5)
    kr = config.fdm_pick(0.3, 0.5)
    for sv, xs, big in ((11.2, (-0.75, 0.75), 0.55), (12.8, (-1.25, 1.25), 0.85), (14.4, (-1.15, 1.15), 0.8)):
        i = at(sv)
        Rm = frame_at(tang[i])
        for x in xs:
            q = _top(f, pts[i] + Rm[:, 0] * x, H)
            if q is not None:
                f.add(Ellipsoid(q + np.array([0, 0, 0.05]), (big * 0.85, big, big * 0.75), Rm), k=0.2)
                f.add(Ellipsoid(q + np.array([0, 0, big * 0.6]), (kr, big * 0.85, kr), Rm), k=0.15)
    rows = np.arange(17.0, 36.2, config.fdm_pick(1.55, 1.9))
    grid = []
    for sv in rows:
        i = at(sv)
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        nc = 6 if w > 4.3 else 4
        xs = np.linspace(-w * 0.62, w * 0.62, nc)
        dx = xs[1] - xs[0]
        cells = []
        for x in xs:
            q = _top(f, pts[i] + Rm[:, 0] * x, H)
            if q is not None:
                f.add(Ellipsoid(q - np.array([0, 0, 0.05]), (dx * 0.62, config.fdm_pick(0.95, 1.15), sh), Rm), k=0.12)
            cells.append(q)
        grid.append((i, Rm, xs, dx, cells))
    for (i, Rm, xs, dx, cells), sv in zip(grid, rows):  # grooves between the rows and the columns
        j = at(sv + config.fdm_pick(0.78, 0.95))
        Rj = frame_at(tang[j])
        wj = profile(u[j])[0]
        gr = config.fdm_pick(0.3, 0.4)
        _chain(f, [_top(f, pts[j] + Rj[:, 0] * x, H) for x in np.linspace(-wj * 0.95, wj * 0.95, 13)], gr)
        for xb in ((xs[:-1] + xs[1:]) / 2 if not config.FDM else ()):  # FDM: rows only, the tiles stay broad
            _chain(f, [_top(f, pts[at(sv + d)] + frame_at(tang[at(sv + d)])[:, 0] * xb, H) for d in (-0.8, 0.0, 0.8)], gr)
    for i, Rm, xs, dx, cells in grid:  # a keel down the middle of each scute
        for q in cells:
            if q is not None:
                f.add(Ellipsoid(q + np.array([0, 0, sh * 0.75]), (kr, 0.6, kr), Rm), k=0.12)
    # ---- flanks: a lateral fold above rectangular belly-scale panels
    for sx in (-1, 1):
        fold, prev = [], None
        for sv in np.arange(15.0, 36.0, 0.9):
            i = at(sv)
            w, hh = profile(u[i])
            Rm = frame_at(tang[i])
            fold.append(pts[i] + Rm[:, 0] * sx * (w * 0.9) + np.array([0, 0, -0.3 * hh]))
        _chain(f, fold, config.fdm_pick(0.3, 0.45), op="add", k=0.3)
        if config.FDM:  # FDM: the fold alone; the panel grooves leave slivers under the 1.0 mm minimum
            continue
        for sv in rows:
            i = at(sv + 0.78)
            w, hh = profile(u[i])
            Rm = frame_at(tang[i])
            # a shallow score between belly panels (it cut under the lateral fold and left a thin flap)
            a = pts[i] + Rm[:, 0] * sx * (w * 1.02) + np.array([0, 0, -0.62 * hh])
            b = pts[i] + Rm[:, 0] * sx * (w * 0.9) + np.array([0, 0, -1.0 * hh])
            f.sub(Cone(a, b, config.fdm_pick(0.3, 0.5)), k=0.03)
        _chain(f, [pts[at(sv)] + frame_at(tang[at(sv)])[:, 0] * sx * (profile(u[at(sv)])[0] * 0.9) + np.array([0, 0, -0.82 * profile(u[at(sv)])[1]])
                   for sv in np.arange(17.0, 35.0, 1.0)], config.fdm_pick(0.3, 0.5))
    # ---- tail: two rows of upright crest scales that merge into one
    th = config.fdm_pick(0.3, 0.5)
    for sv in np.arange(36.4, sarc[-1] - 1.0, 1.15):
        i = at(sv)
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ht = 2.3 * (1.12 - u[i]) + 0.55
        xs = (-w * 0.5, w * 0.5) if u[i] < 0.8 else (0.0,)
        for x in xs:
            q = _top(f, pts[i] + Rm[:, 0] * x, H)
            if q is None:
                continue
            # an upright, laterally flat crest scale: a broad keel plate rising to a blunt, back-raked point
            f.add(Ellipsoid(q + np.array([0, 0, ht * 0.3]), (th, 0.6, ht * 0.45), Rm), k=0.15)
            f.add(Cone(q + np.array([0, 0, ht * 0.35]), q + np.array([0, 0, ht * 0.95]) + Rm[:, 1] * 0.25,
                       config.fdm_pick(0.46, 0.55), 0.42 if not config.FDM else 0.5), k=0.12)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global BODY_TOP
    BODY_TOP = float(m_body.bounding_box()[5] - H)
    # ---- riverbank: pool, reeds, broken spear, pebbles
    T = H + 0.1
    gops = []
    rng = np.random.default_rng(seed)
    for (x, y, n) in ((14.0, 4.0, 6), (10.6, 17.0, 4)):
        gops.append(("add", Ellipsoid((x, y, T), (2.0, 1.8, 0.6)), 0.3))  # a muddy tussock at the root
        for k in range(n):
            a = 2 * math.pi * k / n + rng.uniform(-0.3, 0.3)
            b = np.array([x + 0.7 * math.cos(a), y + 0.7 * math.sin(a), T])
            ht = rng.uniform(5.0, 10.0)
            lean = np.array([math.cos(a), math.sin(a), 0.0])
            mid = b + lean * 0.4 + np.array([0, 0, ht * 0.55])
            top = b + lean * 1.3 + np.array([0, 0, ht])
            gops.append(("add", Cone(b, mid, rh(0.55), rh(0.45)), 0.1))
            gops.append(("add", Cone(mid, top, rh(0.45), rh(0.36)), 0.05))
            if k % 2 == 0:  # a cattail head with its spike
                gops.append(("add", Ellipsoid(top + lean * 0.12 + np.array([0, 0, 1.0]), (0.75, 0.75, 1.35)), 0.1))
                gops.append(("add", Cone(top + np.array([0, 0, 2.2]), top + np.array([0, 0, 3.2]), rh(0.4), rh(0.3)), 0.05))
    sp0, sp1 = np.array([-18.0, -3.5, T + 0.45]), np.array([-12.6, -10.2, T + 0.45])
    gops.append(("add", Cone(sp0, sp1, rh(0.45)), 0.05))  # broken shaft
    sd = _n(sp1 - sp0)
    sw = np.array([-sd[1], sd[0], 0.0])
    gops.append(("add", Cone(sp1 - sd * 0.6, sp1 + sd * 0.2, 0.62, 0.55), 0.05))  # socket
    for t in (-0.45, -0.15):
        gops.append(("add", Cone(sp1 + sd * t + sw * 0.6, sp1 + sd * t - sw * 0.6, 0.36 if not config.FDM else 0.45), 0.03))  # binding
    blade = Ellipsoid(sp1 + sd * 1.8, (1.1, 1.9, config.fdm_pick(0.38, 0.5)), np.stack([sw, sd, (0, 0, 1.0)], 1))
    gops.append(("add", blade, 0.08))  # leaf-shaped blade
    gops.append(("add", Cone(sp1 + sd * 0.3, sp1 + sd * 3.4, config.fdm_pick(0.42, 0.55), rf(0.3)), 0.06))  # midrib
    for t in (-2.2, -0.9):  # the splintered break at the shaft's far end
        gops.append(("add", Cone(sp0, sp0 + sd * t * 0.5 + sw * 0.25 * t, rh(0.3), rf(0.3)), 0.03))
    for (x, y, r) in [(18.0, -6.0, 0.9), (-16.0, -2.0, 0.7), (3.0, 20.0, 0.8), (-20.0, -10.0, 0.6)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.1), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    # still pool the snout slides into: cut into the bank, a smooth water surface below the mud
    sn = pts[0]
    pc, pa, pb, prot = np.array([sn[0] + 1.5, sn[1] + 1.2]), 8.5, 4.6, 12.0
    clip = Manifold.cylinder(10.0, R_top - 1.2, R_top - 1.2, 128).translate((0, 0, H - 0.9))
    basin = (Manifold.cylinder(10.0, 1.0, 1.0, 128).scale((pa, pb, 1.0)).rotate((0, 0, prot))
             .translate((pc[0], pc[1], H - 0.9)) ^ clip)
    water = (Manifold.cylinder(0.6, 1.0, 1.0, 128).scale((pa, pb, 1.0)).rotate((0, 0, prot))
             .translate((pc[0], pc[1], H - 0.9)) ^ clip)  # surface 0.3 mm below the base top
    base = (base - basin) + water
    cr, sr = math.cos(math.radians(prot)), math.sin(math.radians(prot))
    def in_pool(x, y):
        dx, dy = x - pc[0], y - pc[1]
        lx, ly = dx * cr + dy * sr, -dx * sr + dy * cr
        return (lx / pa) ** 2 + (ly / pb) ** 2 < 0.8 and math.hypot(x, y) < R_top - 1.6
    rops = []
    rr = config.fdm_pick(0.16, 0.3)
    for k, rad in enumerate((1.9, 3.1, 4.3, 5.5)):
        ring = [np.array([sn[0] + rad * math.cos(a), sn[1] + rad * math.sin(a), H - 0.3]) for a in np.linspace(0, 2 * math.pi, 64)]
        for a, b in zip(ring[:-1], ring[1:]):
            if in_pool(a[0], a[1]) and in_pool(b[0], b[1]):
                rops.append(("add", Cone(a, b, rr * (1.0 - 0.12 * k)), 0.05))
    if rops:
        rf_ = field_from_ops(rops, config.vox(0.07), pad=0.4)
        base = base + rf_.to_manifold()
    # drag marks: the tail's furrow trailing back through the mud, and footprints behind the feet
    cops = []
    path = [(-9.6, 16.0), (-8.6, 18.4), (-6.8, 20.4), (-4.6, 21.8)]
    for (x0, y0), (x1, y1) in zip(path[:-1], path[1:]):
        for t in np.linspace(0, 1, 6, endpoint=False):
            x, y = x0 + (x1 - x0) * t, y0 + (y1 - y0) * t
            yaw = math.degrees(math.atan2(y1 - y0, x1 - x0))
            cops.append(("add", Ellipsoid((x, y, H + 0.32), (0.9, 0.75, 0.42), rot_matrix(0, 0, yaw)), 0.3))
    for knee, ankle, sx, front, side_x, fwd in legs:
        nt = 5 if front else 4
        for step in (6.0, 12.0):
            c0 = np.array([ankle[0] + 0.8 * sx * side_x[0], ankle[1] + step, H + 0.3])
            if math.hypot(c0[0], c0[1]) > R_top - 3.0:
                continue
            cops.append(("add", Ellipsoid(c0, (0.9, 1.0, 0.36)), 0.2))
            bd = _n(np.array([side_x[0] * sx * 0.4, -1.0, 0]))
            for k in range(nt):
                a = math.radians(-45 + 90 * k / (nt - 1))
                d = np.array([bd[0] * math.cos(a) - bd[1] * math.sin(a), bd[0] * math.sin(a) + bd[1] * math.cos(a), 0])
                cops.append(("add", Cone(c0 + d * 0.8, c0 + d * 2.0, 0.32, 0.22), 0.1))
    cf = field_from_ops(cops, config.vox(0.08), pad=0.4)
    base = base - cf.to_manifold()
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the back above the base top (reeds excluded)."""
    return BODY_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/crocodile.py",
#  "items": [
#   {"id": "detail:crocodile", "name": "Crocodile", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 10.0, "preview": "dnd-minis/previews/detail/crocodile.jpg", "hp": 19, "armor_class": 12, "challenge": 0.5, "stat_block": "Crocodile (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["swamp", "urban", "water"],
#     "features": ["scutes", "slit pupils", "sprawling legs", "tail crest", "teeth"],
#     "gear": ["spear"],
#     "pose": ["crawling"],
#     "race": ["crocodile"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///
