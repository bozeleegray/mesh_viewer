"""Amanojaku, Small, 25 mm base: the contrary imp of Japanese folklore, a small oni that reads people's hidden
desires and goads them into doing the opposite, the eternal troublemaker; in Buddhist art it is the squirming little
demon trodden underfoot by the guardian kings (Bishamonten and the Shitenno). Here, on a temple plinth, the great
armoured foot of a guardian statue pins the amanojaku flat on its belly, and the imp squirms and grins up
defiantly, one clawed hand reaching for a dropped mallet, its tongue stuck out.

Built directly as one signed-distance field in the 25 mm frame: a stone plinth carved with two staggered rings of
lotus petals (V-cut outlines and midribs) and upturned petals round its drum; the guardian's great armoured boot with
instep lames, a calf of overlapping lamellar plates under a splinted shin guard and knee cop, the lower hem of its
robe hanging in folds, a flared kusazuri armour skirt of six laced panels of stepped lames, and the tip of its sword
planted on the plinth; the other foot's toe beside it; the amanojaku (enlarged) sprawled under it: a squat body
pinned at the back, kicking legs, arms splayed, a big head lifted with stubby horns, pointed ears, slanted brows,
bulging eyes, a wide open grin with fangs, a long grooved tongue stuck out and wild hair; a dropped mallet.

Base (flagstone): a temple floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Amanojaku", "diam": 25.0, "size": "S", "height": 14.0, "color": (110, 120, 100)}
TAGS = {"category": "monster", "race": "amanojaku", "creature_type": "fiend", "role": "contrary imp",
        "weapons": ["mallet"], "gear": [], "armor": "none",
        "features": ["small oni", "pinned underfoot", "stuck-out tongue", "fangs", "lamellar greave", "shin guard",
                     "kusazuri armour skirt", "guardian's robe hem", "guardian's sword tip", "carved lotus plinth"],
        "pose": "pinned under a guardian's armoured foot, squirming"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _wrap(a):
    return (a + np.pi) % (2 * np.pi) - np.pi


def _petal_row(X, Y, n, off, r0, L, W):
    """Lotus-petal row on the plinth top: (distance to the petal outline in plan, tangential offset v, radial u)."""
    r = np.sqrt(X ** 2 + Y ** 2)
    th = np.arctan2(Y, X)
    step = 2 * np.pi / n
    tl = (th - off + step / 2) % step - step / 2
    v = r * tl
    u = (r - r0) / L
    uc = np.clip(u, 0.0, 1.0)
    w = W * np.sin(np.pi * uc) ** 0.7 * (1.15 - 0.35 * uc)
    d2 = np.maximum(np.abs(v) - w, np.maximum(-u * L, (u - 1.0) * L))
    return d2, v, u


def build(seed=9393):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.8), config.vox(0.08))
    G = H + 0.2
    # ---- carved stone lotus plinth
    P = G + 1.6
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt(X ** 2 + Y ** 2) - (10.5 - 0.6 * np.clip((Z - G) / 1.6, 0, 1)), np.maximum(Z - P, (G - 0.5) - Z)),
               (-11, -11, G - 0.6), (11, 11, P + 0.1)), k=0.1)
    for j in range(16):  # upturned lotus petals round the drum
        a = j * 2 * math.pi / 16
        p = np.array([10.1 * math.cos(a), 10.1 * math.sin(a), G + 0.75])
        f.add(Ellipsoid(p, (0.85, 0.45, 0.7), rot_matrix(0, 0, math.degrees(a) + 90)), k=0.15)
        f.add(Cone(p + np.array([0.08 * math.cos(a), 0.08 * math.sin(a), 0.3]), p + np.array([0.1 * math.cos(a), 0.1 * math.sin(a), 0.95]), 0.38, rf(0.2)), k=0.12)
    # two staggered rings of low-relief lotus petals carved on the plinth top, each with an incised outline and midrib
    PO, PI = (16, 0.0, 5.4, 4.1, 1.05), (16, math.pi / 16, 3.0, 3.5, 0.85)
    ho, hi = 0.2, 0.1

    def petals(X, Y, Z):
        do, _, _ = _petal_row(X, Y, *PO)
        di, _, _ = _petal_row(X, Y, *PI)
        top = P + np.maximum(ho * np.clip(-do / 0.6, 0.0, 1.0), hi * np.clip(-di / 0.5, 0.0, 1.0))  # petals domed gently, no walls
        return np.maximum(np.maximum(Z - top, (P - 0.3) - Z), np.sqrt(X ** 2 + Y ** 2) - 9.6)
    f.add(Func(petals, (-10, -10, P - 0.3), (10, 10, P + ho + 0.02)), k=0.06)

    def grooves(X, Y, Z):
        do, vo, uo = _petal_row(X, Y, *PO)
        di, _, _ = _petal_row(X, Y, *PI)
        zf = P - 0.1  # V-cut grooves: 45-degree walls, so no thin lips stand above the groove floor
        outline_o = (np.abs(do) - (Z - zf)) * 0.7071
        outline_i = np.maximum((np.abs(di) - (Z - zf)) * 0.7071, -do - 0.1)  # inner outlines hidden under the outer petals
        rib = np.maximum((np.abs(vo) - (Z - (P + 0.03))) * 0.7071, np.maximum(0.12 - uo, uo - 0.82) * PO[3])
        cut = np.minimum(np.minimum(outline_o, outline_i), rib)
        return cut
    f.sub(Func(grooves, (-10, -10, P - 0.15), (10, 10, P + 0.32)), k=0.03)
    # ---- the guardian's great armoured boot and lamellar greave (back right), pressing down
    fb = np.array([0.6, 0.3, P + 1.6])
    C = np.array([fb[0], fb[1] + 0.8])  # greave axis
    f.add(Ellipsoid(fb + np.array([0, -0.8, 1.0]), (2.2, 3.4, 1.3)), k=0.3)  # boot foot
    f.add(Ellipsoid(fb + np.array([0, -3.0, 0.95]), (1.6, 1.3, 0.95)), k=0.3)  # toe cap
    for i in range(3):  # instep lames
        yy = -2.4 + 0.8 * i
        f.add(Ellipsoid(fb + np.array([0, yy, 1.55 + 0.25 * i]), (1.9 - 0.05 * i, 0.55, 0.75)), k=0.05)
    zg0, zg1 = fb[2] + 1.0, P + 12.3
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - C[0]) ** 2 + (Y - C[1]) ** 2) - 2.0, np.maximum(Z - zg1, zg0 - Z)),
               (C[0] - 2.1, C[1] - 2.1, zg0 - 0.1), (C[0] + 2.1, C[1] + 2.1, zg1 + 0.1)), k=0.3)  # leg
    front = -math.pi / 2  # the shin faces -Y
    up = np.array([0.0, 0, 1])
    for row, z in enumerate(np.arange(P + 3.0, P + 9.4, 0.85)):  # overlapping lamellar plates round the calf
        for j in range(14):
            a = (j + 0.5 * (row % 2)) * 2 * math.pi / 14
            if abs(_wrap(a - front)) < math.radians(52):
                continue  # under the shin guard
            rd = np.array([math.cos(a), math.sin(a), 0])
            t = np.array([-math.sin(a), math.cos(a), 0])
            b = math.radians(12)
            u_ = math.cos(b) * up - math.sin(b) * rd
            n_ = math.cos(b) * rd + math.sin(b) * up
            c = np.array([C[0], C[1], z]) + 2.12 * rd
            f.add(Box(c, (0.5, 0.22, 0.55), 0.1, np.column_stack([t, n_, u_])), k=0.03)
    # the shin guard: a curved plate with three raised splints, edge bands and a padded knee cop
    sz0, sz1 = P + 2.8, P + 9.6

    def shin(X, Y, Z):
        dx, dy = X - C[0], Y - C[1]
        rr = np.sqrt(dx ** 2 + dy ** 2)
        da = _wrap(np.arctan2(dy, dx) - front)
        zc, hz = (sz0 + sz1) / 2, (sz1 - sz0) / 2
        plate = np.maximum(np.maximum(np.abs(rr - 2.3) - 0.35, (np.abs(da) - 1.1) * rr), np.abs(Z - zc) - hz)
        for ai in (-0.55, 0.0, 0.55):
            rib = np.maximum(np.sqrt((rr - 2.45) ** 2 + (np.abs(da - ai) * rr) ** 2) - 0.4, np.abs(Z - zc) - hz + 0.35)
            plate = np.minimum(plate, rib)
        for zb in (sz0 + 0.2, sz1 - 0.2):
            band = np.maximum(np.maximum(np.sqrt((rr - 2.45) ** 2 + (Z - zb) ** 2) - 0.38, (np.abs(da) - 1.12) * rr), -1.0)
            plate = np.minimum(plate, band)
        return plate
    f.add(Func(shin, (C[0] - 3.0, C[1] - 3.0, sz0 - 0.1), (C[0] + 3.0, C[1] + 0.5, sz1 + 0.1)), k=0.06)
    for ai in (-0.75, -0.3, 0.3, 0.75):  # rivets on the upper band
        rd = np.array([math.cos(front + ai), math.sin(front + ai), 0])
        f.add(Sphere(np.array([C[0], C[1], sz1 - 0.2]) + 2.8 * rd, 0.2), k=0.03)
    f.add(Ellipsoid(np.array([C[0], C[1] - 2.3, P + 10.1]), (1.5, 0.75, 0.85)), k=0.15)  # knee cop
    # the lower hem of the guardian's robe, hanging in folds behind and beside the leg (open over the shin)
    rz0, rz1 = P + 5.6, P + 10.8

    def robe(X, Y, Z):
        dx, dy = X - C[0], Y - C[1]
        rr = np.sqrt(dx ** 2 + dy ** 2)
        ang = np.arctan2(dy, dx)
        da = _wrap(ang - front)
        rc = 3.3 + 0.3 * (rz1 - Z) + 0.22 * np.sin(9 * ang + 0.7) * np.clip((rz1 - Z) / 2.0, 0.3, 1.0)
        hem = rz0 + 2.0 * (1.0 - np.abs(da) / np.pi) + 0.2 * np.sin(5 * ang) + 0.12 * np.sin(9 * ang + 0.7)
        qx, qz = np.abs(rr - rc) - 0.2, (hem + 0.3) - Z
        d = np.sqrt(np.maximum(qx, 0) ** 2 + np.maximum(qz, 0) ** 2) + np.minimum(np.maximum(qx, qz), 0) - 0.3  # rounded hem edge
        d = np.maximum(d, Z - rz1)
        return np.maximum(d, (math.radians(58) - np.abs(da)) * rr)
    f.add(Func(robe, (C[0] - 5.6, C[1] - 5.6, rz0 - 0.4), (C[0] + 5.6, C[1] + 5.6, rz1 + 0.1)), k=0.1)
    # the tip of the guardian's sword, planted on the plinth from under the robe hem
    sa = math.radians(-12)
    sp = C + 3.85 * np.array([math.cos(sa), math.sin(sa)])
    st = np.array([-math.sin(sa), math.cos(sa)])
    sn = np.array([math.cos(sa), math.sin(sa)])
    zt0, zt1 = P - 0.1, P + 7.6

    def blade(X, Y, Z):
        dx, dy = X - sp[0], Y - sp[1]
        tt = np.abs(dx * st[0] + dy * st[1])
        nn = np.abs(dx * sn[0] + dy * sn[1])
        g = np.clip((Z - zt0) / 2.4, 0.0, 1.0) ** 0.75
        hw = 0.12 + 0.6 * g  # half width, tapering to the point
        qx, qy = tt - (hw - 0.3), nn - 0.06
        d = np.sqrt(np.maximum(qx, 0) ** 2 + np.maximum(qy, 0) ** 2) + np.minimum(np.maximum(qx, qy), 0) - 0.3  # rounded edges
        return np.maximum(d, np.maximum(zt0 - Z, Z - zt1))
    f.add(Func(blade, (sp[0] - 1.0, sp[1] - 1.0, zt0 - 0.05), (sp[0] + 1.0, sp[1] + 1.0, zt1 + 0.05)), k=0.04)
    # the armour skirt (kusazuri): six panels of four stepped, flaring lames laced with vertical cords
    kz1, lame, nl = P + 12.0, 0.8, 4
    kz0 = kz1 - lame * nl

    def kusazuri(X, Y, Z):
        dx, dy = X - C[0], Y - C[1]
        rr = np.sqrt(dx ** 2 + dy ** 2)
        ang = np.arctan2(dy, dx)
        s_ = np.clip((kz1 - Z) / lame, 0.0, nl - 1e-3)
        ti = np.floor(s_)
        rc = 2.95 + 0.45 * ti + 0.16 * (s_ - ti)
        qx, qz = np.abs(rr - rc) - 0.12, (kz0 + 0.28) - Z
        d = np.sqrt(np.maximum(qx, 0) ** 2 + np.maximum(qz, 0) ** 2) + np.minimum(np.maximum(qx, qz), 0) - 0.28  # rounded lower edge
        d = np.maximum(d, Z - kz1)
        gap = np.abs((ang + np.pi / 6) % (np.pi / 3) - np.pi / 6)  # angular distance to a panel join
        return np.maximum(d, 0.12 - gap * rr)
    f.add(Func(kusazuri, (C[0] - 5.0, C[1] - 5.0, kz0 - 0.1), (C[0] + 5.0, C[1] + 5.0, kz1 + 0.1)), k=0.05)
    for p_ in range(6):  # lacing cords down each panel
        for off in (-0.22, 0.22):
            a = math.pi / 6 + p_ * math.pi / 3 + off
            rd = np.array([math.cos(a), math.sin(a), 0])
            pts = []
            for i in range(nl):
                for fr in (0.05, 0.95):
                    z = kz1 - lame * (i + fr)
                    pts.append(np.array([C[0], C[1], z]) + (2.95 + 0.45 * i + 0.16 * fr + 0.4) * rd)
            f.add(Tube(pts, [0.13] * len(pts)), k=0.03)
    # waist: a corded band closing the top of the fragment
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - C[0]) ** 2 + (Y - C[1]) ** 2) - 3.15, np.maximum(Z - (P + 12.6), (P + 11.6) - Z)),
               (C[0] - 3.3, C[1] - 3.3, P + 11.5), (C[0] + 3.3, C[1] + 3.3, P + 12.7)), k=0.15)
    f.add(Ellipsoid(np.array([C[0], C[1], P + 12.4]), (3.0, 3.0, 0.75)), k=0.25)
    for z in (P + 11.85,):
        f.add(Torus(np.array([C[0], C[1], z]), (0, 0, 1), 3.2, 0.15), k=0.03)
    f.add(Ellipsoid(np.array([-5.5, 4.5, P + 0.8]), (1.6, 2.4, 1.0)), k=0.2)  # the other foot's toe
    f.add(Ellipsoid(np.array([-5.5, 3.3, P + 1.1]), (1.4, 0.55, 0.8)), k=0.08)  # its instep lame
    # ---- the amanojaku pinned flat on its belly under the boot (enlarged so its face reads from the table)
    s = 1.35
    bc = np.array([0.5, -2.6, P + 1.0 * s])
    V = lambda x, y, z: s * np.array([x, y, z])
    f.add(Ellipsoid(bc, (1.6 * s, 2.2 * s, 1.0 * s), rot_matrix(-8, 0, 0)), k=0.3)  # squat body, pinned at the back
    for sx in (-1, 1):  # kicking legs, sticking up behind
        hp = bc + V(sx * 0.9, 1.5, 0.2)
        kn = hp + V(sx * 1.1, 0.9, 0.3)
        ft = kn + V(sx * 0.3, -0.3, 1.3 + 0.4 * sx)
        f.add(Tube([hp, kn, ft], [0.6 * s, 0.45 * s, 0.4 * s]), k=0.15)
        f.add(Ellipsoid(ft + V(0, -0.4, 0.1), (0.4 * s, 0.7 * s, 0.3 * s)), k=0.08)
    # arms splayed, the right clawing at the dropped mallet, the left pounding the floor
    sh_r = bc + V(-1.3, -1.2, 0.3)
    hd_r = sh_r + V(-2.5, -1.4, -0.6)
    f.add(Tube([sh_r, sh_r + V(-1.3, -0.4, 0.3), hd_r], [0.5 * s, 0.42 * s, 0.38 * s]), k=0.15)
    f.add(Sphere(hd_r, 0.42 * s), k=0.08)
    for k_ in range(3):
        f.add(Cone(hd_r, hd_r + V(-0.75, -0.25 + 0.3 * k_, -0.2), 0.24, rf(0.15)), k=0.02)
    sh_l = bc + V(1.3, -1.2, 0.3)
    hd_l = sh_l + V(1.8, -0.8, -0.6)
    f.add(Tube([sh_l, sh_l + V(1.0, 0.2, 0.3), hd_l], [0.5 * s, 0.42 * s, 0.38 * s]), k=0.15)
    f.add(Sphere(hd_l, 0.42 * s), k=0.08)
    for k_ in range(3):
        f.add(Cone(hd_l, hd_l + V(0.45 - 0.35 * k_, -0.7, -0.25), 0.24, rf(0.15)), k=0.02)
    ftip = hd_r + V(-0.75, 0.05, -0.2)
    mp = np.array([ftip[0] - 0.9, ftip[1] + 1.1, P + 0.45])
    f.add(Tube([np.array([ftip[0], ftip[1], P + 0.45]), mp + np.array([-0.3, 1.0, 0])], [0.32, 0.32]), k=0.03)  # mallet handle
    hcn = mp + np.array([-0.3, 1.0, 0.15])
    f.add(Tube([hcn + np.array([-1.0, -0.3, 0]), hcn + np.array([1.0, 0.3, 0])], [0.65, 0.65]), k=0.03)  # mallet head
    for e in (-1, 1):
        f.add(Torus(hcn + e * np.array([0.85, 0.255, 0]), _n([1.0, 0.3, 0]), 0.66, 0.1), k=0.02)  # iron bands
    # big head lifted, grinning defiantly with its tongue out
    hc = bc + V(0, -2.6, 1.3)
    hr = 1.25 * s
    f.add(Tube([bc + V(0, -1.6, 0.4), hc + V(0, 0.5, -0.5)], [0.6 * s, 0.55 * s]), k=0.2)
    f.add(Sphere(hc, hr), k=0.2)
    f.add(Ellipsoid(hc + V(0, -0.55, -0.6), (0.95 * s, 0.75 * s, 0.55 * s)), k=0.25)  # heavy jaw
    for sx in (-1, 1):
        f.add(Cone(hc + V(sx * 0.6, 0.0, 0.95), hc + V(sx * 1.0, 0.15, 1.65), 0.34 * s, rf(0.15)), k=0.03)  # stubby horns
        e = hc + V(sx * 0.45, -1.05, 0.3)
        f.add(Sphere(e, 0.34 * s), k=0.02)  # bulging eyes
        f.sub(Sphere(e + V(sx * 0.03, -0.27, 0.0), 0.2), k=0.02)
        f.add(Cone(e + V(-sx * 0.25, -0.12, 0.3), e + V(sx * 0.35, 0.05, 0.5), rf(0.2), rf(0.17)), k=0.08)  # brows slanted up and out
        f.add(Cone(hc + V(sx * 1.05, -0.1, 0.2), hc + V(sx * 1.7, 0.25, 0.55), 0.3, rf(0.15)), k=0.06)  # pointed ears
    f.add(Sphere(hc + V(0, -1.3, -0.02), 0.3 * s), k=0.06)  # nose
    gr = [hc + V(0.9 * math.sin(t), -1.12 * math.cos(t) - 0.22, -0.42 + 0.3 * abs(math.sin(t)) ** 1.5) for t in np.linspace(-1.2, 1.2, 11)]
    f.sub(Tube(gr, [0.2] + [0.3] * 9 + [0.2]), k=0.03)  # wide, open grin, corners turned up
    f.add(Tube([hc + V(0.85 * math.sin(t), -1.12 * math.cos(t) - 0.26, -0.68 + 0.32 * abs(math.sin(t)) ** 1.5) for t in np.linspace(-1.1, 1.1, 9)], [0.22] * 9), k=0.05)  # lower lip
    for sx in (-1, 1):  # fangs hanging from the upper lip
        fp = hc + V(sx * 0.42, -1.22, -0.25)
        f.add(Cone(fp, fp + V(0, -0.08, -0.34), 0.2, 0.09), k=0.02)
    tq = spline([hc + V(0, -1.05, -0.58), hc + V(0, -1.6, -0.95), hc + V(0.12, -1.85, -1.45)], 2)
    f.add(Tube(tq, [0.3 * s, 0.34 * s, 0.36 * s, 0.34 * s, 0.3 * s]), k=0.04)  # tongue stuck out
    f.sub(Tube([tq[1] + V(0, -0.22, 0.27), tq[3] + V(0, -0.36, 0.08)], [0.14, 0.14]), k=0.03)  # its centre groove
    for j in range(9):  # wild hair
        a = math.radians(-100 + 25 * j)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.9 * s + V(0, 0.2, 0.7)
        f.add(Cone(p, p + d * 0.9 * s + V(0, 0.3, 0.4), 0.38 * s, rf(0.22)), k=0.08)
    HEAD_TOP = float(P + 13.15 - H)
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
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the guardian's greave above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/amanojaku.py",
#  "items": [
#   {"id": "detail:amanojaku", "name": "Amanojaku", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/amanojaku.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["temple"],
#     "features": ["carved lotus plinth", "fangs", "guardian's robe hem", "guardian's sword tip", "kusazuri armour skirt", "lamellar greave", "pinned underfoot", "shin guard", "small oni", "stuck-out tongue"],
#     "origin": ["japanese"],
#     "pose": ["pinned under a guardian's armoured foot, squirming"],
#     "race": ["amanojaku"],
#     "role": ["contrary imp"],
#     "weapons": ["mallet"]}}
#  ]}
# ///
