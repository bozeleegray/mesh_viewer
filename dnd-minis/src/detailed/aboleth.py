"""Aboleth, Large, 50 mm base: an ancient, eel-bodied aberration heaving itself up out of a flooded ruin,
its blunt head reared high with a vertical row of three great eyes, four long tentacles lashing
forward and coiling on the stones, a ridged dorsal fin down its back and a finned tail curling through
the water behind it, slime streaming off it.

Body: a single tapering spine curve (cubic) laid as overlapping cones, thick at the reared head and
shoulders, pinched at the neck, tapering to the tail; lateral line grooves down both flanks and
transverse belly plates. Head: blunt, wide and fish-like, with a flat front, heavy brow ridges and a gill
collar fold at the neck; the three eyes in sockets with heavy lids stacked up the front of the head, a
wide, drooping mouth fringed with uneven, curling tendrils, gill slits behind. Fins (`_fin`): rays with
a membrane of even thickness between them that stops short of the tips, so the edges are scalloped:
two pectoral fans, a dorsal fin of spined rays down the back, and a forked tail fluke. Tentacles: four
tapering tubes from behind the head, two planted on the floor for support, two raised and curling
differently, ending in flattened sucker paddles, each with sucker bumps along the underside. Slime:
drips under the jaw. Skin: low, smooth noise with furrows.

Base (flagstone): a flooded ruin: a pooled water surface with ripples spreading from the body and rings
round the planted tentacles, broken column drums cushioned with moss, rubble, and slime trails leading
away from the pool.

Engraved HP 135 (SRD 5.1 Aboleth).

Conventions: millimetres, Z up, the aboleth faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops
from detailed.bone_devil import _cubic, _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops

META = {"name": "Aboleth", "diam": 50.0, "size": "L", "height": 50.0, "color": (96, 120, 110)}
TAGS = {"category": "monster", "race": "aboleth", "creature_type": "aberration", "role": "mastermind",
        "weapons": ["tentacles", "tail"], "gear": [], "armor": "none",
        "features": ["three eyes", "tentacles", "eel body", "fins", "slime", "gills"], "pose": "reared from a pool, tentacles lashing"}
HEAD_TOP = None


def _path(c, n):
    return [_cubic(c, t) for t in np.linspace(0, 1, n)]


def _tentacle(f, pts, r0, r1, down, rf):
    n = len(pts) - 1
    for i in range(n):
        ra, rb = r0 + (r1 - r0) * i / n, r0 + (r1 - r0) * (i + 1) / n
        f.add(Cone(pts[i], pts[i + 1], max(ra, rf(0.34)), max(rb, rf(0.34))), k=0.25 if i else 0.8)
    for i in range(2, n - 1, 2):  # sucker bumps on the underside
        tg = _n(pts[i + 1] - pts[i - 1])
        d = _n(down - tg * (down @ tg))
        r = r0 + (r1 - r0) * i / n
        if r > 0.45:
            f.add(Sphere(pts[i] + d * r * 0.85, r * 0.38), k=0.08)


def _fin(f, base, dirs, lens, nrm, rf, t=None, ray_r=0.38):
    """Ray-finned fin: rays fanning from `base` along `dirs`, a membrane of even thickness between each
    pair that stops short of the ray tips, so the edge is scalloped between them."""
    t = config.fdm_pick(0.33, 0.52) if t is None else t
    nrm = _n(nrm)
    for d, L in zip(dirs, lens):
        f.add(Cone(base, base + d * L, rf(ray_r), rf(0.3)), k=0.1)
    for (d0, L0), (d1, L1) in zip(zip(dirs, lens), zip(dirs[1:], lens[1:])):
        dm = _n(d0 + d1)
        Lm = min(L0, L1) * 0.95
        gap = math.acos(float(np.clip(d0 @ d1, -1, 1)))
        x = _n(np.cross(nrm, dm))
        M = np.stack([x, nrm, dm], 1)
        for a0, a1 in ((0.0, 0.5), (0.4, 0.78), (0.7, 0.97)):  # inner and outer panel, the outer one wider
            w = max(Lm * a1 * math.tan(gap / 2) * 1.05, 0.5)
            f.add(Box(base + dm * Lm * (a0 + a1) / 2, (w, t, Lm * (a1 - a0) / 2 + 0.1), t * 0.95, M), k=0.08)


def build(seed=1135):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    # spine: reared head at the front, body arcing down into the pool, tail curling round behind
    spine = _path([np.array([0.0, -7.0, Z(25.0)]), np.array([0.0, -2.0, Z(10.0)]), np.array([2.0, 12.0, Z(-1.0)]),
                   np.array([14.0, 12.0, Z(1.5)])], 40)
    tail = _path([spine[-1], np.array([19.0, 11.5, Z(2.5)]), np.array([20.0, 2.0, Z(3.5)]), np.array([16.0, -4.0, Z(4.5)])], 18)
    body = spine + tail[1:]
    nb = len(body)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(44.0)), h)

    def rad(i):
        u = i / (nb - 1)
        neck = 1.0 - 0.16 * math.exp(-((i - 6.5) / 2.5) ** 2)  # a pinched neck behind the head
        return (5.6 * (1 - u) ** 0.8 + 0.9 * u) * neck
    for i in range(nb - 1):
        a, b = body[i], body[i + 1]
        f.add(Cone(a, b, rad(i), rad(i + 1)), k=0.6)
    hc = body[0]
    hd = _n(body[0] - body[3])  # head axis (up and forward)
    fwd = _n(np.array([0, -1.0, 0.25]))
    up = _n(np.cross(np.cross(hd, fwd), fwd) * -1) if False else _n(hd - fwd * (hd @ fwd))
    side = _n(np.cross(fwd, up))
    Fh = np.stack([side, -fwd, up], 1)  # head frame: x side, -y forward... local -Y is forward
    P = lambda q: hc + Fh @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), r, Fh)  # noqa: E731
    f.add(E((0, -1.2, 1.2), (6.0, 5.8, 5.0)), k=1.0)  # blunt wide head
    f.add(E((0, -3.9, 0.6), (5.4, 2.3, 4.6)), k=0.9)  # flat, blunt fish-like front
    f.add(E((0, -4.2, -1.4), (4.9, 2.6, 3.0)), k=1.0)  # snout and drooping lip
    for sx in (-1, 1):
        f.add(E((sx * 4.2, -2.6, 2.9), (1.6, 2.6, 1.1)), k=0.8)  # heavy brow ridge over each side
    tg6 = _n(body[7] - body[5])
    f.add(Torus(body[6] + tg6 * 0.3, tg6, rad(6) * 0.92, 0.75), k=0.5)  # gill collar: the head/neck fold
    # three great eyes stacked up the front of the head
    for j, (z, r) in enumerate(((3.6, 1.5), (0.6, 1.75), (-2.0, 1.35))):
        ec = P((0, -5.5 + 0.2 * j, z))
        f.sub(Sphere(ec, r * 1.15), k=0.3)
        f.add(Sphere(ec + Fh @ np.array([0, 0.25, 0]), r), k=0.1)
        f.add(Ellipsoid(ec + Fh @ np.array([0, -0.2, r * 0.95]), (r * 1.4, 0.7, 0.45), Fh), k=0.3)  # heavy lid
        f.sub(Sphere(ec + Fh @ np.array([0, -r * 0.92, 0]), 0.35), k=0.05)  # pupil
    # wide drooping mouth with tendrils, gill slits
    f.sub(E((0, -5.8, -3.9), (3.4, 1.4, 0.55)), k=0.3)
    nt = config.fdm_pick(9, 7)
    for j in range(nt):  # mouth tendrils: uneven lengths, curling
        x = -3.0 + 6.0 * j / (nt - 1)
        a = P((x, -5.6 + 0.12 * abs(x), -4.4))
        L = rng.uniform(1.6, 4.6)
        sgn = 1 if x >= 0 else -1
        b1 = a + np.array([0, 0, -L * 0.55]) + Fh @ np.array([sgn * 0.3 * L * 0.2, -0.2, 0])
        b2 = a + np.array([0, 0, -L]) + Fh @ np.array([sgn * rng.uniform(0.3, 0.9), rng.uniform(-0.9, 0.4), 0])
        f.apply_ops(bezier_tube_ops(a, b1, b2, config.fdm_pick(0.52, 0.65), config.fdm_pick(0.37, 0.55), n=7, k=0.12))
        hk = b2 + Fh @ np.array([sgn * 0.55, -0.35, 0.55]) * min(1.0, L / 3.0)
        f.add(Cone(b2, hk, config.fdm_pick(0.37, 0.55), config.fdm_pick(0.33, 0.52)), k=0.06)  # the curled tip
    for sx in (-1, 1):
        for j in range(4):
            q = P((sx * 4.4, 1.0 + 1.2 * j, -0.5 - 0.2 * j))
            f.sub(Ellipsoid(q, (0.35, 0.35, 1.8), Fh), k=config.fdm_pick(0.15, 0.35))
    # ---- four tentacles from behind the head
    root = lambda sx, dz: P((sx * 4.6, 2.4, dz))  # noqa: E731
    for sx in (-1, 1):
        # planted on the floor ahead, for support
        a = root(sx, -2.6)
        pts = _path([a, a + np.array([sx * 6.0, -4.0, -4.0]), np.array([sx * 11.0, -14.0, Z(1.2)]), np.array([sx * 6.5, -19.0, Z(1.0)])], 22)
        _tentacle(f, pts, 1.7, 0.55, np.array([0, 0, -1.0]), rf)
        # raised and curling, each differently, the tips flattened into sucker paddles
        a = root(sx, 1.8)
        if sx < 0:
            pts = _path([a, a + np.array([sx * 8.0, -1.0, 3.0]), np.array([sx * 16.0, -11.0, Z(26.0)]), np.array([sx * 12.5, -15.5, Z(20.0)])], 22)
            pts += _path([pts[-1], np.array([sx * 11.0, -17.5, Z(17.0)]), np.array([sx * 13.5, -19.0, Z(16.0)]), np.array([sx * 14.5, -17.0, Z(18.5)])], 9)[1:]
        else:
            pts = _path([a, a + np.array([sx * 7.0, -2.0, 1.0]), np.array([sx * 17.5, -10.0, Z(19.0)]), np.array([sx * 13.0, -17.0, Z(13.0)])], 22)
            pts += _path([pts[-1], np.array([sx * 10.5, -19.5, Z(10.5)]), np.array([sx * 8.0, -17.5, Z(10.0)]), np.array([sx * 8.6, -15.5, Z(12.0)])], 9)[1:]
        _tentacle(f, pts, 1.7, 0.45, np.array([0, 0.3, -1.0]), rf)
        tg_e = _n(pts[-1] - pts[-3])
        pd = _n(np.cross(tg_e, np.array([sx * 1.0, 0, 0])))
        paddle_c = pts[-3] + tg_e * 0.2
        tpd = config.fdm_pick(0.45, 0.6)
        f.add(Box(paddle_c, (1.15, tpd, 1.7), tpd * 0.95, np.stack([_n(np.cross(pd, tg_e)), pd, tg_e], 1)), k=0.3)  # flattened tip
        for j in range(3):
            f.add(Sphere(paddle_c + tg_e * (j - 1) * 0.9 + pd * 0.45, rf(0.32)), k=0.05)  # suckers on its face
    # ---- skin: low noise with furrows
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.7
    n1, n2 = Noise3(3.0, seed), Noise3(0.9, seed + 1)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.22 * n1(Xb, Yb, Zb) + 0.05 * np.abs(n2(Xb, Yb, Zb))).astype(np.float32)
    # ---- lateral line grooves down both flanks, belly plates (transverse folds) underneath
    for i in range(8, nb - 4):
        tg = _n(body[min(i + 1, nb - 1)] - body[i - 1])
        nrm = _n(np.cross(tg, (0, 0, 1)))
        upn = np.cross(nrm, tg)
        if upn[2] < 0:
            upn = -upn
        if i % 2 == 0 and i < nb - 6:
            for sg in (-1, 1):
                q0 = body[i] + (nrm * sg * 0.95 + upn * 0.2) * rad(i)
                q1 = body[i + 2] + (nrm * sg * 0.95 + upn * 0.2) * rad(i + 2)
                f.sub(Cone(q0 + nrm * sg * 0.12, q1 + nrm * sg * 0.12, config.fdm_pick(0.32, 0.45), config.fdm_pick(0.32, 0.45)), k=0.2)
        if i % 2 == 0 and i < 17:
            f.add(Ellipsoid(body[i] - upn * rad(i) * 0.86, (rad(i) * 0.72, 0.55, 0.4), np.stack([nrm, upn, tg], 1)), k=0.3)
    # ---- dorsal fin: spined rays down the back with a scalloped membrane between them
    t_m = config.fdm_pick(0.33, 0.52)
    rays = []
    for i in range(8, 45, 3):
        b = body[i]
        tg = _n(body[i + 1] - body[i - 1])
        nrm = _n(np.cross(tg, (0, 0, 1)))
        upn = np.cross(nrm, tg)
        if upn[2] < 0:
            upn = -upn
        hgt = 4.0 * math.sin(math.pi * (i - 6) / 40) + 0.9
        d = _n(upn - tg * 0.45)
        r0 = b + upn * (rad(i) - 0.4)
        rays.append((r0, d, hgt, nrm))
        f.add(Cone(r0, r0 + d * hgt, rf(0.42), rf(0.3)), k=0.15)
    for (a0, d0, h0, n0), (a1, d1, h1, n1) in zip(rays, rays[1:]):
        hm = min(h0, h1) * 0.92
        c = (a0 + a1) / 2 + _n(d0 + d1) * hm * 0.5
        x = _n(a1 - a0)
        zz = _n(d0 + d1)
        zz = _n(zz - x * (zz @ x))
        f.add(Box(c, (np.linalg.norm(a1 - a0) * 0.5 + 0.15, t_m, hm * 0.5 + 0.3), t_m * 0.95, np.stack([x, np.cross(zz, x), zz], 1)), k=0.15)
    # ---- pectoral fins: rayed fans with scalloped edges
    b = body[10]
    tg = _n(body[11] - body[9])
    for sx in (-1, 1):
        sd = np.array([sx * 1.0, 0, 0])
        bb = b + sd * rad(10) * 0.85 + np.array([0, 0, -1.0])
        bk = _n(tg - sd * (tg @ sd))
        dirs = [_n(sd * math.cos(a) + bk * math.sin(a) + np.array([0, 0, -0.25])) for a in np.radians(np.linspace(-5, 75, 6))]
        _fin(f, bb, dirs, [5.4, 5.8, 5.6, 5.0, 4.4, 3.6], np.cross(dirs[0], dirs[-1]), rf)
    # ---- forked, rayed tail fluke
    te, td = tail[-1], _n(tail[-1] - tail[-3])
    sd_ = _n(np.cross(td, (0, 0, 1)))
    upf = np.cross(sd_, td)
    if upf[2] < 0:
        upf = -upf
    for lobe, angs, lens in ((1, (8, 22, 36, 48), (3.0, 4.2, 5.2, 5.6)), (-1, (8, 20, 32), (2.6, 3.4, 3.8))):
        dirs = [_n(td * math.cos(math.radians(a)) + upf * lobe * math.sin(math.radians(a))) for a in angs]
        _fin(f, te - td * 0.6, dirs, lens, sd_, rf)
    # ---- slime drips under the jaw and the raised tentacles
    for _ in range(10):
        o = P((rng.uniform(-3.5, 3.5), rng.uniform(-5.0, 0.0), -2.0))
        tp = f.surface_point(o, (0, 0, -1), t_max=6.0)
        if tp is not None:
            ln = rng.uniform(1.0, 2.6)
            f.add(Cone(tp + np.array([0, 0, 0.3]), tp - np.array([0, 0, ln]), 0.5, 0.4), k=0.2)
            f.add(Sphere(tp - np.array([0, 0, ln]), 0.55), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=10.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(hc[2] + 5.0 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:  # drop specks left by the eye and gill cuts
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- flooded ruin: a pooled water surface with ripples, broken column drums, rubble, moss, slime trails
    gops = []
    pc_ = np.array([2.0, 3.0])
    R_pool, z_w = 13.5, Z(0.75)

    def pool(X, Y, Zz):
        return np.maximum(np.sqrt((X - pc_[0]) ** 2 + (Y - pc_[1]) ** 2) - R_pool, np.abs(Zz - (z_w - 0.6)) - 0.6)
    gops.append(("add", Func(pool, (pc_[0] - R_pool, pc_[1] - R_pool, Z(-0.6)), (pc_[0] + R_pool, pc_[1] + R_pool, z_w + 0.05)), 0.4))
    rip_r = config.fdm_pick(0.28, 0.45)
    for R0 in (4.8, 7.2, 9.6, 12.0):  # ripples spreading from where the body breaks the surface
        gops.append(("add", Torus((pc_[0], pc_[1], z_w - 0.05), (0, 0, 1), R0, rip_r), 0.15))
    for c in ((6.5, -19.0), (-6.5, -19.0)):  # small rings where the planted tentacles dip in
        for R0 in (1.6, 2.6):
            gops.append(("add", Torus((c[0], c[1], Z(0.1)), (0, 0, 1), R0, rip_r * 0.9), 0.1))
    drums = (((-16.0, 6.0), 3.0, 3.2), ((-13.0, 13.0), 2.6, 1.6), ((10.0, -15.0), 2.8, 2.2))
    for c, r, hh in drums:
        top = Z(hh + 1.6)

        def drum(X, Y, Zz, c=c, r=r, top=top):
            return np.maximum(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - r, np.maximum(Z(-0.5) - Zz, Zz - top))
        gops.append(("add", Func(drum, (c[0] - r, c[1] - r, Z(-0.5)), (c[0] + r, c[1] + r, top)), 0.2))
        a = rng.uniform(0, 2 * math.pi)
        gops.append(("sub", Ellipsoid((c[0] + r * math.cos(a), c[1] + r * math.sin(a), top + 0.3), (r * 0.9, r * 0.9, 1.3)), 0.3))  # a broken-away top edge
        for j in range(10):  # flutes
            a = 2 * math.pi * j / 10
            gops.append(("sub", Cone((c[0] + r * math.cos(a), c[1] + r * math.sin(a), Z(-0.5)),
                                     (c[0] + r * math.cos(a), c[1] + r * math.sin(a), Z(hh + 0.5)), 0.3), 0.08))
        for j in range(9):  # moss cushions round the drum's foot
            a = rng.uniform(0, 2 * math.pi)
            q = (c[0] + (r + 0.3) * math.cos(a), c[1] + (r + 0.3) * math.sin(a), Z(0.1))
            gops.append(("add", Ellipsoid(q, (rng.uniform(0.6, 1.0), rng.uniform(0.6, 1.0), 0.45)), 0.25))
    for _ in range(8):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(14.0, 21.0)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), Z(0.1)), (rng.uniform(0.8, 1.6), rng.uniform(0.7, 1.3), 0.7)), 0.2))
    for p0, p1, p2 in (((-9.0, -5.0), (-15.0, -9.0), (-18.0, -3.0)), ((12.0, -6.0), (17.0, -9.0), (19.0, -3.0)), ((-6.0, 15.0), (-2.0, 19.0), (3.0, 20.5))):
        p0, p1, p2 = (np.array([q[0], q[1], Z(0.15)]) for q in (p0, p1, p2))
        for t in np.linspace(0, 1, 14):  # glistening slime trails leading away from the pool
            q = (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2
            w = 0.75 * (1 - 0.5 * t) + rng.uniform(-0.1, 0.1)
            gops.append(("add", Ellipsoid(q, (w, w, 0.35)), 0.25))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = base + ground.to_manifold() + m_fig
    parts = out.decompose()
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out  # drop sealed voids from the eye cuts


def measure_height(m):
    """Top of the reared head above the base top (raised tentacles excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/aboleth.py",
#  "items": [
#   {"id": "detail:aboleth", "name": "Aboleth", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/aboleth.jpg", "hp": 135, "armor_class": 17, "challenge": 10.0, "stat_block": "Aboleth (SRD 5.1)", "engraved": "HP 135",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["acid", "bludgeoning", "psychic"],
#     "environment": ["caves", "plane-of-water", "sewer", "underdark", "water"],
#     "features": ["eel body", "fins", "gills", "slime", "tentacles", "three eyes"],
#     "pose": ["reared from a pool, tentacles lashing"],
#     "race": ["aboleth"],
#     "role": ["mastermind"],
#     "weapons": ["tail", "tentacles"]}}
#  ]}
# ///
