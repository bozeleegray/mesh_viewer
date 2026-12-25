"""Mujina, Small, 25 mm base: the shape-shifting badger of Japanese folklore, a trickster that takes human form to
fool travellers, most famously as the faceless person (noppera-bo) of Lafcadio Hearn's tale on the Kii-no-kuni slope.
Here the badger is caught mid-transformation on a dark road by a moat wall: a squat badger standing upright in a
merchant's kimono and straw hat, half its face still a stripy badger muzzle and half already a smooth, blank, egg-like
face, a paper lantern in one paw, its bushy tail poking out from under the kimono hem.

Built directly as one signed-distance field in the 25 mm frame: a stone moat-wall segment and a willow stump; the
mujina standing upright: stubby legs with claws, a kimono with an obi and wide sleeves, a bushy striped tail
poking out behind, short arms (one holding a lantern on a short pole); a head split down the middle - badger snout
with eye mask stripes on one side, a blank smooth face on the other - under a wide straw hat.

Base (cobblestone): a night road by a moat.

Detail pass (#1986): the straw hat is tipped back 32 degrees (front brim lifted) so the split face reads from the
front; the raised left arm now goes up at the side, the paw clasping the brim's edge clear of the face; the
block-pattern moat wall is replaced by a moat edge (a kerb of rough rounded stones before still water with ripple
rings) and a weeping willow on the bank whose arching boughs trail long shoots, some down into the water; combed
fur on the tail, the badger half and back of the head and the legs (the blank half stays smooth); a hishi
diamond-lattice pattern with a dot in each diamond on the kimono, crossed lapels and collar left plain, and an obi
knot at the back. FDM: the whole field is grown 0.2 mm and the voxel is 0.075 mm.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Mujina", "diam": 25.0, "size": "S", "height": 12.0, "color": (120, 110, 95)}
TAGS = {"category": "monster", "race": "mujina", "creature_type": "fey", "role": "shape-shifter",
        "weapons": [], "gear": ["lantern", "straw hat", "obi"], "armor": "none",
        "features": ["badger", "half faceless", "kimono", "transformation", "fur", "kimono pattern", "moat", "water", "willow tree"],
        "pose": "standing upright mid-transformation, lantern in paw"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _fur(f, idx, P, A, D, along, n_round, seed, amp):
    """Combed fur on the near-surface voxels idx (points P): strands running along D (per point) round the axis
    points A, n_round strands per turn, broken into clumps by noise."""
    w = D / np.linalg.norm(D, axis=1)[:, None]
    up = np.tile(np.array([0.0, 0.0, 1.0]), (len(w), 1))
    up[np.abs(w[:, 2]) > 0.9] = (1.0, 0.0, 0.0)
    u = np.cross(up, w)
    u /= np.linalg.norm(u, axis=1)[:, None]
    v = np.cross(w, u)
    r = P - A
    ang = np.arctan2(np.einsum("ij,ij->i", r, v), np.einsum("ij,ij->i", r, u))
    n3 = Noise3(0.5, seed)
    ph = ang * n_round / (2 * math.pi) + 0.8 * n3(P[:, 0], P[:, 1], P[:, 2]) + 0.35 * along
    g = ph - np.floor(ph)
    strand = amp * (np.abs(g - 0.5) * 2 - 0.5) + 0.03 * Noise3(0.35, seed + 1)(P[:, 0], P[:, 1], P[:, 2])
    f.d[idx] = (f.d[idx] + strand).astype(np.float32)


def _hat_fn(hz, tilt, Rb):
    """Wide conical straw hat (kasa) centred at hz, tipped back by tilt degrees (the front brim lifts)."""
    a = math.radians(tilt)
    ax = np.array([0.0, math.sin(a), math.cos(a)])   # hat axis, leaning back (+Y)
    ay = np.array([0.0, math.cos(a), -math.sin(a)])

    def fn(X, Y, Z):
        x, y, z = X - hz[0], Y - hz[1], Z - hz[2]
        zl = y * ax[1] + z * ax[2]
        yl = y * ay[1] + z * ay[2]
        r = np.sqrt(x ** 2 + yl ** 2)
        cone = np.maximum(r - (Rb - (Rb - 0.25) * np.clip(zl / 0.95, 0, 1)), np.maximum(-zl, zl - 0.95)) * 0.8
        brim = np.maximum(r - Rb, np.maximum(-0.6 - zl, zl - 0.05))
        weave = 0.035 * np.sin(r * 2 * math.pi / 0.32) * np.clip((zl + 0.1) / 0.2, 0, 1) * np.clip((Rb - 0.12 - r) / 0.12, 0, 1)  # concentric straw plaits
        return np.minimum(cone, brim) + weave
    return fn


def build(seed=11313):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 13.0), config.vox(config.fdm_pick(0.07, 0.075)))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- the moat edge at the back: still water behind a kerb of rough, rounded stones
    ye = lambda x: 4.7 + 0.35 * np.sin(0.45 * x + 0.6)
    wn = Noise3(0.7, seed + 7)
    rings = [(-5.6, 7.4), (-8.3, 6.2), (2.5, 7.6), (-3.2, 9.5)]

    def water(X, Y, Z):
        rip = 0.04 * wn(X, Y, Z * 0 + 1.0)
        for (rx, ry) in rings:
            q = np.sqrt((X - rx) ** 2 + (Y - ry) ** 2)
            rip = rip + 0.06 * np.cos(q * 2 * math.pi / 0.9) * np.exp(-q / 1.6)
        return np.maximum(Z - (G + 0.3 + rip), np.maximum((H - 0.6) - Z, (ye(X) + 0.45) - Y))
    f.add(Func(water, (-R_top, 3.8, H - 0.7), (R_top, R_top, G + 0.5)), k=0.05)
    rng = np.random.default_rng(seed + 5)
    x = -R_top
    while x < R_top:
        w_ = rng.uniform(0.7, 1.05)
        xc = x + w_
        y0 = float(ye(xc)) + rng.uniform(-0.15, 0.15)
        if xc ** 2 + y0 ** 2 < (R_top - 0.6) ** 2:
            f.add(Displace(Ellipsoid(np.array([xc, y0, G + 0.2]), (w_ * 0.95, rng.uniform(0.6, 0.85), rng.uniform(0.55, 0.75)), rot_matrix(0, 0, rng.uniform(-25, 25))),
                           lambda X, Y, Z: 0.09 * nz(X * 3, Y * 3, Z * 3), 0.1), k=0.12)
        x += 2 * w_ + rng.uniform(0.0, 0.15)
    # ---- a weeping willow on the moat bank, its long shoots trailing down to the water
    tw = [np.array(p) for p in ([-6.9, 3.4, G - 0.4], [-6.6, 3.7, G + 2.6], [-6.0, 4.3, G + 5.6], [-5.8, 4.7, G + 8.2])]
    bark = Noise3(0.5, seed + 2)
    leaf = Noise3(0.12, seed + 6)  # fine, leafy nubs along the shoots
    TW = spline(tw, 4)
    f.add(Displace(Tube(TW, list(np.linspace(1.25, 0.7, len(TW)))), lambda X, Y, Z: 0.1 * bark(X * 3, Y * 3, Z * 0.6), 0.12), k=0.2)
    for j in range(4):  # root flares
        a = j * 2 * math.pi / 4 + 0.4
        f.add(Cone(tw[0] + np.array([0, 0, 1.3]), tw[0] + np.array([1.7 * math.cos(a), 1.7 * math.sin(a), 0.45]), 0.6, rf(0.3)), k=0.3)
    top = tw[-1]
    n_sh = config.fdm_pick(3, 2)
    for j in range(5):  # boughs arching out, each trailing shoots
        a = math.radians(-20 + j * 72)
        o = np.array([math.cos(a), math.sin(a), 0.0])
        bp = [top - np.array([0, 0, 0.6]), top + o * 1.2 + np.array([0, 0, 0.9]), top + o * 2.4 + np.array([0, 0, 0.9])]
        f.add(Tube(spline(bp, 3), list(np.linspace(0.55, rf(0.35), 7))), k=0.15)
        for s in range(n_sh):
            t = 0.45 + 0.55 * s / max(n_sh - 1, 1)
            p = top + o * 2.4 * t + np.array([0, 0, 0.9 - 0.25 * (1 - t) + 0.25])
            side = np.array([-o[1], o[0], 0])
            o2 = o + side * (0.65 * (s - 1) + rng.uniform(-0.2, 0.2))
            drop = rng.uniform(3.0, 6.8)
            sway = side * rng.uniform(-0.35, 0.35)
            q = [p, p + o2 * 0.5 + np.array([0, 0, 0.1]), p + o2 * 0.85 + sway + np.array([0, 0, -drop * 0.4]),
                 p + o2 * 0.95 - sway * 0.5 + np.array([0, 0, -drop * 0.75]), p + o2 * 1.1 + sway * 0.3 + np.array([0, 0, -drop])]
            end = q[-1]
            if end[1] > float(ye(end[0])) + 0.5:  # over the water: trail into it
                q[-1] = np.array([end[0], end[1], G + 0.2])
            elif end[2] < G + 1.5:
                q[-1] = np.array([end[0], end[1], G + 1.5])
            Q = spline(q, 3)
            f.add(Displace(Tube(Q, [rf(0.38)] * len(Q)), lambda X, Y, Z: 0.06 * leaf(X, Y, Z), 0.07), k=0.06)
    # ---- the mujina standing upright in a kimono
    c = np.array([0.8, -0.5])
    feet = []
    for sx in (-1, 1):  # stubby legs and clawed feet
        ft = np.array([c[0] + sx * 0.7, c[1] - 0.2, G])
        feet.append(ft)
        f.add(Tube([ft + np.array([0, 0.1, 0.4]), ft + np.array([0, 0.1, 1.6])], [0.45, 0.5]), k=0.15)
        f.add(Ellipsoid(ft + np.array([0, -0.4, 0.3]), (0.5, 0.75, 0.32)), k=0.1)
        for k_ in range(3):
            f.add(Cone(ft + np.array([(k_ - 1) * 0.25, -1.0, 0.2]), ft + np.array([(k_ - 1) * 0.28, -1.4, 0.05]), 0.15 if rf(0.15) == 0.15 else 0.18, rf(0.1)), k=0.02)
    f.add(Dress((c[0], c[1], G + 1.2), 1.6, 1.4, G + 5.0, G + 1.2, flare=0.2, folds=(0.22, 9), hem_amp=0.15, bead=0.25, seed=seed), k=0.2)  # kimono
    tc = np.array([c[0], c[1], G + 5.6])
    f.add(Ellipsoid(tc, (1.6, 1.3, 1.4)), k=0.5)  # squat body
    oz = G + 4.8
    f.add(Torus(np.array([c[0], c[1], oz]), (0, 0, 1), 1.55, 0.35), k=0.2)  # obi
    f.add(Box(np.array([c[0], c[1] + 1.75, oz + 0.1]), (0.75, 0.3, 0.38), 0.15), k=0.15)  # obi knot at the back
    f.add(Box(np.array([c[0], c[1] + 1.8, oz - 0.45]), (0.4, 0.22, 0.45), 0.12, rot_matrix(-12, 0, 0)), k=0.1)

    def on_body(dx, dz, out=0.05):
        dy = -1.3 * math.sqrt(max(1 - (dx / 1.6) ** 2 - (dz / 1.4) ** 2, 0.02))
        return tc + np.array([dx, dy - out, dz])
    rc = rf(0.25)
    LAP = []
    for pts_, k_ in (([on_body(-0.45, 1.25), on_body(-0.2, 0.4), on_body(0.15, -0.55)], 0.06),  # under lapel (its right)
                     ([on_body(0.45, 1.25), on_body(0.15, 0.4), on_body(-0.5, -0.65)], 0.06),  # over lapel: left over right
                     ([on_body(-0.45, 1.25), tc + np.array([0, 0.5, 1.55]), on_body(0.45, 1.25)], 0.08)):  # collar round the neck
        Qp = spline(pts_, 6)
        LAP += Qp
        f.add(Tube(Qp, [rc] * len(Qp)), k=k_)
    # bushy striped tail poking out from under the hem
    tb = np.array([c[0], c[1] + 1.4, G + 1.6])
    TL = spline([tb, tb + np.array([0.6, 1.4, -0.6]), tb + np.array([1.6, 2.2, -0.4]), tb + np.array([2.4, 2.4, 0.4])], 3)
    tr = [0.9 + 0.2 * math.sin(math.pi * i / (len(TL) - 1)) - 0.4 * (i / (len(TL) - 1)) ** 2 for i in range(len(TL))]
    f.add(Tube(TL, tr), k=0.2)
    for i in (2, 4):
        d = _n(TL[i + 1] - TL[i - 1])
        f.add(Torus(TL[i], d, 1.0, 0.18), k=0.05)  # stripes
    # short arms in sleeves: right holds a lantern on a short pole
    sh_r = tc + np.array([-1.5, 0, 0.6])
    hd_r = sh_r + np.array([-1.0, -1.2, -0.6])
    f.add(Tube([sh_r, hd_r], [0.65, 0.45]), k=0.25)
    f.add(Ellipsoid((sh_r + hd_r) / 2 + np.array([0, 0.3, -0.6]), (0.6, 0.75, 0.85)), k=0.25)  # sleeve
    f.add(Sphere(hd_r, 0.42), k=0.1)
    lp = hd_r + np.array([-0.2, -0.2, 0.3])
    f.add(Tube([lp + np.array([0, 0, -0.3]), lp + np.array([-0.6, -0.4, 1.6])], [0.25 if rf(0.25) == 0.25 else 0.28] * 2), k=0.02)
    lc = lp + np.array([-0.6, -0.4, 0.2])
    f.add(Tube([lp + np.array([-0.6, -0.4, 1.6]), lc + np.array([0, 0, 0.9])], [0.22 if rf(0.22) == 0.22 else 0.25] * 2), k=0.02)
    f.add(Ellipsoid(lc, (0.7, 0.7, 0.85)), k=0.04)  # paper lantern
    for z in (-0.4, 0.4):
        f.add(Torus(lc + np.array([0, 0, z]), (0, 0, 1), 0.65, 0.12 if rf(0.12) == 0.12 else 0.15), k=0.01)
    # ---- the head, half badger, half blank face, under a straw hat tipped back
    hc = tc + np.array([0, -0.3, 2.2])
    f.add(Tube([tc + np.array([0, 0, 1.0]), hc + np.array([0, 0.2, -0.6])], [0.6, 0.55]), k=0.3)
    f.add(Ellipsoid(hc, (1.2, 1.15, 1.2)), k=0.3)
    # badger half (its right, x < 0): snout, eye-mask stripe, small eye, ear
    f.add(Ellipsoid(hc + np.array([-0.45, -1.05, -0.25]), (0.5, 0.8, 0.45), rot_matrix(0, 0, -10)), k=0.2)  # snout
    nose = hc + np.array([-0.5, -1.8, -0.2])
    f.add(Sphere(nose, 0.24), k=0.04)  # nose
    f.add(Tube([hc + np.array([-0.15, -1.0, 0.65]), hc + np.array([-0.55, -1.0, 0.25]), hc + np.array([-1.05, -0.5, 0.05]), hc + np.array([-1.15, 0.1, 0.35])], [0.22, 0.24, 0.22, 0.2]), k=0.05)  # mask stripe
    eye = hc + np.array([-0.6, -1.08, 0.25])
    f.add(Sphere(eye, 0.2), k=0.02)  # eye
    f.add(Ellipsoid(hc + np.array([-1.0, 0.05, 0.65]), (0.32, 0.22, 0.38)), k=0.08)  # ear
    f.sub(Tube([hc + np.array([-0.15, -1.55, -0.55]), hc + np.array([-0.55, -1.35, -0.6]), hc + np.array([-0.85, -0.95, -0.5])], [0.07, 0.08, 0.07]), k=0.03)  # mouth line
    # blank half (its left, x > 0): smooth, egg-like, featureless
    f.add(Ellipsoid(hc + np.array([0.45, -0.75, 0.0]), (0.75, 0.6, 1.05)), k=0.35)
    hz = hc + np.array([0, 0.35, 0.95])
    tilt, Rb = 32.0, 2.1
    hat = _hat_fn(hz, tilt, Rb)
    f.add(Func(hat, hz - np.array([2.4, 2.4, 1.6]), hz + np.array([2.4, 2.4, 1.9])), k=0.05)
    # left arm raised at the side, the paw gripping the brim's edge
    sh_l = tc + np.array([1.5, 0, 0.6])
    el_l = tc + np.array([2.55, -0.2, 1.4])
    hd_l = hz + np.array([Rb - 0.05, -0.15, 0.0])
    f.add(Tube([sh_l, el_l, hd_l], [0.62, 0.5, 0.42]), k=0.25)
    f.add(Ellipsoid(el_l + np.array([0.0, 0.25, -0.6]), (0.5, 0.6, 0.8)), k=0.25)  # sleeve falling from the raised arm
    f.add(Ellipsoid(hd_l, (0.42, 0.42, 0.5)), k=0.1)  # paw clasping the brim
    HEAD_TOP = float(hz[2] + 0.95 * math.cos(math.radians(tilt)) - H)
    # ---- fur on the badger parts and a lattice pattern on the kimono (near-surface voxels only)
    idx = np.nonzero(np.abs(f.d) < 0.3)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    amp = config.fdm_pick(0.08, 0.1)
    TLd = np.array(spline(TL, 4))
    dt, it = cKDTree(TLd).query(P)
    Tdir = np.gradient(TLd, axis=0)
    rmax = max(tr) + 0.45
    m_tail = (dt < rmax) & (P[:, 1] > c[1] + 1.0)
    hat_d = hat(P[:, 0], P[:, 1], P[:, 2])
    blank = (P[:, 0] > hc[0] + 0.02) & (P[:, 1] < hc[1] + 0.25)
    m_head = (np.linalg.norm(P - (hc + np.array([0, -0.3, 0])), axis=1) < 2.0) & (P[:, 2] > hc[2] - 1.4) & ~blank & (hat_d > 0.3) \
        & (np.linalg.norm(P - nose, axis=1) > 0.4) & (np.linalg.norm(P - eye, axis=1) > 0.32) & (np.linalg.norm(P - hd_l, axis=1) > 0.8)
    m_legs = np.zeros(len(P), bool)
    for ft in feet:
        m_legs |= (np.linalg.norm(P[:, :2] - ft[:2], axis=1) < 1.0) & (P[:, 2] < G + 1.05) & (P[:, 2] > G + 0.35)
    sel = m_tail
    _fur(f, tuple(i_[sel] for i_ in idx), P[sel], TLd[it[sel]], Tdir[it[sel]], it[sel] * 0.1, 22, seed + 3, amp)
    sel = m_head & ~m_tail
    _fur(f, tuple(i_[sel] for i_ in idx), P[sel], np.tile(nose, (sel.sum(), 1)), np.tile(np.array([0.15, 1.0, 0.1]), (sel.sum(), 1)),
         np.linalg.norm(P[sel] - nose, axis=1), 26, seed + 4, amp * 0.8)
    sel = m_legs & ~m_tail
    A = np.array([feet[0] if p[0] < c[0] else feet[1] for p in P[sel]]) if sel.any() else np.zeros((0, 3))
    _fur(f, tuple(i_[sel] for i_ in idx), P[sel], A, np.tile(np.array([0, 0, 1.0]), (sel.sum(), 1)), P[sel, 2], 14, seed + 5, amp)
    # kimono: a diamond lattice (hishi) with a dot in each diamond, on the robe and sleeves, not the obi or collar
    rr = np.linalg.norm(P[:, :2] - c, axis=1)
    m_k = (P[:, 2] > G + 1.6) & (P[:, 2] < tc[2] + 1.05) & (rr < 2.9) & ~m_tail & ~m_legs & (np.abs(P[:, 2] - oz) > 0.5) \
        & (np.linalg.norm(P - hd_r, axis=1) > 0.75) & (np.linalg.norm(P - lp, axis=1) > 1.0) & (P[:, 1] < c[1] + 1.4) & (cKDTree(np.array(LAP)).query(P)[0] > rc + 0.12)
    Q = P[m_k]
    u = np.arctan2(Q[:, 1] - c[1], Q[:, 0] - c[0]) * 1.6
    pp = config.fdm_pick(0.85, 1.1)
    aa, bb = (u + Q[:, 2]) / pp, (u - Q[:, 2]) / pp
    dl = np.minimum(np.abs(aa - np.round(aa)), np.abs(bb - np.round(bb))) * pp / math.sqrt(2)
    dc = np.sqrt((aa - np.floor(aa) - 0.5) ** 2 + (bb - np.floor(bb) - 0.5) ** 2) * pp / math.sqrt(2)
    gw = config.fdm_pick(0.1, 0.15)
    pat = config.fdm_pick(0.07, 0.09) * np.clip(1 - dl / gw, 0, 1) - config.fdm_pick(0.06, 0.08) * np.clip(1 - dc / config.fdm_pick(0.14, 0.2), 0, 1)
    ik = tuple(i_[m_k] for i_ in idx)
    f.d[ik] = (f.d[ik] + pat).astype(np.float32)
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
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + m


def measure_height(m):
    """Top of its straw hat above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mujina.py",
#  "items": [
#   {"id": "detail:mujina", "name": "Mujina", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/mujina.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["badger", "fur", "half faceless", "kimono", "kimono pattern", "moat", "transformation", "water", "willow tree"],
#     "gear": ["lantern", "obi", "straw hat"],
#     "origin": ["japanese"],
#     "pose": ["standing upright mid-transformation, lantern in paw"],
#     "race": ["mujina"],
#     "role": ["shape-shifter"]}}
#  ]}
# ///
