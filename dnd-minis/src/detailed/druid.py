"""Human Druid (#46), Medium, 25 mm base: a calm, weathered druid standing weight-on-one-leg, a gnarled
staff in his right hand (the head splits into four roots clutching a crystal), a seedling growing from
his open left palm, and a raven perched on his left shoulder.

Head: a weathered face of about forty (cheekbones, straight nose, crow's feet, brow tufts), a short
trimmed beard of strand tubes along the jaw; swept-back hair with two braids hanging from behind the
ears over the collarbones (alternating lobes, wooden and bone beads, tassels) and a third down the back.
Robe: homespun, ending mid-shin with an uneven hem and a split up the left front; bare shins and feet.
Rope belt with a knot and frayed ends, a leather pouch and an herb bundle on the left hip. A short mantle
over the shoulders, hood down and rolled on the back, covered in overlapping leaves in four rows with
feathers along the bottom row, fastened at the throat by a wooden toggle. Earth base.

Realism pass: torso extras (trapezius, neck), muscled arms, legs and a naturalistic head with ears from the
bandit kit (detailed/bandit_kit.py), as on the Human Monk; the old nose, cheekbone and eye edits are dropped.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Sphere
from detailed.biped import grad, lerp, rope_ops, tube
from detailed.canine import _basis, _n
from detailed import bandit_kit as kit
from detailed.folk import Dress, Torus, bare_foot_ops, cloth_noise, herb_bundle_ops
from detailed.human import (Blade, Diff, Inter, Plane, Union, fist_ops, open_hand_ops,
                            solve_pose, surface_ring, torso_ops)
from detailed.wizard_mentor import Crystal

META = {"name": "Human Druid", "diam": 25.0, "size": "M", "height": 31.0, "color": (120, 128, 108)}
TAGS = {"category": "hero", "race": "human", "creature_type": "humanoid", "role": "druid", "weapons": ["staff"],
        "gear": ["crystal", "seedling", "raven", "pouch", "herb bundle", "rope"], "armor": "none",
        "features": ["beard", "braids", "robe", "barefoot"], "pose": "standing"}
INFO = {}
CROWN = 30.9
UP = np.array([0.0, 0.0, 1.0])


def rotz(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def rotx(deg):
    a = math.radians(deg)
    return np.array([[1.0, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]])


fm_ = lambda x, m=1.1: max(x, m) if config.FDM else x


def long_ell(c, long_dir, thin_hint, rl, rw, rt):
    """Ellipsoid with its long radius rl along long_dir, thin radius rt along thin_hint, width rw."""
    return Ellipsoid(c, (rw, rt, rl), _basis(long_dir, thin_hint))


# ------------------------------------------------------------------ pose
def pose(H):
    s = 1.0
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (-0.4, 0.5, 0.0), "pelvis_rot": (0, 4, 0), "chest_rot": (0, -3, 0),
         "head_rot": (4, 0, 12), "head_scale": 1.14,
         "ankle": {1: (2.4, -1.1, za), -1: (-1.7, 0.3, za)},
         "toe": {1: (math.sin(math.radians(15)), -math.cos(math.radians(15)), 0), -1: (-0.17, -0.98, 0)},
         "hand": {1: (3.6, -4.2, H + 15.5), -1: (-4.6, -3.8, H + 17.0)},
         "elbow_pole": {1: (0.7, 0.9, -0.5), -1: (-0.6, 1.0, -0.4)}}
    J0 = solve_pose(p)
    p["pelvis"] = (-0.4, 0.5, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ mantle
def mantle_prim(J):
    """Short shoulder mantle: a rounded shell over the shoulders to mid-upper-arm and mid-back, open at
    the throat. Returns the prim."""
    s, Rc = J["s"], J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc)
    up = Rc @ UP
    fwd = Rc @ np.array([0, -1.0, 0])
    parts = [E((0, 0.3, 1.9), (4.6, 2.5, 1.95)), E((0, 0.2, -0.2), (3.85, 2.7, 2.75)), E((0, 0.8, 0.8), (3.0, 2.2, 2.7))]
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        parts.append(Cone(sh + np.array([0, 0, 0.2]), lerp(sh, el, 0.55), 2.0 * s, 1.7 * s))
    outer = Union(parts, k=0.5 * s)
    m = Inter(outer, Plane(Pc((0, 0, -0.5)), _n(-up + fwd * 0.22)), 0.5 * s)
    v = Cone(Pc((0, -3.7, -1.2)), Pc((0, -2.4, 3.0)), 0.6 * s, 1.2 * s)
    return Diff(m, v, 0.25 * s)


def hem_z(J, y_local):
    """Local-chest z of the mantle hem at local y."""
    return -0.5 - 0.22 * y_local


# ------------------------------------------------------------------ braids
def braid(f, anchors, rng, n=10, beads=True, tassel=True):
    """Braid lying on the surface: anchors = [(origin, target)] ray pairs, interpolated to n lobes."""
    O = np.array([a for a, _b in anchors])
    T = np.array([b for _a, b in anchors])
    ts = np.linspace(0, 1, n)
    ia = np.linspace(0, 1, len(anchors))
    pts = []
    for t in ts:
        o = np.array([np.interp(t, ia, O[:, k]) for k in range(3)])
        tg = np.array([np.interp(t, ia, T[:, k]) for k in range(3)])
        q = f.surface_point(o, tg - o, t_max=float(np.linalg.norm(tg - o)) + 2.5)
        if q is not None:
            pts.append(q)
    if len(pts) < 5:
        return None
    nrm = [grad(f, q) for q in pts]
    centers = [q + nn * 0.22 for q, nn in zip(pts, nrm)]
    for i, (c, nn) in enumerate(zip(centers, nrm)):
        a = centers[min(i + 1, len(centers) - 1)] - centers[max(i - 1, 0)]
        tg = _n(a)
        M = _basis(tg, nn) @ rotz(25 if i % 2 else -25)
        f.add(Ellipsoid(c, (0.62, 0.52, 0.75), M), k=0.12)
    if beads and len(centers) >= 9:
        for i, kind in ((4, "wood"), (6, "bone"), (8, "wood")):
            c, nn = centers[i], nrm[i]
            tg = _n(centers[i + 1] - centers[i - 1])
            if kind == "wood":
                f.add(Sphere(c + nn * 0.12, 0.45), k=0.06)
            else:
                f.add(Cone(c + nn * 0.1 - tg * 0.4, c + nn * 0.1 + tg * 0.4, 0.4), k=0.05)
                f.sub(Cone(c + nn * 0.5 - tg * 0.1, c + nn * 0.5 + tg * 0.1, 0.07), k=0.03) if not config.FDM else None
    if tassel:
        e = centers[-1]
        f.add(Cone(e, e + np.array([0.0, 0.0, -1.0]), config.fdm_pick(0.35, 0.6), config.fdm_pick(config.r_feature(0.25), 0.55)), k=0.1)
    return centers


# ------------------------------------------------------------------ raven
def raven(f, J, seed):
    """Upright raven (about 6 mm) on the left shoulder, facing forward-left."""
    sh = J[("sh", 1)]
    q = f.surface_point(sh + np.array([0.3, 0.0, 0.0]), UP, t_max=8.0)
    if q is None:
        return
    rf = config.r_feature
    th = fm_(0.5, 1.25)
    rv = _n((0.45, -0.85, 0.0))
    side = np.cross(rv, UP)
    side = side if side[0] > 0 else -side
    bd = _n(rv * math.cos(math.radians(55)) + UP * math.sin(math.radians(55)))
    bc = q + bd * 1.05
    MB = _basis(bd, rv)  # columns: side, forward-ish, along the body
    f.add(Ellipsoid(bc, (0.95, 1.0, 1.5), MB), k=0.2)  # body
    hc = bc + bd * 1.6 + rv * 0.15
    f.add(Sphere(hc, 0.85), k=0.25)  # head
    bdh = _n(rv * 0.97 + UP * -0.05)
    f.add(Sphere(hc + bdh * 0.2 + UP * 0.5, 0.5), k=0.3)  # forehead bump
    a0 = hc + bdh * 0.6
    f.add(Cone(a0, a0 + bdh * 1.3 + UP * -0.4, 0.4, rf(0.15)), k=0.1)  # thick hooked beak
    f.add(Cone(a0 + UP * -0.15, a0 + bdh * 0.9 + UP * -0.38, 0.3, rf(0.12)), k=0.08)
    for sx in (-1, 1):
        e = hc + _n(side * sx * 0.9 + bdh * 0.45 + UP * 0.2) * 0.85
        f.add(Sphere(e, 0.16), k=0.03)  # eyes
        f.sub(Sphere(e + _n(e - hc) * 0.2, 0.2), k=0.03)
    for dx in (-0.25, 0.0, 0.25):  # throat feathers
        f.add(Sphere(hc - UP * 0.6 + bdh * 0.4 + side * dx, 0.24), k=0.12)
    # folded wings: three overlapping flat feather layers per side, pointing back and down
    for sx in (-1, 1):
        sdv = side * sx
        for i, ln in enumerate((1.6, 2.0, 2.4)):
            root = bc + bd * (0.7 - 0.35 * i) + sdv * (0.78 + 0.1 * i)
            dw = _n(-bd * 1.0 + sdv * 0.12 - rv * 0.1 * i)
            nw = _n(sdv - dw * (sdv @ dw))
            pts = [root, root + dw * ln * 0.5, root + dw * ln]
            f.add(Blade(pts, config.fdm_pick([0.35, 0.38, 0.12], [0.55, 0.6, 0.45]), th, nw), k=0.1)
    # tail: three overlapping flat feathers fanning slightly, resting on the mantle
    tdir0 = _n(-rv * 1.0 + UP * -0.45)
    for ang in (-10, 0, 10):
        d_ = rotz(ang) @ tdir0
        root = bc - bd * 1.25 + UP * 0.1
        nt = _n(UP - d_ * (UP @ d_))
        f.add(Blade([root, root + d_ * 0.9, root + d_ * 1.8], config.fdm_pick([0.28, 0.4, 0.2], [0.55, 0.6, 0.5]), th, nt), k=0.12)
    # feet gripping the mantle
    for sx in (-1, 1):
        top = bc - bd * 1.0 + side * sx * 0.45
        p = f.surface_point(top - UP * 3.0, UP, t_max=6.0)
        if p is None:
            continue
        nn = grad(f, p)
        f.add(Cone(top, p + nn * 0.05, rf(0.2), rf(0.2)), k=0.1)
        for ang in (-35, 0, 35):
            d = rotz(ang) @ rv
            d = _n(d - nn * (d @ nn))
            f.add(Cone(p + nn * 0.08, p + d * 0.75 + nn * 0.02, rf(0.2), rf(0.17)), k=0.1)
        d = _n(-rv - nn * (-rv @ nn))
        f.add(Cone(p + nn * 0.08, p + d * 0.5, rf(0.2), rf(0.17)), k=0.1)
    return bc, hc


# ------------------------------------------------------------------ model
def build(seed=32):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.103))
    rf, rh_, fm, fp = config.r_feature, config.r_haft, config.fdm_min, config.fdm_pick
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    rng = np.random.default_rng(seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    # ---- body, head
    # realism pass: the bandit kit's torso extras (trapezius, neck), muscled arms and naturalistic head
    # with ears, as on the monk; the kit head has its own nose, cheekbones, sockets, lids and lips, so
    # the druid's old nose, cheekbone and eye edits are dropped and only the weathering stays
    ops = torso_ops(J, belly=0.1, chest_mul=0.95)
    ops += kit.torso_extra_ops(J)
    for sx in (-1, 1):
        ops += kit.arm_ops(J, sx, sleeve=1.0, bare_forearm=True)
    hb, hd, P = kit.head_ops(J, ears=True, hair=None, jaw=1.0)
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    face = []
    for sx in (-1, 1):
        face.append(("sub", E((sx * 0.85, -1.75, -1.05), (0.5, 0.4, 0.35)), 0.3))  # hollow under the cheekbones
        for a in (-25, 5, 32):  # crow's feet
            d = np.array([sx * math.cos(math.radians(a)), 0.3, math.sin(math.radians(a))])
            p0 = np.array([sx * 1.02, -1.92, -0.02])
            face.append(("sub", Cone(P(p0), P(p0 + d * 0.5), 0.05 * hs), 0.03))
        for j in range(4):  # brow tufts
            x0 = 0.15 + 0.3 * j
            face.append(("add", Cone(P((sx * x0, -2.1, 0.45 + 0.04 * j)), P((sx * (x0 + 0.4), -2.1, 0.55 + 0.1 * j)),
                                    rf(0.15 * hs), rf(0.1 * hs)), 0.05))
        face.append(("sub", Cone(P((sx * 0.45, -2.1, -0.95)), P((sx * 0.75, -2.0, -1.55)), 0.045 * hs), 0.03))  # smile line
    for z in (0.95, 1.2):  # faint forehead lines
        pts_ = [P((x, -2.02 + 0.18 * x * x, z + 0.05 * math.cos(x * 3))) for x in np.linspace(-0.8, 0.8, 7)]
        for a_, b_ in zip(pts_[:-1], pts_[1:]):
            face.append(("sub", Cone(a_, b_, 0.045 * hs), 0.03))
    upH = Rh @ UP
    fwdH = Rh @ np.array([0, -1.0, 0])
    cap = Union([E((0, 0.28, 0.2), (2.28, 2.55, 2.45)), E((0, 0.9, -0.9), (2.0, 1.55, 1.9))], k=0.5 * hs)
    cap = Inter(cap, Plane(P((0, -1.45, 0.85)), _n(fwdH * 0.8 - upH * 0.6)), 0.2 * hs)  # hairline
    cap = Inter(cap, Plane(P((0, 0.6, -0.35)), _n(-upH + fwdH * 0.3)), 0.15 * hs)  # lower edge: above the ears, down at the nape
    hair = [("add", cap, 0.3)]
    # ---- robe
    pel = J["pelvis"]
    waist = pel + Rp @ (np.array([0, 0, 1.3]) * s)
    zb = H + 5.0
    robe = Dress((pel[0], pel[1] - 0.05, 0), 3.2 * s, 2.6 * s, waist[2] + 0.6, zb, flare=0.25, folds=(0.26, 12),
                 hem_amp=0.25, bead=config.fdm_pick(0.45, 0.7), seed=seed, back_bulge=0.4)
    mant = mantle_prim(J)
    # ---- right hand and staff
    rh = J[("hand", -1)]
    B = np.array([-6.0, -4.6, H - 0.2])
    sd = _n(rh - B)
    r_foot, r_top = rh_(0.7), rh_(0.55)
    rs = r_top
    T = B + sd * ((J["crown"][2] + 1.0 - B[2]) / sd[2])
    fb_r, fd_r = fist_ops(rh, sd, (-0.8, 0.45, 0.2), s=s * 0.95, rh=(r_foot + r_top) / 2)
    lh = J[("hand", 1)]
    hand_l = open_hand_ops(lh, (0.1, -1.0, 0.25), (0, 0, 1.0), s=s * 1.0)
    allops = ops + hb + hd + face + hair + [("add", robe, 0), ("add", mant, 0)] + fb_r + hand_l
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = H - 1.0
    hi[2] = max(hi[2], T[2] + 6.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    f.apply(robe, "add", 0.8)
    # split up the left front: a narrow wedge from the hem to the knee over the forward-left shin
    kn, an = J[("knee", 1)], J[("ankle", 1)]
    zk = kn[2] - 0.2

    def slit(X, Y, Z):
        t = np.clip((kn[2] - Z) / (kn[2] - an[2]), 0.0, 1.0)
        cx = kn[0] + (an[0] - kn[0]) * t
        cy = kn[1] + (an[1] - kn[1]) * t
        w = 0.6 * np.clip((zk - Z) / (zk - zb), 0.0, 1.0)  # half width: 0.6 at the hem, 0 at the knee
        return np.maximum(np.maximum(np.abs(X - cx) - w, (Z - zk)), np.maximum(zb - 0.6 - Z, Y - (cy + 0.3)))
    f.apply(Func(slit, (kn[0] - 2, kn[1] - 6, zb - 1.5), (kn[0] + 3, kn[1] + 3, zk + 0.5)), "sub", 0.1)
    # legs below the robe, bare skin
    for sx in (-1, 1):
        for op, q, k in kit.leg_ops(J, sx, trouser=1.0):
            f.apply(q, op, k)
        body, det = bare_foot_ops(J[("ankle", sx)], J[("toe", sx)], g, s=s)
        for op, q, k in body + det:
            f.apply(q, op, k)
    # sleeves rolled up: a roll near the forearm
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        f.add(Torus(lerp(el, wr, 0.2), ax, 0.88 * s, rf(0.3)), k=0.2)
    cloth_noise(f, J, seed, amp=0.05, cell=1.4, keep_clear=[(J["head"], 3.0 * hs)])
    # ---- mantle
    f.apply(mant, "add", 0.35)
    # ---- head details
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face:
        f.apply(q, op, k)
    for op, q, k in hair:
        f.apply(q, op, k)
    if not config.FDM:  # shallow strand grooves running front to back
        for xs in np.linspace(-1.9, 1.9, 12):
            pts_ = []
            for y in np.linspace(-1.3, 2.0, 7):
                dl = np.array([xs, 0.0, 2.2])
                q = f.surface_point(P((0, y, 0.0)), Rh @ _n(dl), t_max=5.0)
                if q is not None:
                    pts_.append(q + _n(Rh @ _n(dl)) * 0.04)
            for a_, b_ in zip(pts_[:-1], pts_[1:]):
                if np.linalg.norm(b_ - a_) < 1.2:
                    f.sub(Cone(a_, b_, 0.1), k=0.05)
    # ---- short trimmed beard
    for q_, r_ in (((0, -1.5, -2.25), (0.95, 0.8, 0.65)), ((0, -0.7, -2.3), (1.3, 1.2, 0.85)),
                   ((1.0, -1.0, -1.55), (0.55, 0.9, 0.75)), ((-1.0, -1.0, -1.55), (0.55, 0.9, 0.75)),
                   ((1.35, -0.2, -0.95), (0.4, 0.8, 0.8)), ((-1.35, -0.2, -0.95), (0.4, 0.8, 0.8)),
                   ((0.0, -1.55, -1.1), (0.7, 0.4, 0.25))):
        f.add(E(q_, r_), k=0.4)
    ctr = P((0, -0.7, -1.5))
    for j, a in enumerate(np.linspace(-1.25, 1.25, 11)):
        pts = []
        for e in (-0.25, -0.75, -1.25):
            dl = np.array([math.sin(a) * 1.1, -math.cos(a), e])
            q = f.surface_point(ctr, Rh @ _n(dl), t_max=4.5)
            if q is not None:
                pts.append(q - _n(Rh @ _n(dl)) * 0.06)
        if len(pts) == 3:
            tube(f, pts, [fp(0.26, 0.5), fp(0.25, 0.5), fp(0.22, 0.5)], k=fp(0.12, 0.25))
    # ---- hood folded on the upper back, two blended ellipsoids with a fold groove
    hq = f.surface_point(Pc((0, 0.4, 1.5)), Rc @ np.array([0, 1.0, 0.0]), t_max=8.0)
    hood_c = None
    if hq is not None:
        bk = Rc @ np.array([0, 1.0, 0.0])
        Mh = Rc
        hood_c = hq
        f.add(Ellipsoid(hq + bk * 0.25 + UP * 0.35, np.array([2.5, 1.4, 1.5]), Mh), k=0.5)
        f.add(Ellipsoid(hq + bk * 0.45 - UP * 0.95, np.array([2.3, 1.3, 1.1]), Mh @ rotz(8)), k=0.5)
        f.sub(Cone(hq + bk * 1.7 + Rc @ np.array([-2.4, 0, -0.35]), hq + bk * 1.75 + Rc @ np.array([2.4, 0, -0.15]), 0.14), k=0.1)
    # ---- leaves on the mantle: four staggered rows, feathers in the bottom row
    ravsite = None
    shq = f.surface_point(J[("sh", 1)] + np.array([0.3, 0, 0]), UP, t_max=8.0)
    if shq is not None:
        ravsite = shq
    leaves = 0
    for row in range(3):
        n_row = fp(16, 10)
        sc = fp(1.0, 1.3)
        step = (2 * math.pi - 2 * math.radians(26)) / n_row
        for j in range(n_row):
            phi = math.radians(26) + step * (j + 0.5 * (row % 2)) + rng.normal(0, 0.03)
            dloc = np.array([math.sin(phi), -math.cos(phi), 0.0])
            yl = 0.2 - 3.3 * math.cos(phi)
            zl = hem_z(J, yl) + 0.75 + 0.9 * row
            o = Pc((0, 0.3, zl))
            q = f.surface_point(o, Rc @ dloc, t_max=9.0)
            if q is None or abs(mant(*q)) > 0.3:
                continue
            nrm = grad(f, q)
            dn = -UP + nrm * (UP @ nrm)
            if np.linalg.norm(dn) < 0.35:
                continue
            dn = _n(dn)
            if hood_c is not None and np.linalg.norm(q - hood_c) < 2.4:
                continue
            if ravsite is not None and np.linalg.norm(q - ravsite) < 2.0:
                continue
            tl = math.radians(fp(11, 5))
            dd = dn * math.cos(tl) + nrm * math.sin(tl)
            p0 = q - nrm * fp(0.05, 0.25)
            if row == 0 and j % 3 == 2:  # feather
                Ln = 2.0 * sc
                pts_ = [p0, p0 + dd * Ln * 0.5, p0 + dd * Ln]
                f.add(Blade(pts_, np.array(fp([0.16, 0.36, 0.1], [0.3, 0.45, 0.35])) * sc, fm(0.6, 1.35), nrm), k=0.05)
                f.add(Cone(p0 + nrm * 0.05, pts_[2] + nrm * 0.05, rf(0.12), rf(0.12)), k=0.04)  # raised shaft
            else:
                Ln = 1.6 * sc
                pts_ = [p0, p0 + dd * Ln * 0.5, p0 + dd * Ln]
                f.add(Blade(pts_, np.array(fp([0.2, 0.52, 0.12], [0.35, 0.6, 0.4])) * sc, fm(0.5, 1.35), nrm), k=0.05)
            leaves += 1
    INFO["leaves"] = leaves
    # ---- toggle and cord loop at the throat
    tq = f.surface_point(Pc((0.0, 0.0, -0.2)), Rc @ np.array([0, -1.0, 0.0]), t_max=8.0)
    if tq is not None:
        sdv = Rc @ np.array([1.0, 0, 0])
        tc_ = tq + (Rc @ np.array([0, -1.0, 0])) * 0.25
        f.add(Cone(tc_ - sdv * 0.7, tc_ + sdv * 0.7, 0.35), k=0.1)  # wooden toggle
        f.add(Sphere(tc_ + sdv * 0.72, 0.38), k=0.06)
        f.add(Torus(tc_ - sdv * 0.45, sdv, 0.5, rf(0.15)), k=0.06)  # cord loop
    # ---- rope belt, knot, ends
    axis_p, fwd_p = Rp @ UP, Rp @ np.array([0, -1.0, 0])
    belt = surface_ring(f, waist, axis_p, fwd_p, 0.3, n=44, out=0.15)
    if belt:
        for op, q, k in rope_ops(belt + [belt[0]], fp(0.4, 0.62)):
            f.apply(q, op, k)
    kd = Rp @ _n((-0.55, -1.0, 0))
    kq = f.surface_point(waist, kd, t_max=9.0)
    if kq is not None:
        kc = kq + kd * 0.2
        Mk = _basis(kd, UP)
        f.add(Ellipsoid(kc, (0.75, 0.35, 0.4), Mk @ rotz(35)), k=0.1)
        f.add(Ellipsoid(kc, (0.75, 0.35, 0.4), Mk @ rotz(-35)), k=0.1)
        for ox, ln in ((-0.3, 4.5), (0.35, 3.5)):
            pts_ = [kc]
            for dz in np.linspace(0.8, ln, 6):
                o = waist - np.array([0, 0, dz]) + Rp @ np.array([ox, 0, 0])
                q2 = f.surface_point(o + Rp @ np.array([0, 0.3, 0]), _n(kd + Rp @ np.array([ox * 0.4, 0, 0])), t_max=10.0)
                if q2 is not None:
                    pts_.append(q2 + grad(f, q2) * 0.28)
            if len(pts_) > 2:
                for op, q, k in rope_ops(pts_, fp(0.38, 0.6)):
                    f.apply(q, op, k)
                e = pts_[-1]
                for t_ in (-0.3, 0.0, 0.3):  # frayed tip
                    f.add(Cone(e, e + np.array([t_ * 0.6, 0.1 * abs(t_), -0.8]), rf(0.18), rf(0.15)), k=0.05)
    # ---- pouch and herb bundle on the left hip
    dh = Rp @ _n((1.0, -0.2, 0))
    pz = waist[2] - 1.45
    qp = f.surface_point(np.array([pel[0], pel[1] - 0.05, pz]), dh, t_max=10.0)
    if qp is not None:
        nn = grad(f, qp)
        Mp = _basis(nn, UP)  # a=side, b=up, c=normal
        c = qp + nn * 0.4
        f.add(Ellipsoid(c, (0.7, 0.85, 0.5), Mp), k=0.2)  # leather pouch
        f.add(Ellipsoid(c + UP * 0.45 + nn * 0.1, (0.72, 0.4, 0.5), Mp @ rotx(-18)), k=0.12)  # flap
        f.add(Torus(c + UP * 0.55 - nn * 0.0, _n(UP + nn * 0.2), 0.45, rf(0.15)), k=0.06)  # drawstring
        f.add(Cone(c + UP * 1.35, c + UP * 0.6 + nn * 0.1, rf(0.15), rf(0.15)), k=0.08)  # cord to the rope
    dh2 = Rp @ _n((0.72, -0.7, 0))
    qb = f.surface_point(np.array([pel[0], pel[1] - 0.05, waist[2] - 0.7]), dh2, t_max=10.0)
    if qb is not None:
        nb = grad(f, qb)
        top = qb + nb * 0.35
        down = _n(np.array([0, 0, -1.0]) + nb * 0.3)
        for op, q, k in herb_bundle_ops(top, down, s=0.8, n=6, length=2.4, seed=seed):
            f.apply(q, op, k)
        f.add(Torus(top + down * 0.5, down, 0.34, rf(0.14)), k=0.04)  # tie band
        f.add(Cone(top + UP * 0.7, top + down * 0.2, rf(0.15), rf(0.15)), k=0.06)
    # ---- braids: two from behind the ears over the collarbones, one down the back
    for sx in (-1, 1):
        anchors = [
            (P((0, 0.6, -1.0)), P((sx * 2.3, 0.8, -1.2))),
            (Pc((sx * 1.0, 0.3, 0.5)), Pc((sx * 2.4, 0.2, 3.6))),
            (Pc((sx * 0.8, 0.0, 0.8)), Pc((sx * 2.6, -2.3, 3.2))),
            (Pc((sx * 0.8, 0.0, 0.3)), Pc((sx * 2.3, -3.4, 1.4))),
            (Pc((sx * 0.8, 0.0, -0.3)), Pc((sx * 1.9, -3.6, 0.0))),
            (Pc((sx * 0.6, 0.0, -0.7)), Pc((sx * 1.55, -3.6, -1.1))),
        ]
        braid(f, anchors, rng, n=10)
    back = [(Pc((0, 0.3, 3.2)), Pc((0, 5.0, 3.2))), (Pc((0.3, 0.3, 2.0)), Pc((0.3, 5.0, 2.0))),
            (Pc((0.0, 0.3, 0.5)), Pc((0.0, 5.0, 0.5))), (Pc((0.2, 0.3, -1.0)), Pc((0.2, 5.0, -1.0)))]
    braid(f, back, rng, n=10)
    # ---- seedling in the left palm
    pn = _n(np.array([0, 0, 1.0]))
    sb = lh + pn * 0.35
    st = sb + pn * 2.4 + np.array([0.0, -0.05, 0.0])
    f.add(Cone(sb - pn * 0.2, st, rf(0.3), rf(0.3)), k=0.1)
    for sx in (-1, 1):
        ld = _n(np.array([sx * 0.9, -0.2, 0.4]))
        nl = _n(UP - ld * (UP @ ld))
        f.add(Blade([st - ld * 0.1, st + ld * 0.8, st + ld * 1.8], fp([0.2, 0.45, 0.06], [0.55, 0.7, 0.5]), fp(0.64, 1.25), nl), k=0.1)
    # ---- staff
    L = float(np.linalg.norm(T - B))
    uu = _n(np.cross(sd, (0.3, 0.6, 0.1)))
    vv = np.cross(sd, uu)
    t_h = float(np.linalg.norm(rh - B)) / L
    shaft = []
    for t in np.linspace(0, 1, 26):
        env = min(1.0, t * L / 2.0) * float(np.clip(abs(t - t_h) * L / 2.5, 0.0, 1.0)) * min(1.0, (1 - t) * L / 1.5)
        wob = 0.25 * env * (math.sin(t * 9.0 + 0.4) * uu + math.cos(t * 7.0 + 1.1) * vv)
        shaft.append(B + sd * (t * L) + wob)
    rr_ = [r_foot + (r_top - r_foot) * i / (len(shaft) - 1) for i in range(len(shaft))]
    tube(f, shaft, rr_, k=0.05)
    for t_ in (0.14, 0.3, 0.7, 0.8, 0.9):  # subtle swellings
        i = int(round(t_ * (len(shaft) - 1)))
        r0 = rr_[i] * 1.15
        f.add(Ellipsoid(shaft[i], (r0, r0, r0 * 2.5), _basis(sd, uu)), k=0.3)
    if not config.FDM:  # spiral bark groove on the upper half
        for i in range(120):
            t = 0.5 + 0.42 * i / 119
            a = i * 0.42
            j = min(int(t * (len(shaft) - 1)), len(shaft) - 1)
            f.sub(Sphere(shaft[j] + (uu * math.cos(a) + vv * math.sin(a)) * rr_[j] * 0.98, 0.12), k=0.03)
    Tt = shaft[-1]
    cr = Tt + sd * 1.9
    f.add(Ellipsoid(Tt, (rs * 1.5, rs * 1.5, rs * 1.3), _basis(sd, uu)), k=0.2)
    f.add(Crystal(cr, sd, fp(0.7, 0.95), 1.2, 1.5, alpha=58, spin=10), k=0.03)
    twig_sites = []
    for k_ in range(4):  # four roots twisting round the crystal
        a0 = k_ * math.pi / 2 + 0.4
        path, rrs = [], []
        for t in np.linspace(0, 1, 10):
            rho = float(np.interp(t, [0, 0.3, 0.75, 1.0], [0.4, 0.98, 0.98, 0.6])) + fp(0.0, 0.25)
            a = a0 + 2.3 * t + 0.1 * math.sin(t * 9 + k_)
            z = float(np.interp(t, [0, 1], [-0.3, 3.35]))
            pt = Tt + sd * z + (uu * math.cos(a) + vv * math.sin(a)) * rho
            path.append(pt)
            rrs.append(max(rs * 0.8, fp(0, 0.65)) * (1 - t) + fp(0.3, 0.65) * t)
            twig_sites.append((pt, (uu * math.cos(a) + vv * math.sin(a)), t))
        tube(f, path, rrs, k=0.1)
    leaf_t = fp(0.62, 1.2)
    for idx, (k_, t_) in enumerate(((0, 0.2), (1, 0.5), (2, 0.75), (3, 0.3), (0, 0.85), (2, 0.4))):
        pt, rd, _t = twig_sites[k_ * 10 + int(t_ * 9)]
        dd = _n(rd * 0.9 + sd * 0.7 + 0.2 * np.cross(sd, rd))
        f.add(Cone(pt, pt + dd * 0.7, fp(0.3, 0.5), fp(0.3, 0.5)), k=0.08)  # twig stub
        f.add(long_ell(pt + dd * 1.35, dd, rd, fp(0.8, 1.0), fp(0.4, 0.6), leaf_t), k=0.08)
    for t_, sg in ((t_h + 0.045, -1), (t_h - 0.06, 1)):  # leaves near the hand
        i = int(round(t_ * (len(shaft) - 1)))
        dd = _n(np.array([-0.8 * sg, -0.3, 0.6]))
        f.add(Cone(shaft[i], shaft[i] + dd * 0.6, rf(0.15), rf(0.15)), k=0.08)
        f.add(long_ell(shaft[i] + dd * 1.2, dd, UP, 0.8, 0.4, leaf_t), k=0.08)
    # ---- hands
    for op, q, k in fb_r + fd_r + hand_l:
        f.apply(q, op, k)
    # ---- raven (after everything on the shoulder)
    raven(f, J, seed)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/druid.py",
#  "items": [
#   {"id": "detail:human_druid", "name": "Human Druid", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/human_druid.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["barefoot", "beard", "braids", "robe"],
#     "gear": ["crystal", "herb bundle", "pouch", "raven", "rope", "seedling"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["druid"],
#     "weapons": ["staff"]}}
#  ]}
# ///
