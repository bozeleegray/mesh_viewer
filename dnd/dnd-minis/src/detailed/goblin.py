"""Goblin kit for the Goblin (scimitar) (#51) and Goblin Archer (#52): a wide goblin head with large bat-like
ears and a sharp-toothed grin, a crouched wiry body on big clawed feet, knobbly skin, and gear: a notched
scimitar, a battered wooden shield, a leather jerkin layer and a single riveted pauldron.

The Goblin Boss (#53, `goblin_boss.py`) keeps its own head and pose; this kit reuses its foot, mail-free
layer approach and fist.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import FAR, Cone, Ellipsoid, Field, Local, Noise3, Sphere, rot_matrix
from detailed.biped import lerp, limb_ops, rays_points, strap, tube
from detailed.canine import _basis, _n, _tip
from detailed.goblin_boss import Disc
from detailed.human import Blade, Diff, Union
from detailed.membrane import membrane_ops, polyline
from detailed.orc_warrior import ShellCap
from detailed.undead import Tube

CRANIUM = ((0, 0.25, 0.3), (2.2, 2.0, 1.85))  # wider than the boss's head


# ------------------------------------------------------------------ head
def _ear(P, R, sx, scale=1.0, droop=0.0, torn=0, back=0.0):
    """Large bat-like ear: a broad leaf (flattened ellipsoid) with a rolled rim, swept out and up from the
    side of the skull and drawn out to a drooping point, cupped by hollowing its front face, with two
    cartilage ridges inside the bowl and notches bitten out of the rim. The hollows and notches are cut
    from the ear alone (one Diff part), so they never bite into the skull. Returns ops (world)."""
    s = scale
    rf = config.r_feature
    t = config.fdm_pick(0.8, 1.05)  # wall thickness behind the bowl
    root = P((sx * 1.95, 0.2, 0.15))
    tip = P((sx * (1.95 + 3.8 * s), 0.6 + back + 0.3 * s, 1.7 * s - droop))
    ax = _n(tip - root)
    fwd = R @ np.array([0, -1.0, 0.0])
    nrm = _n(fwd - ax * (fwd @ ax))  # leaf normal (front face)
    wid = np.cross(nrm, ax)
    if wid @ (R @ np.array([0, 0, 1.0])) < 0:
        wid = -wid
    M = np.stack([ax, wid, nrm], 1)  # local: length, width (up), thickness (front)
    Lc = root + ax * 1.45 * s + wid * 0.1
    th = 0.42 + t * 0.5
    leaf = [Ellipsoid(Lc, (1.8 * s, 1.05 * s, th), M),
            Cone(Lc + ax * 0.7 * s, tip, 0.8 * s, _tip(0.24))]  # drawn-out point
    rim = [Lc + ax * 1.75 * s * math.cos(a) + wid * 1.0 * s * math.sin(a) + nrm * 0.12 for a in np.radians(np.arange(-150, 151, 15))]
    for p0, p1 in zip(rim[:-1], rim[1:]):  # rolled rim round the leaf (an ellipsoid edge alone is knife-thin)
        leaf.append(Cone(p0, p1, rf(0.36)))
    if config.FDM:  # FDM: a solid, shallow-dished leaf; the bowl and notches are below the 1.0 mm minimum
        return [("add", Ellipsoid(root - ax * 0.1, (0.85, 0.75, 0.6), M), 0.3), ("add", Union(leaf, k=0.12), 0.25)]
    cuts = [Ellipsoid(Lc + nrm * (t + 0.05) + ax * 0.25 * s, (1.35 * s, 0.72 * s, th), M),  # bowl
            Cone(Lc + ax * 1.0 * s + nrm * (t * 0.5 + 0.55), tip - ax * 0.4 + nrm * (t * 0.5 + 0.45), 0.42 * s, 0.08)]
    notch = [(0.3, 1, 0.36), (-0.2, -1, 0.32)] + ([(0.7, 1, 0.42)] if torn else [])
    for u, side, r in notch:
        x = u * 1.75 * s
        y = side * 1.0 * s * math.sqrt(max(0.0, 1 - u * u))
        cuts.append(Sphere(Lc + ax * x + wid * (y + side * r * 0.45), r))
    ops = [("add", Ellipsoid(root - ax * 0.1, (0.85, 0.75, 0.6), M), 0.3),  # root blended into the skull
           ("add", Diff(Union(leaf, k=0.12), Union(cuts, k=0.0), k=0.1), 0.25)]
    if not config.FDM:  # cartilage ridges radiating from the root inside the bowl, and the tragus
        for wv, ln in ((0.35, 2.1), (-0.38, 1.8)):
            a = Lc - ax * 1.1 * s + wid * wv * 0.5 * s + nrm * (t - th + 0.08)
            b = Lc + ax * (ln - 1.1) * s + wid * wv * s + nrm * (t - th + 0.1)
            ops.append(("add", Cone(a, b, 0.22, 0.16), 0.08))
        ops.append(("add", Ellipsoid(Lc - ax * 1.15 * s + nrm * (t - th + 0.12), (0.45, 0.4, 0.3), M), 0.15))
    return ops


def head_ops(c, R, torn_ear=-1, ear_droop=(0.0, 0.0), ears_back=0.0, ear_scale=1.0):
    """Wide goblin head (local -Y forward). Returns (body ops, detail ops, ear ops).
    torn_ear: side (+1 left, -1 right) whose ear has two extra notches; ear_droop: tip droop per side (-1, +1)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    E = lambda q, rad: Ellipsoid(P(q), rad, R)
    rf = config.r_feature
    body = [("add", E(*CRANIUM), 0.0),
            ("add", E((0, -1.55, 0.5), (1.7, 0.55, 0.45)), 0.3),  # heavy brow
            ("add", E((0, -1.1, -1.05), (1.6, 1.1, 0.85)), 0.5),  # wide jaw and muzzle
            ("add", E((0, -1.55, -1.75), (0.6, 0.5, 0.4)), 0.35)]  # pointed chin
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.15, -1.25, -0.45), (0.75, 0.7, 0.55)), 0.3))  # cheekbones
        body.append(("add", E((sx * 1.3, -0.8, -1.1), (0.5, 0.6, 0.45)), 0.3))  # jaw hinge (wide grin)
    det = [("add", Cone(P((0, -1.95, 0.2)), P((0, -2.85, -0.35)), 0.45, 0.24), 0.2),  # hooked nose: bridge
           ("add", Cone(P((0, -2.85, -0.35)), P((0, -2.75, -0.8)), 0.24, 0.17), 0.1),  # hook bending down
           ("add", Sphere(P((0, -2.62, -0.72)), 0.25), 0.12)]
    for sx in (-1, 1):
        det.append(("add", Sphere(P((sx * 0.33, -2.25, -0.5)), 0.27), 0.12))  # nostril wings
        det.append(("sub", Sphere(P((sx * 0.33, -2.35, -0.72)), 0.11), 0.05))  # nostrils
        det.append(("sub", Sphere(P((sx * 0.78, -1.72, 0.05)), 0.46), 0.1))  # eye sockets
        det.append(("add", Sphere(P((sx * 0.78, -1.55, 0.02)), 0.36), 0.03))  # big eyes
        if not config.FDM:
            det.append(("sub", Sphere(P((sx * 0.72, -1.9, -0.0)), 0.1), 0.03))  # pupils
            det.append(("add", Ellipsoid(P((sx * 0.8, -1.66, 0.32)), (0.5, 0.24, 0.2), R), 0.06))  # upper lids
            det.append(("add", Ellipsoid(P((sx * 0.8, -1.64, -0.27)), (0.42, 0.2, 0.15), R), 0.06))  # lower lids
            det.append(("add", Cone(P((sx * 0.2, -2.08, 0.42)), P((sx * 1.25, -1.8, 0.72)), 0.2, 0.16), 0.12))  # scowling brow
            det.append(("sub", Cone(P((sx * 0.55, -2.05, -0.55)), P((sx * 1.3, -1.65, -0.82)), 0.06), 0.04))  # grin lines
    # ---- sharp-toothed grin: a wide mouth curving up at the corners, rows of pointed teeth
    hw = 1.3
    xs = np.linspace(-hw, hw, 11)
    curve = [P((x, -2.05 + 0.5 * (x / hw) ** 2, -1.05 + 0.35 * (x / hw) ** 2)) for x in xs]
    for a, b in zip(curve[:-1], curve[1:]):
        det.append(("sub", Cone(a, b, 0.3, 0.3), 0.06))  # open mouth
    det.append(("sub", Ellipsoid(P((0, -1.75, -1.05)), (0.95, 0.5, 0.26), R), 0.08))  # mouth cavity
    for sx in (-1, 1):
        det.append(("add", Sphere(P((sx * hw * 1.02, -1.55, -0.72)), 0.2), 0.1))  # mouth corners pulled up
    n_teeth = config.fdm_pick(7, 4)
    for i in range(n_teeth):
        x = -1.0 + 2.0 * i / (n_teeth - 1)
        xr = x * hw * 0.86
        y = -2.02 + 0.5 * (xr / hw) ** 2
        z = -1.05 + 0.35 * (xr / hw) ** 2
        ln = 0.42 if i in (1, n_teeth - 2) else 0.32  # longer canines
        det.append(("add", Cone(P((xr, y + 0.08, z + 0.34)), P((xr, y - 0.02, z + 0.34 - ln)), rf(0.17), _tip(0.12)), 0.03))  # upper
        if i % 2 == 0 or config.FDM:
            det.append(("add", Cone(P((xr, y + 0.12, z - 0.34)), P((xr, y + 0.02, z - 0.34 + 0.3)), rf(0.16), _tip(0.12)), 0.03))  # lower
    for k in range(config.fdm_pick(2, 0)):
        det.append(("sub", Cone(P((-0.7, -1.95, 0.85 + 0.17 * k)), P((0.7, -1.95, 0.85 + 0.17 * k)), 0.05), 0.04))  # forehead creases
    ears = []
    for sx in (-1, 1):
        ears += _ear(P, R, sx, scale=ear_scale, droop=ear_droop[(sx + 1) // 2], torn=(sx == torn_ear), back=ears_back)
    return body, det, ears


def head_top(c, R):
    cz = np.asarray(c, float) + R @ np.array(CRANIUM[0], float)
    return float(cz[2] + math.sqrt(sum((R[2, i] * r) ** 2 for i, r in enumerate(CRANIUM[1]))))


# ------------------------------------------------------------------ body
def foot_ops(ankle, fwd, ground, s=1.25):
    """Big splayed goblin foot: long sole, four knobbly toes with hooked claws, a heel and a dewclaw.
    Returns (body ops, claw ops)."""
    a = np.asarray(ankle, float)
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(fw, (0, 0, 1))
    M = _basis((0, 0, 1), fw)
    c = a + fw * 0.85 * s
    ops = [("add", Ellipsoid(np.array([c[0], c[1], ground + 0.45 * s]), np.array([0.95, 1.5, 0.5]) * s, M), 0.3),
           ("add", Ellipsoid(np.array([*(a[:2] - fw[:2] * 0.35 * s), ground + 0.5 * s]), np.array([0.62, 0.62, 0.5]) * s, M), 0.25),
           ("add", Ellipsoid(a + np.array([0, 0, -0.1]), np.array([0.55, 0.55, 0.6]) * s, M), 0.3)]  # bony ankle
    claws = []
    for x in (-0.8, -0.27, 0.27, 0.8):
        dvec = _n(fw + sd * x * 0.42)
        L = (1.55 - 0.25 * abs(x)) * s
        tc = c + dvec * L + sd * x * 0.32 * s
        tc[2] = ground + 0.3 * s
        mid = lerp(c + np.array([0, 0, 0.2]), tc, 0.55) + np.array([0, 0, 0.12 * s])  # knuckle
        ops.append(("add", Cone(c + np.array([0, 0, 0.2]), mid, 0.4 * s, 0.32 * s), 0.15))
        ops.append(("add", Cone(mid, tc, 0.32 * s, 0.27 * s), 0.1))
        ops.append(("add", Sphere(mid, 0.33 * s), 0.08))
        p0 = tc + dvec * 0.15 * s + np.array([0, 0, 0.05])
        claws.append(("add", Cone(p0, p0 + dvec * 0.45 * s + np.array([0, 0, -0.32 * s]), config.r_feature(0.2 * s), _tip(0.06)), 0.04))
    dc = a - fw * 0.2 * s - sd * 0.55 * s
    dc[2] = ground + 0.6 * s
    claws.append(("add", Cone(dc, dc - sd * 0.35 * s - fw * 0.25 * s + np.array([0, 0, -0.3]), config.r_feature(0.24 * s), _tip(0.2)), 0.06))  # dewclaw
    return ops, claws


def torso_ops(pelvis, lean, hunch=1.0):
    """Wiry goblin trunk in the frame of the pelvis, leaning by `lean` (rotation). Returns (ops, list of
    (centre, radii, R, k) of the trunk ellipsoids (for clothing layers), Local frame)."""
    L = Local(pelvis, lean)
    parts = [((0, 0.0, 0.0), (2.0, 1.55, 1.45), 0.0),  # pelvis
             ((0, -0.45, 1.7), (2.05, 1.75, 1.7), 0.9),  # pot belly
             ((0, -0.25, 3.6), (2.5, 1.65, 1.55), 0.9),  # chest
             ((0, 0.55 + 0.3 * hunch, 4.3), (2.25, 1.35 + 0.15 * hunch, 1.15), 0.8)]  # hunched upper back
    trunk = [(L.p(q), np.array(r), lean, k) for q, r, k in parts]
    ops = [("add", Ellipsoid(c_, r_, R_), k) for c_, r_, R_, k in trunk]
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(L.p((sx * 1.0, 0.95, 3.1)), (0.9, 0.5, 1.4), lean), 0.6))  # shoulder blades
    ops.append(("add", Cone(L.p((0, 0.15, 4.5)), L.p((0, -1.0, 7.0)), 1.35, 1.1), 0.6))  # neck, thrust forward
    for sx in (-1, 1):
        ops.append(("add", Cone(L.p((sx * 0.55, -0.7, 4.8)), L.p((sx * 0.72, -1.0, 6.9)), 0.3, 0.27), 0.3))  # neck tendons
    # ribs showing under the skin on the flanks
    for sx in (-1, 1):
        for j in range(3):
            ops.append(("add", Cone(L.p((sx * 1.95, 0.1, 2.6 + 0.45 * j)), L.p((sx * 1.55, -1.15, 2.25 + 0.45 * j)), 0.2), 0.2))
    return ops, trunk, L


def limb(J, radii, muscle, k=0.3):
    """Knobbly limb through joints J with spindle muscles. muscle: [(t0, t1, radii, up_hint)] per segment."""
    ops = limb_ops(J, radii, k=k, knuckle=1.15)
    for i, mu in enumerate(muscle):
        if mu is None:
            continue
        t, rad, uph = mu
        ops.append(("add", Ellipsoid(lerp(J[i], J[i + 1], t), rad, _basis(J[i + 1] - J[i], uph)), k))
    return ops


def skin_pass(f, seed, warts=(), head=None):
    """Knobbly skin: low lumps and a few warts on the face."""
    idx = np.nonzero(np.abs(f.d) < 0.4)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA, nB = Noise3(0.9, seed), Noise3(0.3, seed + 1)
    f.d[idx] = (f.d[idx] + 0.045 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2]) + 0.015 * nB(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    if head is not None:
        hc, hR = head
        for q in warts:
            p = f.surface_point(hc, hR @ np.array(q), t_max=4.0)
            if p is not None:
                f.add(Sphere(p + _n(np.asarray(hc, float) - p) * 0.17, config.r_feature(0.1)), k=0.06)  # half sunk


def layer(f, sops, cut=None):
    """Clothing layer: a second field on the same grid built from `sops`, optionally clipped by
    cut(X, Y, Z, d) -> d, merged into f. Returns the layer's distance array (to test membership)."""
    fs = Field(f.lo, f.lo, f.h)  # same grid as f (shape copied)
    fs.n = np.array(f.n)
    fs.d = np.full(f.d.shape, FAR, np.float32)
    fs.apply_ops(sops)
    if cut is not None:
        X, Y, Zg = fs.grid()
        fs.d = cut(X, Y, Zg, fs.d).astype(np.float32)
    f.d = np.minimum(f.d, fs.d)
    return fs.d


def member(f, dl):
    """Function P -> bool: is the surface at P that of the layer with distance array dl."""
    def inside(P):
        ii = np.clip(np.round((P - f.lo) / f.h).astype(int), 0, np.array(f.n) - 1)
        return dl[ii[:, 0], ii[:, 1], ii[:, 2]] <= f.d[ii[:, 0], ii[:, 1], ii[:, 2]] + 1e-4
    return inside


def texture(f, where, amp, cell, seed, stretch=(1.0, 1.0, 1.0), band=0.35):
    """Noise relief on the surface voxels where where(P) is true."""
    idx = np.nonzero(np.abs(f.d) < band)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    keep = where(Pk)
    idx = tuple(i[keep] for i in idx)
    Pk = Pk[keep]
    n = Noise3(cell, seed)
    f.d[idx] = (f.d[idx] + amp * n(Pk[:, 0] * stretch[0], Pk[:, 1] * stretch[1], Pk[:, 2] * stretch[2])).astype(np.float32)


def wraps(f, segs):
    """Cloth wraps round limbs: segs [(e0, e1, (t, ...), width)]."""
    for e0, e1, ts, w_ in segs:
        ax = _n(e1 - e0)
        u = _n(np.cross(ax, (0.2, 0.3, 1.0)))
        v = np.cross(ax, u)
        for t_ in ts:
            c0 = lerp(e0, e1, t_) + ax * 0.0
            tilt = ax * 0.12
            rg = rays_points(f, [(c0, math.cos(a) * u + math.sin(a) * v + tilt * math.cos(a)) for a in np.radians(np.arange(0, 360, 30))], t_max=2.0)
            strap(f, rg, w_, 0.2, closed=True)


# ------------------------------------------------------------------ gear
def notched_scimitar(f, c, axis, flat, notches=(0.3, 0.52, 0.71), L=6.0):
    """Scimitar (grip centre c, blade along +axis curving back toward -wd) with nicks in the cutting edge,
    a chipped tip, a crude bar guard and a rag-wrapped grip."""
    ax = _n(axis)
    nn = _n(np.asarray(flat, float) - ax * (np.asarray(flat, float) @ ax))
    wd = np.cross(nn, ax)
    rh = config.r_haft(0.45)
    g0 = c + ax * 1.0
    f.add(Cone(c - ax * 1.0, g0, rh * 0.95, rh), k=0.0)  # grip
    for i in range(6):  # rag wrap, uneven
        p = c - ax * 0.85 + ax * 0.3 * i
        f.add(Cone(p, p + ax * 0.17 + wd * 0.04 * (i % 2), rh + 0.1), k=0.04)
    f.add(Sphere(c - ax * 1.15, 0.45), k=0.1)  # pommel knob
    gr = config.r_feature(0.36)
    f.add(Cone(g0 - wd * 0.95 + ax * 0.12, g0 + wd * 0.85 - ax * 0.05, gr), k=0.05)  # bar guard, bent
    f.add(Sphere(g0 - wd * 1.0 + ax * 0.15, gr * 1.25), k=0.05)
    t = config.fdm_pick(0.62, 1.15)
    ts = np.linspace(0, 1, 10)
    pts = [g0 + ax * (0.2 + L * u) - wd * 1.4 * u ** 2 for u in ts]
    wmin = config.fdm_pick(0.0, 0.55)
    hw = [max((0.42 + 0.36 * u ** 1.5) * min(1.0, (1.0 - u) / 0.3) ** 0.7, wmin) for u in ts[:-1]] + [0.0]
    pts = [p + wd * (h_ - 0.42) * 0.6 for p, h_ in zip(pts, hw)]
    f.add(Blade(pts, hw, t, nn), k=0.04)
    for sg in (-1, 1):  # back ridge on both faces
        rp = [p - wd * (h_ * 0.45) + nn * sg * (t * 0.5 - 0.04) for p, h_ in zip(pts[:-2], hw[:-2])]
        tube(f, rp, 0.08, k=0.04)
    edge = lambda u: np.interp(u, ts, np.arange(len(ts)))
    for i, u in enumerate(notches):  # nicks in the cutting edge
        j = edge(u)
        j0 = int(j)
        p = lerp(pts[j0], pts[j0 + 1], j - j0)
        hh = hw[j0] + (hw[j0 + 1] - hw[j0]) * (j - j0)
        tang = _n(pts[j0 + 1] - pts[j0])
        ew = _n(np.cross(nn, tang))
        r = 0.22 + 0.06 * (i % 2)
        f.sub(Cone(p + ew * (hh + 0.05) - nn, p + ew * (hh + 0.05) + nn, r), k=0.03)
    if not config.FDM:  # a few pits on the blade face
        rng = np.random.default_rng(7)
        for u in rng.uniform(0.15, 0.75, 5):
            j = edge(u)
            j0 = int(j)
            p = lerp(pts[j0], pts[j0 + 1], j - j0)
            f.sub(Sphere(p + nn * (t * 0.5 + 0.03) * rng.choice((-1, 1)), 0.1), k=0.02)
    return pts


def battered_shield(f, c, nrm, up_hint, seed, Rs=2.9, t=None, chips=True):
    """Round shield of four planks: plank seams and grain, a dented iron boss, a bent iron rim strap with
    a gap, nails, a bite out of the edge, a split running in from it, and a broken arrow shaft stuck in
    the face. t: plank thickness (default 0.75 resin, 1.1 FDM); chips=False leaves out the chips on the top
    edge. Returns the shield frame (columns: right on the face, up on the face, normal)."""
    c, nrm = np.asarray(c, float), _n(nrm)
    M = _basis(nrm, up_hint)
    a_, b_ = M[:, 0], M[:, 1]
    t = config.fdm_pick(0.75, 1.1) if t is None else t
    f.add(Disc(c, nrm, Rs, t, rr=0.2), k=0.0)
    front = c + nrm * t / 2
    W = lambda x, y, z=0.0: front + a_ * x + b_ * y + nrm * z
    rng = np.random.default_rng(seed)
    # plank seams and wood grain
    for x in (-1.45, -0.05, 1.35):
        f.sub(Cone(W(x, -Rs), W(x + 0.05, Rs), 0.09), k=0.03)
    if not config.FDM:
        for x in np.arange(-2.5, 2.6, 0.36):
            if min(abs(x - s) for s in (-1.45, -0.05, 1.35)) < 0.15:
                continue
            y0 = rng.uniform(-2.6, -0.5)
            y1 = rng.uniform(0.5, 2.6)
            wob = rng.uniform(-0.06, 0.06)
            f.sub(Cone(W(x, y0, 0.02), W(x + wob, y1, 0.02), 0.035), k=0.02)
    # bent iron rim strap with a gap at lower right
    ring = []
    for a in np.radians(np.arange(-20, 300, 10)):
        r = Rs - 0.12 + 0.06 * math.sin(3 * a)
        ring.append(front + r * (math.cos(a) * a_ + math.sin(a) * b_) - nrm * t * 0.35)
    f.add(Tube(ring, [config.r_feature(0.4)] * len(ring)), k=0.05)  # one primitive: no bead at each joint
    for a in np.radians(np.arange(10, 300, 58)):  # rim nails
        f.add(Sphere(front + (Rs - 0.5) * (math.cos(a) * a_ + math.sin(a) * b_) - nrm * 0.12, config.r_feature(0.15)), k=0.03)
    # cross batten nails (the battens are on the back)
    for y in (-1.3, 1.3):
        for x in (-1.9, 1.85):
            if x * x + y * y < (Rs - 0.6) ** 2:
                f.add(Sphere(W(x, y, -0.15), config.r_feature(0.14)), k=0.03)
    # dented boss
    f.add(Sphere(front - nrm * 0.35, 1.05), k=0.15)
    f.add(Disc(front + nrm * 0.02, nrm, 1.25, 0.3, rr=0.1), k=0.08)
    f.sub(Sphere(W(0.35, 0.3, 1.0), 0.32), k=0.1)  # dent in the boss
    if config.FDM:  # FDM: the bite, split and chips leave lips under 1.0 mm
        f.add(Cone(p0 := W(1.25, 1.05, -0.2), p0 + _n(nrm + 0.35 * a_ + 0.25 * b_) * 2.3, config.r_haft(0.45)), k=0.04)
        return M
    # bite out of the edge (lower left) and a split running in from it
    bite = front + (Rs + 0.25) * (math.cos(math.radians(215)) * a_ + math.sin(math.radians(215)) * b_)
    f.sub(Ellipsoid(bite, (0.85, 0.6, 2.0), _basis(nrm, _n(bite - front))), k=0.08)
    crack = [W(-1.75, -1.35), W(-1.35, -1.0), W(-1.2, -0.55), W(-0.95, -0.3)]
    for a, b in zip(crack[:-1], crack[1:]):
        f.sub(Cone(a + nrm * 0.1, b + nrm * 0.1, 0.1, 0.07), k=0.02)
    # chips on the top edge
    for ang in ((75, 120, 340) if chips else ()):
        q = front + Rs * (math.cos(math.radians(ang)) * a_ + math.sin(math.radians(ang)) * b_)
        f.sub(Sphere(q - nrm * t / 2, 0.38), k=0.05)
    # broken arrow shaft stuck in the face
    p0 = W(1.25, 1.05, -0.2)
    d = _n(nrm + 0.35 * a_ + 0.25 * b_)
    f.add(Cone(p0, p0 + d * 2.3, config.r_haft(0.45)), k=0.04)
    f.add(Cone(p0 + d * 2.3, p0 + d * 2.55 + a_ * 0.15, config.r_haft(0.45), config.r_feature(0.3)), k=0.04)  # splintered end
    f.add(Sphere(p0 + nrm * 0.25, 0.4), k=0.1)  # splintered wood round the hole
    return M


def pauldron(f, shoulder, out, up=(0, 0, 1.0), r=1.75, lames=2):
    """Riveted iron pauldron: a domed cap over the shoulder and overlapping lames below it."""
    S = np.asarray(shoulder, float)
    A = _n(out)
    t = config.fdm_pick(0.6, 1.0)
    S = S - A * 0.55
    f.add(ShellCap(S, r, t, A, 50), k=0.08)
    w = _n(np.cross(A, up))
    u = np.cross(w, A)
    al = math.radians(50)
    rim = [S + (r + 0.05) * (math.cos(al) * A + math.sin(al) * (math.cos(a) * w + math.sin(a) * u)) for a in np.radians(np.arange(0, 361, 15))]
    f.add(Tube(rim, [config.r_feature(0.24)] * len(rim)), k=0.04)  # rolled edge, one smooth roll
    for a in np.radians(np.arange(0, 360, 60)):
        q = S + (r + t * 0.05) * (math.cos(al - 0.2) * A + math.sin(al - 0.2) * (math.cos(a) * w + math.sin(a) * u))
        f.add(Sphere(q, config.r_feature(0.15)), k=0.03)  # low domed rivets, sunk into the plate
    down = -_n(u)
    for j in range(lames):  # lames hanging down the upper arm, each tucked under the one above
        cj = S + down * (0.95 + 0.75 * j) + A * (0.1 - 0.05 * j)
        Aj = _n(A + down * (0.55 + 0.2 * j))
        f.add(ShellCap(cj, r * (0.95 - 0.08 * j), t, Aj, 40), k=0.06)
    f.sub(Sphere(S + A * (r + t * 0.3) + u * 0.6 + w * 0.5, 0.25), k=0.1)  # dent
    return A


def arrow(f, nock, d, length, crude=True, head=True, fletch=True, seed=0):
    """Crude goblin arrow: a slightly kinked shaft, a knapped stone or bent iron head, ragged vanes."""
    from detailed.membrane import Slab
    rng = np.random.default_rng(seed)
    nock, d = np.asarray(nock, float), _n(d)
    r = config.r_haft(0.45)
    kink = _n(np.cross(d, (0.3, 0.2, 1.0))) * (rng.uniform(-0.08, 0.08) if crude else 0.0)
    mid = nock + d * length * 0.5 + kink
    tipb = nock + d * length
    f.add(Cone(nock, mid, r), k=0.04)
    f.add(Cone(mid, tipb, r), k=0.04)
    f.add(Sphere(nock - d * 0.08, r * 1.1), k=0.04)
    up = np.array([0, 0, 1.0]) if abs(d[2]) < 0.9 else np.array([1.0, 0, 0])
    side = _n(np.cross(d, up))
    th = config.fdm_pick(0.7, 1.05)
    if head:
        from detailed.canine import FlatCone
        f.add(Sphere(tipb, r * 1.2), k=0.06)  # binding
        f.add(FlatCone(tipb - d * 0.05, tipb + d * 1.15, 0.58, _tip(0.1), th, side=side, rr=0.22), k=0.05)
    if fletch:
        u = _n(np.cross(side, d))
        for k_ in range(3):
            a = math.radians(90 + 120 * k_ + rng.uniform(-15, 15))
            rad = math.cos(a) * u + math.sin(a) * side
            p0 = nock + d * 0.45 + rad * r * 0.7
            p1 = nock + d * (1.6 + rng.uniform(-0.2, 0.2)) + rad * r * 0.7
            p2 = nock + d * 0.6 + rad * (r + 0.75 + rng.uniform(-0.1, 0.1))
            f.add(Slab(p0, p1, p2, th), k=0.04)
