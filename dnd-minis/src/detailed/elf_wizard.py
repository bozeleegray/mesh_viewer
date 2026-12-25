"""Elf Wizard (#21), Medium, 25 mm base: a slender elven wizard standing tall, a carved staff planted
beside the right foot in the right hand, the left hand held out, palm up and fingers spread, a glowing
orb floating above it on spiralling wisps of energy, the head turned to look at it.

Head: an elven face (high cheekbones, almond eyes under fine arched brows, a narrow straight nose, a
small mouth, a narrow, pointed chin), long leaf-shaped ears that sweep back out of the hair; long hair
falling from under the hat in strand groups, two groups over each shoulder down the chest and five down
the back. Hat: a wide, soft brim and a tall pointed crown that rises straight, then bends back and to
the side and droops at the tip, with soft creases on the inside of the bends, a hat band and a crescent
pin. Robe: a long robe with tubular folds that pool on the floor, a standing collar, an embroidered band
above the hem (a raised band following the folds with a running pattern of lozenges and dots between two
border lines), wide bell sleeves with turned cuffs and hanging drapes, a wide sash knotted at the left
hip with two long fringed tails. Staff: a gnarled shaft with knots (bulges with ringed scars), a carved
spiral band below the hand, five roots twisting up at the head to cradle a hexagonal crystal. Orb: a
sphere with swirling grooves, joined to the palm by three spiralling wisps. Pointed slippers peek out
under the hem. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostril wings, lips) refined
into a finer elven face: high cheekbones over soft hollows, a narrow pointed chin, a slim nose bridge,
finely arched brows; the long leaf ears kept (their inner fold no longer punches through). Hair: a
strand-clump scalp under the hat, locks behind the ears, and one curtain of hair from under the brim over
the nape and the back of the mantle, parted at the bottom into five rounded-pointed locks of different
lengths, with strand grooves and deeper partings; a single fine braid falls from behind the left ear over
the shoulder onto the mantle, tied off above a short tuft. The candle-drip strand tubes with blob ends are
gone. A shoulder mantle (open at the throat in a narrow V, longer at the back, a rolled, stitched hem,
drape grooves) replaces the standing collar, with the robe's rolled neckline in the V; the shoulders are no
longer ball joints. The balloon arms become bell sleeves (a sleeve cap, a bell whose underside hangs below
the forearm, diagonal drape folds, a hollow mouth with a rolled, stitched hem) with the thin wrist and hand
coming out of it. The tube robe becomes a robe with irregular folds of different widths, a bodice eased
over the chest with soft folds, gathers under the sash and a hem pooling on the floor, lifted over the
slippers; the embroidered band follows it (two raised borders, engraved lozenges and dots). Sash: shorter,
flat tails with a cut fringe (no hanging fringe tubes); a flap pouch with a toggle on the right hip and a
spell book hung on a strap at the back right. Hat: a thinner, more drooping brim with a rolled edge.
Staff: bark grooves on the upper shaft and a leather binding below the hand. Base: a cluster of three
quartz crystals on a stone and two fallen leaves. FDM leaves off the lids (kit), brows, hair and braid
grooves, mantle and sleeve stitches, bodice folds, robe gathers, band pattern, sash fringe, bark grooves
and leaf veins, makes the spell book a closed block, and thickens the brim (1.0 mm), hair, sleeve walls
and hems.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere
from detailed.arms import first_hit
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise, hair_clumps
from detailed.human import add_strap, arm_ops, fist_ops, open_hand_ops, solve_pose, surface_ring, torso_ops
from detailed.tailor import band_panel, groove_line, shell_panel, streak_texture, surface_path
from detailed.dwarf import braid
from detailed.human import Diff, Inter, Plane, Union
from detailed.wizard_mentor import UP, Crystal, Robe, book, make_sleeves, mantle_details

META = {"name": "Elf Wizard", "diam": 25.0, "size": "M", "height": 32.0, "color": (134, 130, 146)}
TAGS = {"category": "hero", "race": "elf", "creature_type": "humanoid", "role": "wizard", "weapons": ["staff"],
        "gear": ["orb", "crystal", "sash", "pouch", "spell book", "crystals", "leaves"], "armor": "none",
        "features": ["wizard hat", "long hair", "pointed ears", "robe", "mantle", "magic effect"], "pose": "standing"}
INFO = {}
CROWN = 32.0
STAFF_B = (-5.7, -2.6)


def pose(H):
    s = 1.06
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "head_scale": 1.08, "pelvis": (0.0, 0.4, 0.0), "pelvis_rot": (0, 0, 6), "chest_rot": (-3, 0, -6),
         "head_rot": (1, 0, 16),
         "ankle": {1: (1.5, -1.6, za), -1: (-1.6, 0.9, za)},
         "toe": {1: (0.35, -1.0, 0), -1: (-0.3, -1.0, 0)},
         "hand": {1: (3.3, -5.3, H + 20.6), -1: (-4.7, -3.0, H + 17.6)},
         "elbow_pole": {1: (1.0, 0.4, -1.0), -1: (-0.6, 0.8, -0.6)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.4, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ head
def face_ops(J, P):
    """Fine elven features over the naturalistic head: high cheekbones over hollow cheeks, a narrow pointed
    chin, a slim nose bridge, arched brows; and long leaf ears. Returns (face ops, ear ops)."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Sphere(P((0, -1.95, -2.08)), 0.36 * s), 0.3),  # narrow pointed chin
           ("add", Cone(P((0, -2.2, 0.25)), P((0, -2.5, -0.55)), 0.17 * s, 0.2 * s), 0.1)]  # slim, straight bridge
    for sx in (-1, 1):
        ops.append(("add", E((sx * 1.02, -1.62, -0.32), (0.5, 0.42, 0.26)), 0.22))  # high cheekbones
        ops.append(("sub", E((sx * 1.0, -2.0, -1.0), (0.3, 0.18, 0.32)), 0.25))  # soft hollow under the cheekbone
        if not config.FDM:  # finely arched brows
            br = [P((sx * x, -2.17 + 0.12 * x * x, 0.47 + 0.2 * math.sin(math.pi * min(x / 1.15, 1.0)))) for x in np.linspace(0.2, 1.15, 5)]
            for a_, b_ in zip(br[:-1], br[1:]):
                ops.append(("add", Cone(a_, b_, 0.085 * s), 0.04))
    ears = []
    for sx in (-1, 1):
        base = P((sx * 1.9, 0.2, -0.35))
        tip = P((sx * 2.95, 1.05, 0.3))
        mid = lerp(base, tip, 0.45) + J["Rh"] @ np.array([sx * 0.15, 0, 0.0]) * s
        nrm = _n(J["Rh"] @ np.array([sx * 1.0, -0.25, 0.1]))
        M = _basis(nrm, tip - base)  # columns: across, along, normal
        ears.append(("add", Ellipsoid(lerp(base, tip, 0.42), np.array([0.62 * s, 1.15 * s, config.fdm_pick(0.34, 0.5)]),
                                      np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), 0.15))
        ears.append(("add", Cone(base, mid, 0.5 * s, 0.42 * s), 0.12))
        ears.append(("add", Cone(mid, tip, 0.48 * s, rf(0.16)), 0.15))
        if not config.FDM:
            ears.append(("sub", Ellipsoid(lerp(base, mid, 0.55) + nrm * 0.36, np.array([0.28, 0.5, 0.1]) * s,
                                          np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), 0.08))  # inner fold
    return ops, ears


def hat_ops(J, P):
    """Wide soft brim, tall crown that bends back and to the side, creases, band, crescent pin."""
    s, R = J["hs"], J["Rh"]
    up = R @ np.array([0, 0, 1.0])
    base = P((0, 0.3, 1.4))
    rf = config.r_feature
    ops = []
    Rb, tb = 3.6 * s, config.fdm_pick(0.66, 1.0)  # thinner sheet, a rolled edge carries the rim
    rb = config.fdm_pick(0.34, 0.55)
    u, v = R @ np.array([1.0, 0, 0]), R @ np.array([0, 1.0, 0])

    def brim(X, Y, Z):
        dx, dy, dz = X - base[0], Y - base[1], Z - base[2]
        lu = dx * u[0] + dy * u[1] + dz * u[2]
        lv = dx * v[0] + dy * v[1] + dz * v[2]
        lz = dx * up[0] + dy * up[1] + dz * up[2]
        r = np.sqrt(lu * lu + lv * lv)
        th = np.arctan2(lu, -lv)
        rr = np.maximum(r - 1.8 * s, 0)
        droop = (0.17 + 0.07 * np.cos(2 * th) + 0.05 * np.sin(3 * th + 0.9) - 0.07 * np.cos(th)) * rr ** 1.5
        hz = -droop + 0.06 * np.sin(5 * th + 0.4) * rr
        rim = Rb * (1 + 0.03 * np.sin(4 * th + 0.5) + 0.015 * np.sin(7 * th))
        d_sheet = np.abs(lz - hz) / 1.3 - tb / 2
        d_r = r - rim
        q = 0.3 * tb
        q0, q1 = d_sheet + q, d_r + q
        d = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - q
        bead = np.sqrt((r - rim + rb * 0.9) ** 2 + ((lz - hz) / 1.2) ** 2) - rb  # rolled edge
        return np.minimum(d, bead)
    e = Rb + 2.5
    ops.append(("add", Func(brim, base - e, base + e), 0.15))
    pts, rs = [], []
    L = 11.0
    for t in np.r_[0.0, 0.3, 0.5, np.linspace(0.58, 1, 8)]:
        kink = max(t - 0.5, 0.0) / 0.5
        bend = R @ np.array([-1.8 * kink ** 1.5, 3.6 * kink ** 1.3, 0.0])
        sag = -up * 3.6 * kink ** 2.4
        pts.append(base + up * (L * t) + bend + sag)
        rs.append(max(2.15 * s * (1 - t) ** 1.05, rf(0.32)))
    for i in range(len(pts) - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.05))
    ops.append(("add", Sphere(pts[-1], rf(0.36)), 0.15))
    for i, j in ((3, 0.2), (5, 0.9), (7, 0.4)):
        ax = _n(pts[i + 1] - pts[i - 1])
        M = _basis(ax, R @ np.array([0, -1.0, 0]))
        ring = []
        for a in np.linspace(-1.0, 1.0, 7):
            dirv = math.cos(a) * -M[:, 1] + math.sin(a) * M[:, 0]
            ring.append(pts[i] + ax * 0.12 * math.cos(2 * a + j) + dirv * rs[i] * 0.97)
        for a_, b_ in zip(ring[:-1], ring[1:]):
            ops.append(("sub", Cone(a_, b_, 0.11 + 0.03 * j), 0.12))
    ops.append(("add", Cone(base + up * 0.4, base + up * 1.05, rs[0] * 0.98 + 0.22, rs[0] * 0.95 + 0.22), 0.08))  # band
    # crescent pin on the band, front left
    fwd = R @ np.array([0, -1.0, 0])
    side = R @ np.array([1.0, 0, 0])
    pc = base + up * 0.72 + _n(fwd + side * 0.6) * (rs[0] + 0.3)
    nrm = _n(fwd + side * 0.6)
    M = _basis(nrm, up)
    cres = [pc + (M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)) * 0.55 for a in np.linspace(0.6, 2 * math.pi - 0.6, 9)]
    for i in range(len(cres) - 1):
        w = 0.16 + 0.12 * math.sin(math.pi * (i + 0.5) / (len(cres) - 1))
        ops.append(("add", Cone(cres[i], cres[i + 1], rf(w)), 0.05))
    return ops, pts[-1]


def mantle(J):
    """Shoulder mantle, open at the throat in a narrow V, longer at the back (no hood: the hair falls over it)."""
    s, Rc = J["s"], J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc)
    up = Rc @ np.array([0, 0, 1.0])
    fwd = Rc @ np.array([0, -1.0, 0])
    outer = Union([E((0, 0.2, 1.55), (5.2, 3.1, 2.4)), E((0, 1.3, 0.1), (4.2, 2.5, 2.85))], k=0.8 * s)
    m = Inter(outer, Plane(Pc((0, 0, 0.1)), -_n(up - fwd * 0.42)), 0.12)
    v = Cone(Pc((0, -3.6, -1.2)), Pc((0, -2.7, 2.6)), 0.15 * s, 0.75 * s)
    return Diff(m, v, 0.2 * s), Pc, up, fwd


def lock(f, pts, w0, w1, t, k=0.1):
    """A flat lock of hair grown t out of the current surface along surface points pts, its width tapering
    from w0 at the root to w1 at a rounded, pointed tip (the root end cut square)."""
    P0 = np.asarray(pts, float)
    A, B = P0[:-1], P0[1:]
    AB = B - A
    L2 = np.maximum((AB * AB).sum(1), 1e-9)
    seg = np.sqrt(L2)
    cum = np.r_[0.0, np.cumsum(seg)]
    Ltot = cum[-1]
    d_first = _n(P0[0] - P0[1])

    def region(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.full(X.shape, 1e3)
        u = np.zeros(X.shape)
        for i, (a, ab, l2) in enumerate(zip(A, AB, L2)):
            tt = np.clip(((X - a[0]) * ab[0] + (Y - a[1]) * ab[1] + (Z - a[2]) * ab[2]) / l2, 0.0, 1.0)
            di = np.sqrt((X - a[0] - ab[0] * tt) ** 2 + (Y - a[1] - ab[1] * tt) ** 2 + (Z - a[2] - ab[2] * tt) ** 2)
            m = di < d
            d = np.where(m, di, d)
            u = np.where(m, (cum[i] + tt * seg[i]) / Ltot, u)
        w = w0 + (w1 - w0) * u ** 1.4
        d = d - 0.5 * w
        p, dn = P0[0], d_first
        return np.maximum(d, (X - p[0]) * dn[0] + (Y - p[1]) * dn[1] + (Z - p[2]) * dn[2])

    lo, hi = P0.min(0) - w0 - t - 0.5, P0.max(0) + w0 + t + 0.5
    shell_panel(f, t, region, lo, hi, k=k)


def pouch(f, q, n, up, s):
    """Flap pouch hung on the sash at surface point q (normal n)."""
    rf = config.r_feature
    M = _basis(n, up)  # columns: side, up, out
    c = q + n * 0.55 - up * 1.3
    f.add(Ellipsoid(c, np.array([0.95, 1.1, 0.6]) * s, np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), k=0.2)
    f.add(Box(c + n * 0.35 + up * 0.45, (1.0 * s, 0.55 * s, config.fdm_pick(0.3, 0.5)), 0.25,
              np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), k=0.12)  # flap
    f.add(Cone(c + n * 0.7 - up * 0.05 - M[:, 0] * 0.35, c + n * 0.7 - up * 0.05 + M[:, 0] * 0.35, rf(0.2)), k=0.04)  # toggle
    f.add(Cone(q + n * 0.15, c + up * 0.8 + n * 0.25, config.fdm_pick(0.3, 0.45)), k=0.1)  # loop over the sash


def base_props(f, H, seed):
    """Three quartz crystals in a cluster and two fallen leaves."""
    rf = config.r_feature
    cc = np.array([6.6, 5.6, H - 0.15])
    f.add(Ellipsoid(cc + UP * 0.1, (1.5, 1.2, 0.5)), k=0.2)  # rock they grow from
    for d, ln, r in (((0.1, 0.0, 1.0), 2.4, 0.62), ((0.6, 0.35, 0.75), 1.6, 0.48), ((-0.55, -0.2, 0.8), 1.3, 0.45)):
        dd = _n(d)
        f.add(Crystal(cc + UP * 0.3 + dd * 0.25, dd, config.fdm_pick(r, max(r, 0.6)), ln * 0.75, ln, alpha=30, spin=12), k=0.03)
    for (x, y, yaw, sz) in ((5.2, -8.0, 30, 1.0), (7.4, -6.2, -50, 0.8)):
        fw = np.array([math.cos(math.radians(yaw)), math.sin(math.radians(yaw)), 0.0])
        c = np.array([x, y, H + 0.05])
        lt = config.fdm_pick(0.7, 0.9)
        f.add(Ellipsoid(c + UP * (lt * 0.4), np.array([0.85 * sz, 1.7 * sz, lt / 2]), np.stack([np.cross(fw, UP), fw, UP], 1)), k=0.1)
        f.add(Cone(c - fw * 1.6 * sz + UP * 0.2, c - fw * 2.3 * sz + UP * 0.25, rf(0.15)), k=0.03)  # stalk
        if not config.FDM:
            f.sub(Cone(c - fw * 1.5 * sz + UP * lt * 0.85, c + fw * 1.5 * sz + UP * lt * 0.85, 0.06), k=0.02)  # midrib
            for t_ in (-0.8, -0.2, 0.4):
                for sg in (-1, 1):
                    q0 = c + fw * t_ * sz + UP * lt * 0.85
                    f.sub(Cone(q0, q0 + (fw * 0.45 + np.cross(fw, UP) * sg * 0.6) * sz, 0.045), k=0.02)


# ------------------------------------------------------------------ model
def build(seed=21):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.11)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    # torso without the ball deltoids (the mantle and sleeve caps shape the shoulders)
    ops = [o for o in torso_ops(J, belly=0.0, chest_mul=0.88)
           if not (isinstance(o[1], Sphere) and any(np.allclose(o[1].c, J[("sh", sx)]) for sx in (-1, 1)))]
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.78)
    hb, hd, P = natural_head_ops(J, hair=None, jaw=0.84, ears=False)
    face, ears = face_ops(J, P)
    hat, hat_tip = hat_ops(J, P)
    hair = hair_clumps(P, hs, rng, n=36, whorl=(0.0, 0.5, 2.4), fringe=False, length=(2.0, 3.0), r0=0.36, lift=0.1)
    hair.append(("add", Ellipsoid(P((0, 1.0, -1.3)), np.array([1.95, 1.35, 2.0]) * hs, Rh), 0.5))  # down the nape
    for sx in (-1, 1):
        hair.append(("add", Ellipsoid(P((sx * 1.45, 0.75, -1.6)), np.array([0.62, 0.9, 1.8]) * hs, Rh), 0.45))  # behind the ears
    waist = pel + Rp @ (np.array([0, 0, 1.35]) * s)
    folds = []
    for i in range(14):
        th = -math.pi + 2 * math.pi * (i + rng.uniform(-0.3, 0.3)) / 14
        if i % 2:
            folds.append((th, rng.uniform(0.1, 0.16), -rng.uniform(0.45, 0.7), rng.uniform(0.0, 4.0)))
        else:
            folds.append((th, rng.uniform(0.17, 0.28), rng.uniform(0.45, 0.8), rng.uniform(0.0, 5.0)))
    folds += [(math.radians(a), 0.13, -0.7, 1.0) for a in (-150, 160, 100, -100)]
    robe = Robe((pel[0], pel[1] - 0.05, 0), 2.9 * s, 2.4 * s, waist[2] + 0.6, g, flare=0.17, folds=folds,
                pool=0.6, lift=config.fdm_pick(0.9, 1.05), back=0.55)
    man, Pm, up_m, fwd_m = mantle(J)
    # staff and hands
    rh, lh = J[("hand", -1)], J[("hand", 1)]
    B = np.array([STAFF_B[0], STAFF_B[1], H - 0.2])
    sd = _n(rh - B)
    rs = config.r_haft(0.56)
    T = B + sd * ((J["crown"][2] + 2.5 - B[2]) / sd[2])
    fb_r, fd_r = fist_ops(rh, sd, (-0.8, 0.45, 0.2), s=s * 0.92, rh=rs)
    fin = _n(np.array([0.2, -1.0, 0.0]))
    hand_c = lh + np.array([0, 0, -0.15])
    oh = open_hand_ops(hand_c, fin, (0, 0, 1.0), s=s * 0.95, spread=1.8)
    orb_c = hand_c + np.array([0, 0, 2.9]) + fin * 0.3
    lo = np.array([-R_top - 0.4, -R_top - 0.4, H - 1.0])
    hi = np.array([R_top + 0.4, R_top + 0.4, max(T[2] + 4.0, hat_tip[2] + 1.0, orb_c[2] + 2.0)])
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    f.apply(robe, "add", 0.8)
    kn = J[("knee", 1)]
    f.add(Ellipsoid(kn + np.array([0, -0.8, 0.2]), np.array([1.4, 1.1, 2.4]) * s), k=1.4)  # cloth over the forward knee
    # the robe's bodice: eased over the chest and into the sash, soft folds down the front
    f.add(Ellipsoid(Pc((0, 0.1, -2.0)), np.array([2.85, 2.15, 2.6]) * s, Rc), k=0.9)
    if not config.FDM:
        for x in (-1.5, -0.6, 0.5, 1.4):
            fp = surface_path(f, [(Pc((x * 0.4, 0.1, z)), Rc @ _n(np.array([x * 0.35, -1.0, 0]))) for z in np.linspace(-0.6, -3.6, 6)], t_max=6.0)
            groove_line(f, fp, r=0.11, k=0.08, sink=0.04, max_gap=1.6)
    cloth_noise(f, J, seed, amp=0.05, cell=1.4, keep_clear=[(J["head"], 3.2 * hs), (lh, 2.0), (rh, 2.0)])
    if not config.FDM:  # gathers under the sash
        for x in np.linspace(-2.6, 2.6, 13):
            for side in (-1, 1):
                q = f.surface_point(waist - UP * 0.9 + Rp @ np.array([x, 0, 0]), Rp @ np.array([0, side * 1.0, 0]), t_max=6.0)
                if q is not None:
                    f.sub(Cone(q + UP * 0.45, q - UP * (0.9 + 0.3 * abs(math.sin(x * 3))), 0.08, 0.04), k=0.04)
    # ---- embroidered band above the hem: two raised borders, lozenges and dots between them
    z0, z1 = g + 2.1, g + 3.4
    o = (pel[0], pel[1] - 0.05)
    for z in (z0, z1):
        ring = [f.surface_point((o[0], o[1], z), (math.sin(th), -math.cos(th), 0.0), t_max=9.0)
                for th in np.linspace(0, 2 * math.pi, 96, endpoint=False)]
        for a_, b_ in zip(ring, ring[1:] + ring[:1]):
            if a_ is not None and b_ is not None and np.linalg.norm(b_ - a_) < 0.9:
                f.add(Cone(a_, b_, rf(config.fdm_pick(0.2, 0.42))), k=0.08)
    if not config.FDM:
        zm = (z0 + z1) / 2
        for i, th in enumerate(np.linspace(0, 2 * math.pi, 40, endpoint=False)):
            d = np.array([math.sin(th), -math.cos(th), 0.0])
            q = f.surface_point((o[0], o[1], zm), d, t_max=9.0)
            if q is None:
                continue
            nq = grad(f, q)
            if abs(nq[2]) > 0.6:
                continue
            tg = _n(np.cross(UP, nq))
            if i % 2 == 0:
                lz = [q + UP * 0.4, q + tg * 0.36, q - UP * 0.4, q - tg * 0.36, q + UP * 0.4]
                groove_line(f, lz, r=0.06, k=0.03, sink=0.02)
            else:
                f.sub(Sphere(q, 0.13), k=0.02)
    # ---- sash knotted at the left hip with two fringed tails; pouch and spell book
    belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=44, out=0.05)
    add_strap(f, belt, waist, 1.25 * s, config.fdm_min(0.5, 1.0), k=0.14)
    kd = Rp @ _n((0.65, -1.0, 0))
    kq = f.surface_point(waist, kd, t_max=8.0)
    if kq is not None:
        f.add(Ellipsoid(kq + kd * 0.3, (0.6, 0.45, 0.55), _basis(kd, (0, 0, 1))), k=0.12)
        for ox, ln in ((-0.3, 5.6), (0.35, 4.6)):
            o0 = waist + Rp @ np.array([ox, 0, 0])
            pts = [kq + kd * 0.25] + surface_path(f, [(o0 - np.array([0, 0, dz]), _n(kd + Rp @ np.array([ox * 0.4, 0, 0])))
                                                      for dz in np.linspace(0.8, ln, 7)], t_max=10.0)
            if len(pts) > 2:
                band_panel(f, pts, 1.15, config.fdm_pick(0.62, 0.8), k=0.05)
                e = pts[-1]
                nq = grad(f, e)
                tg = _n(np.cross(nq, UP))
                if not config.FDM:  # short fringe cut into the end
                    for t_ in np.linspace(-0.4, 0.4, 5):
                        f.sub(Box(e + tg * t_ + nq * 0.4 - UP * 0.05, (0.045, 0.6, 0.25), 0.02, _basis(UP, tg)), k=0.01)
    pd = Rp @ _n((-0.8, -0.6, 0))
    pq = f.surface_point(waist, pd, t_max=8.0)
    if pq is not None:
        pouch(f, pq, grad(f, pq), UP, s)
    bd = Rp @ _n((-0.75, 0.66, 0))
    bq = f.surface_point(waist - UP * 3.2, bd, t_max=9.0)
    if bq is not None:
        nb = _n(grad(f, bq) * np.array([1, 1, 0.3]))
        bR = np.stack([_n(np.cross(UP, nb)), nb, UP], 1)  # fore-edge sideways, boards against the robe
        bR[:, 0] = np.cross(bR[:, 1], bR[:, 2])
        bc = bq + nb * (0.55 + config.fdm_pick(0.4, 0.64) - 0.15)  # inner board sunk into the robe, no crevice
        if config.FDM:  # a closed block: the boards, ribbons and corner caps fall under the FDM minimum
            f.add(Box(bc + bR[:, 0] * 0.1, (2.05, 1.05, 1.62), 0.2, bR), k=0.05)
            f.add(Cone(bc - bR[:, 0] * 1.9 - bR[:, 2] * 1.6, bc - bR[:, 0] * 1.9 + bR[:, 2] * 1.6, 1.0), k=0.15)
            for z in (-0.9, 0.0, 0.9):
                f.add(Cone(bc - bR[:, 0] * 1.9 + bR[:, 2] * (z - 0.15), bc - bR[:, 0] * 1.9 + bR[:, 2] * (z + 0.15), 1.12), k=0.05)
        else:
            book(f, bc, bR)
        tq = f.surface_point(waist, _n(bd), t_max=8.0)
        if tq is not None:  # strap from the sash to the spine
            add_strap(f, [tq + grad(f, tq) * 0.1, lerp(tq, bc + UP * 1.7, 0.5) + nb * 0.5, bc + UP * 1.75 - bR[:, 0] * 1.4],
                      bc, config.fdm_min(0.6, 1.0), config.fdm_pick(0.62, 0.75), closed=False, k=0.08)
    # ---- bell sleeves and shoulder mantle
    cuffs = make_sleeves(f, J, seed)
    f.apply(man, "add", 0.3)
    mantle_details(f, J, Pm, up_m, fwd_m)
    # the robe's high neckline filling the mantle's opening at the throat
    f.add(Cone(J["neck"] - up_c * 1.6 * s + fwd_c * 0.2, J["neck"] + up_c * 0.35 * s, 1.25 * s, 0.85 * s), k=0.5)
    nl = surface_ring(f, J["neck"] + up_c * 0.25 * s, up_c, fwd_c, 0.0, n=28, t_max=5.0)
    for a_, b_ in zip(nl, nl[1:] + nl[:1]):
        if np.linalg.norm(b_ - a_) < 1.2:
            f.add(Cone(a_, b_, rf(config.fdm_pick(0.22, 0.4))), k=0.08)  # rolled edge
    # ---- head, face, ears, hair
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face + hair:
        f.apply(q, op, k)
    if not config.FDM:  # strand grooves round the back and sides of the head
        for a in np.linspace(-2.3, 2.3, 15):
            pts = []
            for z in np.linspace(-0.2, -2.8, 6):
                d = Rh @ _n(np.array([math.sin(a), math.cos(a), 0.0]))
                q = f.surface_point(P((0, 0.4, z)), d, t_max=5.0)
                if q is not None:
                    pts.append(q)
            for a_, b_ in zip(pts[:-1], pts[1:]):
                if np.linalg.norm(b_ - a_) < 1.2:
                    f.sub(Cone(a_, b_, 0.07), k=0.04)
    lt = config.fdm_pick(0.7, 0.9)
    # back: one curtain of hair from under the brim, over the nape and the mantle, to the middle of the back,
    # parted at the bottom into five locks that end in points at different heights
    C0 = J["chest"]
    NL = 5
    hw = 2.25  # half width (chest units) over the back
    zend = [0.75 - 0.75 * math.cos((j - 2) / 2 * math.pi / 2) ** 2 - 0.3 * (j % 2) for j in range(NL)]
    cxs = np.linspace(-hw, hw, NL + 1)
    cxs = (cxs[:-1] + cxs[1:]) / 2
    lw = hw / NL  # lock half width

    def curtain(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - C0[0], Y - C0[1], Z - C0[2]
        lx = (Rc[0, 0] * dx + Rc[1, 0] * dy + Rc[2, 0] * dz) / s
        ly = (Rc[0, 1] * dx + Rc[1, 1] * dy + Rc[2, 1] * dz) / s
        lz = (Rc[0, 2] * dx + Rc[1, 2] * dy + Rc[2, 2] * dz) / s
        wid = np.interp(lz, [-6.0, 1.5, 3.4, 4.3, 5.2, 6.8], [hw, hw, 2.05, 1.6, 1.85, 1.7])
        j = np.clip(np.floor((lx + hw) / (2 * lw)), 0, NL - 1).astype(int)
        fr = (lx - np.asarray(cxs)[j]) / lw
        hem = np.asarray(zend)[j] + 1.1 * fr * fr
        yreq = np.interp(lz, [1.0, 2.6], [2.5, 0.5])  # on the mantle's back face, not in the slot under its hem
        d = np.maximum.reduce([np.abs(lx) - wid, hem - lz, lz - 6.1, yreq - ly])
        return d * s
    blo = np.min([Pc((sx, sy, sz)) for sx in (-3, 3) for sy in (-1, 5) for sz in (-5, 8)], 0)
    bhi = np.max([Pc((sx, sy, sz)) for sx in (-3, 3) for sy in (-1, 5) for sz in (-5, 8)], 0)
    # restore the plain mantle under the hair: its drape grooves would otherwise be roofed over as tunnels
    f.add(Func(lambda X, Y, Z: np.maximum(man(X, Y, Z), curtain(X, Y, Z) - 0.4), blo, bhi), k=0.05)
    shell_panel(f, lt, curtain, blo, bhi, k=0.18, taper=lambda X, Y, Z: np.clip(-curtain(X, Y, Z) / 0.6, 0.8, 1.0))
    if not config.FDM:  # strand grooves converging on each lock tip, the partings deeper
        for j in range(NL):
            for o in (-1.0, 0.0):
                pts = []
                for lz in np.linspace(5.9, zend[j] + 0.5, 16):
                    taper = np.clip((lz - zend[j]) / 3.0, 0.15, 1.0)
                    x = cxs[j] + o * lw * (taper if o > -0.9 else 1.0) + 0.1 * math.sin(lz * 1.1 + j * 1.7)
                    org = Pc((x, -0.5, lz))
                    q = f.surface_point(org, Rc @ np.array([0, 1.0, 0]), t_max=5.0)
                    if q is not None:
                        pts.append(q)
                groove_line(f, pts, r=0.11 if o > -0.9 else 0.13, k=0.08, sink=0.05, max_gap=1.3)
    # front: two locks over each shoulder, lying on the mantle down the chest
    # a single fine braid from behind the left ear, over the front of the shoulder onto the mantle
    rb = config.fdm_pick(0.42, 0.55)
    guide = [Pc((2.05, -0.2, 3.3)), Pc((2.0, -1.5, 2.5)), Pc((1.75, -2.2, 1.3)), Pc((1.55, -2.45, 0.2))]
    bp = [P((1.6, 0.75, -1.1)), P((1.75, 0.55, -2.0))]
    for gp in guide:
        o = J["chest"] + up_c * ((gp - J["chest"]) @ up_c)
        q = first_hit(f, o, gp - o, t_max=12.0)
        if q is not None:
            bp.append(q + grad(f, q) * rb * 0.7)
    if len(bp) > 3:
        braid(f, bp, rb, fwd_c, rings=(0.93,))
        e, d = bp[-1], _n(bp[-1] - bp[-2])
        dd = _n(d * 0.3 - up_c)
        tq = f.surface_point(e - grad(f, e) * 1.5 + dd * 1.0, grad(f, e), t_max=3.0)
        tq = tq + grad(f, tq) * rb * 0.6 if tq is not None else e + dd * 1.0
        f.add(Cone(e + dd * 0.2, tq, rb * 0.95, rf(0.32)), k=0.15)  # tuft below the tie, lying on the mantle
    for op, q, k in ears:
        f.apply(q, op, k)
    for op, q, k in hat:
        f.apply(q, op, k)
    # ---- orb above the open left palm, spiralling wisps between them
    for op, q, k in oh:
        f.apply(q, op, k)
    f.add(Cone(J[("wrist", 1)] - cuffs[1][1] * 0.9, hand_c, 0.5 * s, 0.6 * s), k=0.2)  # wrist out of the sleeve
    R_o = 1.55
    f.add(Sphere(orb_c, R_o), k=0.0)
    if not config.FDM:
        for j in range(3):  # swirl grooves round the orb
            pts = []
            for t in np.linspace(0, 1, 16):
                a = 2 * math.pi * (t * 1.2 + j / 3)
                z = -0.85 + 1.7 * t
                rr = math.sqrt(max(R_o * R_o - z * z, 0.05))
                pts.append(orb_c + np.array([rr * math.cos(a), rr * math.sin(a), z]))
            groove_line(f, pts, r=0.07, k=0.03, sink=0.01, max_gap=1.2)
    p0 = hand_c + np.array([0, 0, 0.25])
    p1 = orb_c - np.array([0, 0, R_o * 0.6])
    for j in range(3):
        pts = []
        for t in np.linspace(0, 1, 12):
            a = 2 * math.pi * (1.1 * t + j / 3)
            rr = 0.55 * math.sin(math.pi * t) + 0.15
            pts.append(lerp(p0, p1, t) + np.array([rr * math.cos(a), rr * math.sin(a), 0]))
        tube(f, pts, [config.fdm_pick(0.32, 0.52)] * len(pts), k=0.08)
    INFO["orb_top"] = float(orb_c[2] + R_o - H)
    # ---- staff: knotted shaft, bark grooves, carved band, leather binding, five roots cradling a crystal
    L = float(np.linalg.norm(T - B))
    pts = [B + sd * t + np.array([0.14 * math.sin(t * 0.55), 0.1 * math.cos(t * 0.41), 0]) for t in np.linspace(0, L, 15)]
    tube(f, pts, [rs * 1.15] + [rs] * 13 + [rs * 1.1], k=0.05)
    side0 = _n(np.cross(sd, (1, 0, 0)))
    Mb = _basis(sd, side0)
    for t_, a in ((0.15, 0.3), (0.36, 2.2), (0.56, 4.0), (0.88, 1.1)):
        q = lerp(B, T, t_)
        dvec = Mb @ np.array([math.cos(a), math.sin(a), 0])
        f.add(Ellipsoid(q + dvec * rs * 0.55, (rs * 0.85, rs * 0.85, rs * 1.25), _basis(sd, dvec)), k=0.15)  # knot
        f.add(Torus(q + dvec * (rs * 1.35), dvec, 0.3, rf(0.12)), k=0.04)  # ringed scar
        if not config.FDM:
            f.sub(Sphere(q + dvec * (rs * 1.42), 0.17), k=0.04)
    if not config.FDM:
        c0 = lerp(B, T, 0.42)  # carved spiral band below the hand
        sp = [c0 + sd * (1.6 * t) + (Mb[:, 0] * math.cos(10 * t) + Mb[:, 1] * math.sin(10 * t)) * (rs + 0.02) for t in np.linspace(0, 1, 20)]
        groove_line(f, sp, r=0.08, k=0.03, sink=0.03, max_gap=0.8)
        for z in (0.0, 1.6):
            f.add(Torus(c0 + sd * z, sd, rs + 0.02, rf(0.11)), k=0.03)
        for j in range(3):  # bark grooves twisting along the upper shaft, clear of the band and the hand
            for (t0, t1) in ((0.62, 0.95),):
                gp = [lerp(B, T, t) + (Mb[:, 0] * math.cos(j * 2.1 + t * 6) + Mb[:, 1] * math.sin(j * 2.1 + t * 6)) * rs
                      for t in np.linspace(t0, t1, 12)]
                groove_line(f, gp, r=0.06, k=0.03, sink=0.02, max_gap=2.5)
    streak_texture(f, B, T, rs * 1.6, config.fdm_pick(0.04, 0.0), seed + 3, cell=0.25, stretch=0.15, t0=0.05, t1=0.95)
    out = _n(np.array([-1.0, -0.3, 0.15]))
    for k_ in range(4):  # leather binding below the hand
        f.add(Torus(rh - sd * (1.3 + 0.4 * k_), sd + out * 0.12 * (-1) ** k_, rs - 0.05, rf(0.17)), k=0.04)
    cr = T + sd * 2.1
    f.add(Crystal(cr, sd, 0.8, 1.3, 1.75, alpha=58, spin=15), k=0.03)
    u_ = _n(np.cross(sd, (0.3, 0.6, 0.1)))
    v_ = np.cross(sd, u_)
    for k_ in range(5):
        a = k_ * 2 * math.pi / 5 + 0.3
        dr = u_ * math.cos(a) + v_ * math.sin(a)
        dt = u_ * math.cos(a + 0.6) + v_ * math.sin(a + 0.6)  # twist
        claw = [T - sd * 0.6, T + dr * 0.8 + sd * 0.5, cr + dt * 1.05 - sd * 0.4, cr + dt * 0.85 + sd * 0.9,
                cr + (u_ * math.cos(a + 1.1) + v_ * math.sin(a + 1.1)) * 0.55 + sd * 1.55]
        tube(f, claw, [rs * 0.8, rs * 0.68, config.r_feature(0.36), config.r_feature(0.32), config.r_feature(0.3)], k=0.15)
    f.add(Ellipsoid(T, (rs * 1.55, rs * 1.55, rs * 1.3), _basis(sd, (1, 0, 0))), k=0.2)
    INFO["staff_top"] = float(cr[2] + 1.75 - H)
    f.add(Cone(J[("wrist", -1)] - cuffs[-1][1] * 1.0, rh + out * 0.7 + cuffs[-1][1] * 0.1, 0.54 * s, 0.5 * s), k=0.2)  # wrist
    for op, q, k in fb_r + fd_r:
        f.apply(q, op, k)
    # ---- pointed slippers under the lifted hem
    for x, y, yaw in ((1.6, -4.6, 12), (-1.7, -4.0, -16)):
        fw = np.array([math.sin(math.radians(yaw)), -math.cos(math.radians(yaw)), 0.0])
        c0 = np.array([x, y, H + 0.5])
        f.add(Ellipsoid(c0, (0.8, 1.25, 0.58), _basis((0, 0, 1), fw)), k=0.3)
        tube(f, [c0 + fw * 0.8, c0 + fw * 1.7 + np.array([0, 0, 0.1]), c0 + fw * 2.2 + np.array([0, 0, 0.5])],
             [0.58, 0.42, config.r_feature(0.3)], k=0.2)
    base_props(f, H, seed)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the hat and the staff rise well above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elf_wizard.py",
#  "items": [
#   {"id": "detail:elf_wizard", "name": "Elf Wizard", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/elf_wizard.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["long hair", "magic effect", "mantle", "pointed ears", "robe", "wizard hat"],
#     "gear": ["crystal", "crystals", "leaves", "orb", "pouch", "sash", "spell book"],
#     "pose": ["standing"],
#     "race": ["elf"],
#     "role": ["wizard"],
#     "weapons": ["staff"]}}
#  ]}
# ///
