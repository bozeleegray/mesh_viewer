"""Dragonborn Paladin (#27), Medium, 25 mm base: a dragonborn paladin standing square in salute, a longsword
held vertically before the face in the right fist, a heater shield with a dragon emblem on the left forearm
at the side, the thick tail curving out from under the cloak to rest on the base.

Head: the lizardfolk kit's reptile head (skull table, long scaled snout with a rostrum, a separate lower jaw,
lip line, a row of upper and lower teeth, raised nostrils, brow ridges over lidded eyes, tympana), with two
long horns swept back from the skull table and a frill of three spines on each side behind the jaw.
Graded scales on the head, the neck and the bare clawed hands, and on the tail.

Armour: a breastplate grown over the torso with a medial ridge, a rolled trim at the waist and the neck
and an engraved line along each trim; a two-lame gorget; pauldrons of a dome and three lames with rolled,
bevelled edges; vambrace cuffs; cuisses, poleyns with side wings, greaves with a front ridge and sabatons
with lames over the feet. Over it a belt with a buckle and a tabard hanging front and back from the belt
to below the knees, with a raised diamond badge on the front panel; a cloak from both shoulders with a
clasp on each shoulder.

Longsword: the arms kit's blade (bevelled edges, a fuller on both faces, ricasso, cross-guard with
quillons, wrapped grip, wheel pommel) with an ornate guard (swept wing tips on the quillons and a raised
langet). Heater shield: a flat-topped shield curving to a point, a rolled rim, and a raised rampant dragon
head emblem (horn, brow, open jaw, neck) with a sunken eye. Tail: thick at the root, tapering, with a
row of ridge scales along its top. Flagstone base.

Realism pass: the figure no longer floats on its feet: raising the whole body for the lower lizard skull
had left the ankles about 1.3 mm above the boots, so the body now stands on its legs and the head rides
up on a longer, scaled dragon neck. Pauldrons: a flatter cap cut square at its lower edge with a rolled
rim, and four lames covering only the top and outside of the arm, each flaring to a proud lower edge that
overlaps the next, with small rivets, in place of the dome and stacked full rings; a rounded cop over each
elbow. Cuisses: a plate shell over the front and outside of each thigh with a rolled lower edge, in place
of the lumpy ellipsoids; greaves are smooth closed tubes with a rolled lower edge (the front ridge line,
which read as a bar, is gone); sabatons: four overlapping lames laid on the top of each foot, stepping
down to the toe, in place of rings. Cloak: irregular folds of three frequencies that deepen toward the
hem (the stranger's cloak) in place of an even ripple, a rolled hem following the hem line, and a yoke
that slopes up over the shoulders to a rolled collar round the base of the neck in place of the flat
rim and the cone ring with a gap. Hands: knuckled hands wrapped round the sword grip and the shield's
enarme (bandit kit), each finger ending in a curved talon that hooks over the haft, in place of the
lumpy fists with stub claws. The tabard panels hang in deeper folds. Scales: shingled scales (each
raised toward its lower edge) on the neck and the tail root, fine granules on the head and the tail tip;
the armour and cloth stay smooth. FDM leaves off the cap rims, the rivets and the elbow cops and uses
coarser scales, thicker sabaton lames and three fingers per hand.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.arms import Plate, longsword
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n, _tip, capsule_weight
from detailed.folk import Torus, cloth_noise
from detailed.goblin_boss import Disc
from detailed.human import (Inter, Plane, Union, add_strap, arm_ops, boot_ops, leg_ops, solve_pose, surface_ring,
                            torso_ops)
from detailed.bandit_kit import grip_ops
from detailed.kobold import catmull
from detailed.lizardfolk import _smoothstep, _voronoi, head_details
from detailkit.sdf import frame
from detailed.lizardfolk import head_ops as lizard_head_ops
from detailed.parts import bezier_tube_ops
from detailed.bugbear import Drape
from detailed.hooded_stranger import Cloak
from detailed.tailor import groove_line, ridge_line, shell_panel

META = {"name": "Dragonborn Paladin", "diam": 25.0, "size": "M", "height": 33.0, "color": (138, 126, 112)}
TAGS = {"category": "hero", "race": "dragonborn", "creature_type": "humanoid", "role": "paladin",
        "weapons": ["longsword"], "gear": ["heater shield", "tabard", "belt"], "armor": "plate", "features": ["horns",
        "cloak", "tail", "claws", "scales", "pauldrons"], "pose": "saluting"}
INFO = {}
CROWN = 33.0
SWORD_UP = (0.0, 0.06, 1.0)
BLADE = 11.0
GRIP = 2.0
NECK_LIFT = 1.9  # head raised on the dragon neck above the human head joint
HEATER = [(-3.3, 3.5), (3.3, 3.5), (3.3, 1.0), (2.95, -1.5), (2.0, -3.5), (0.0, -5.1), (-2.0, -3.5), (-2.95, -1.5), (-3.3, 1.0)]
DRAGON = [(1.5, 2.3), (0.55, 1.15), (-0.45, 1.35), (-1.55, 0.95), (-2.35, 0.35), (-2.5, -0.05), (-1.35, -0.15),
          (-2.15, -0.6), (-0.8, -1.05), (0.35, -0.8), (0.95, -2.4), (2.05, -2.6), (1.75, 0.2), (2.15, 1.35)]


def pose(H):
    s = 1.06
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.75, 0.0), "pelvis_rot": (0, 0, -4), "chest_rot": (-2, 0, -4), "head_rot": (0, 0, 0),
         "ankle": {1: (2.3, -1.2, za), -1: (-2.3, 0.4, za)},
         "toe": {1: (0.3, -0.95, 0), -1: (-0.3, -0.95, 0)},
         "knee_pole": {1: (0.15, -1.0, 0.0), -1: (-0.15, -1.0, 0.0)},
         "hand": {1: (4.7, -2.4, H + 12.8), -1: (-0.9, -6.6, H + 18.6)},
         "elbow_pole": {1: (1.0, 0.4, -0.5), -1: (-1.0, 0.2, -0.8)}}
    J0 = solve_pose(p)
    # the pelvis is placed for the human crown at CROWN - 1.0 so the legs reach the ground (raising the
    # whole figure for the lower lizard skull left the ankles floating above the feet); the head rides
    # up on a longer neck instead (NECK_LIFT in build)
    p["pelvis"] = (0.0, 0.75, H + CROWN - 1.0 - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def heater_shield(f, c, nrm, up_hint):
    """Heater shield centred at c facing nrm: rolled rim and a raised dragon-head emblem."""
    nrm = _n(nrm)
    v = _n(np.asarray(up_hint, float) - nrm * (np.asarray(up_hint, float) @ nrm))
    u = np.cross(v, nrm)
    t = config.fdm_pick(0.85, 1.2)
    rf = config.r_feature
    f.add(Plate(c, u, v, HEATER, t, rr=0.2), k=0.0)
    front = c + nrm * t / 2
    W = lambda x, y, z=0.0: front + u * x + v * y + nrm * z
    rim = []
    pts = HEATER + HEATER[:1]
    for (x0, y0), (x1, y1) in zip(pts[:-1], pts[1:]):
        for tt in np.linspace(0, 1, 4, endpoint=False):
            x, y = x0 + (x1 - x0) * tt, y0 + (y1 - y0) * tt
            rim.append(W(x * 0.95, y * 0.95 - 0.08, 0.0))
    rim.append(rim[0])
    tube(f, rim, max(t * 0.5, rf(0.35)), k=0.05)
    et = config.fdm_pick(0.55, 0.9)
    f.add(Plate(W(0.1, 0.0, et / 2 - 0.15), u, v, DRAGON, et, rr=0.12), k=0.04)  # raised emblem
    f.sub(Sphere(W(-1.1, 0.55, et - 0.1), config.fdm_pick(0.2, 0.3)), k=0.03)  # sunken eye
    if not config.FDM:
        f.sub(Cone(W(-1.4, -0.35, et - 0.1), W(0.1, -0.55, et - 0.1), 0.07), k=0.02)  # mouth line
    return u, v


def scale_skin(f, w_big, w_fine, seed, band=0.4):
    """Scales on the bare skin only: domed, overlapping-looking scales on the neck and the tail root
    (each a dome raised toward its lower edge, so the rows read as shingled), fine granules on the head,
    the hands and the tail tip. Weights in [0, 1]; zero leaves the surface untouched (armour, cloth)."""
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    wb, wf = w_big(X), w_fine(X)
    keep = (wb > 0) | (wf > 0)
    idx, X, wb, wf = tuple(i[keep] for i in idx), X[keep], wb[keep], wf[keep]
    if len(X) == 0:
        return
    sp_b, sp_f = config.fdm_pick((0.78, 0.45), (1.1, 0.85))
    gap, rel, _hv = _voronoi(X, sp_b, 0.3, seed + 11)
    rr = np.linalg.norm(rel, axis=1) / (0.6 * sp_b)
    shingle = np.clip(1 - rr * rr, 0, 1) ** 0.6 * (1 + 0.5 * np.clip(-rel[:, 2] / (0.5 * sp_b), -1, 1))
    hb = 0.08 * shingle * _smoothstep(0.0, 0.22 * sp_b, gap) - 0.045
    gap, rel, _hv = _voronoi(X, sp_f, 0.38, seed + 12)
    dome = np.clip(1 - (np.linalg.norm(rel, axis=1) / (0.62 * sp_f)) ** 2, 0, 1) ** 0.5
    hf = 0.06 * dome * _smoothstep(0.0, 0.25 * sp_f, gap) - 0.03
    w_f = np.maximum(wf, 0.0)
    w_b = np.clip(wb - w_f, 0.0, 1.0)
    f.d[idx] = (f.d[idx] - hb * w_b - hf * w_f).astype(np.float32)


def talon_ops(c, axis, out, rh, s=1.0, a1=245.0):
    """Curved talons continuing the curl of each finger of a `grip_ops` hand round its grip (same frame
    and finger spacing), hooking in over the haft. Returns ops."""
    u, v, w = frame(axis, up=out)
    nf = config.fdm_pick(4, 3)
    rfg = config.fdm_pick(0.27, 0.5) * max(s, 0.9)
    sp = config.fdm_pick(0.52, 0.92) * s
    rr = rh + rfg * 0.92
    ops = []
    for kf in range(nf):
        z = (kf - (nf - 1) / 2) * sp
        ln = 1.0 - 0.08 * abs(kf - (nf - 1) / 2 + 0.5)
        pts = []
        for da in (0.0, 22.0, 40.0):
            a = math.radians(a1 * ln + da)
            r_ = rr + rfg * 0.25 - 0.004 * da
            pts.append(c + w * z + r_ * (math.cos(a) * v + math.sin(a) * u))
        r0 = config.r_feature(rfg * 0.85)
        ops.append(("add", Cone(pts[0], pts[1], r0, config.r_feature(rfg * 0.6)), 0.05))
        ops.append(("add", Cone(pts[1], pts[2], config.r_feature(rfg * 0.6), _tip(0.07)), 0.03))
    return ops


def build(seed=27):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.127, 0.129))
    rf = config.r_feature
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    Rh, Rc, Rp = J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    ops, det = [], []
    ops += torso_ops(J, chest_mul=1.12)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12)
        ops += leg_ops(J, sx, trouser=1.1)
        b, d_ = boot_ops(J, sx, cuff=False, top=0.45, ground=g)
        ops += b
        det += d_
    # ---- dragon head on a thick neck
    hc = J["head"] + Rh @ np.array([0, 0.4, 0.3]) + np.array([0, -0.15, NECK_LIFT])
    hR = Rh @ np.array([[1, 0, 0], [0, math.cos(0.08), -math.sin(0.08)], [0, math.sin(0.08), math.cos(0.08)]])
    hb, hinfo = lizard_head_ops(hc, hR)
    PH = lambda q: hc + hR @ np.asarray(q, float)
    neck1 = hc + hR @ np.array([0, 1.2, -0.7])
    ops.append(("add", Cone(J["neck"] - up_c * 0.6, neck1, 1.75, 1.5), 0.8))
    ops += hb
    if config.FDM:  # a deeper lower jaw: the kit's 0.8 mm jaw is under the FDM minimum
        ops.append(("add", Ellipsoid(PH((0, -1.6, -0.95)), (0.9, 2.4, 0.62), hR), 0.2))
    zt = pel[2] + 1.0 * s
    z_sh = J["chest"][2] + 2.6 * s
    cloak = Cloak((pel[0] - 0.1, pel[1] + 1.2, 0), 4.1 * s, 2.95 * s, z_sh, g + 2.3, config.fdm_pick(0.95, 1.5),
                  flare=0.13, open0=1.4, open1=1.6, folds=(0.5, 12), hem_amp=0.22, vent=0.0, yaw=4)
    rh, lh = J[("hand", -1)], J[("hand", 1)]
    sax_up = _n(SWORD_UP)
    r_out = _n(np.array([-0.3, -1.0, 0.0]) - sax_up * (np.array([-0.3, -1.0, 0.0]) @ sax_up))
    fb_r = grip_ops(rh, sax_up, r_out, config.r_haft(0.45), s=s * 1.12, thumb_end=1, nails=False)
    fd_r = talon_ops(rh, sax_up, r_out, config.r_haft(0.45), s=s * 1.12)
    sh_n = _n((0.75, -1.0, 0.0))
    l_ax = _n((0.05, 0.1, 1.0))
    l_out = _n(np.cross(sh_n, (0, 0, 1.0))) * -1.0
    l_out = _n(l_out - l_ax * (l_out @ l_ax))
    fb_l = grip_ops(lh, l_ax, l_out, 0.4, s=s * 1.12, thumb_end=1, nails=False)
    fd_l = talon_ops(lh, l_ax, l_out, 0.4, s=s * 1.12)
    # ---- tail control points (from the small of the back, round to the figure's left on the base)
    t0 = pel + Rp @ (np.array([0, 2.0, -0.2]) * s)
    tail = catmull([t0, np.array([0.3, 4.6, H + 7.6]), np.array([1.2, 6.9, H + 3.0]), np.array([3.4, 8.1, H + 1.35]),
                    np.array([6.0, 7.2, H + 1.0]), np.array([7.9, 4.8, H + 0.85])], 5)
    n_t = len(tail)
    tr = [max(1.75 * (1 - i / (n_t - 1)) ** 0.8, config.r_haft(0.5)) for i in range(n_t)]
    for i in range(n_t - 1):
        ops.append(("add", Cone(tail[i], tail[i + 1], tr[i], tr[i + 1]), 0.6 if i < 3 else 0.15))
    allops = ops + det + [("add", cloak, 0)] + fb_r + fb_l
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.4, np.max(his, 0) + 1.4
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], rh[2] + BLADE + 4.5, hc[2] + 4.5)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    for op, q, k in fb_r + fd_r + fb_l + fd_l:
        f.apply(q, op, k)
    # ---- graded scales on the head, neck, hands and tail only
    big = [(J["neck"] - up_c * 1.2, neck1, 2.3), (tail[0], tail[n_t // 2], 2.0)]
    fine = [hinfo["head"], (tail[n_t // 2], tail[-1], 1.4)]
    scale_skin(f, lambda X: capsule_weight(X, big), lambda X: capsule_weight(X, fine), seed)
    head_details(f, hc, hR)
    # horns swept back from the skull table and a frill of spines behind the jaw
    for sx in (-1, 1):
        for op, q, k in bezier_tube_ops(PH((sx * 0.85, 1.2, 0.95)), PH((sx * 1.25, 2.6, 1.55)), PH((sx * 1.45, 3.9, 2.45)),
                                        rf(0.5), rf(0.3), n=10, k=0.12):
            f.apply(q, op, k)
        for a, b, r0 in (((1.45, 1.0, -0.35), (2.0, 2.7, -0.15), 0.36), ((1.3, 1.2, -0.95), (1.75, 2.75, -1.25), 0.32),
                         ((1.05, 1.3, -1.45), (1.35, 2.6, -2.0), 0.3)):
            f.add(Cone(PH((sx * a[0], a[1], a[2])), PH((sx * b[0], b[1], b[2])), rf(r0 + 0.04), rf(0.28)), k=0.1)
    # ---- tail ridge scales
    for i in range(1, n_t - 2):
        q = tail[i]
        tg = _n(tail[i + 1] - tail[i - 1])
        upv = _n(np.array([0, 0, 1.0]) - tg * tg[2])
        r = tr[i]
        hgt = 0.3 + 0.4 * r
        base_p = q + upv * (r * 0.8)
        f.add(Cone(base_p - tg * 0.1, base_p + upv * hgt + tg * 0.35 * hgt, rf(0.38 + 0.12 * r), rf(0.26)), k=0.1)
    # ---- breastplate grown over the torso, sleeveless at the shoulders
    arms = [(J[("sh", sx)], J[("elbow", sx)]) for sx in (-1, 1)]
    neck_c = J["neck"]

    def bp_region(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.maximum((zt + 0.9) - Z, 1.5 * s - np.sqrt((X - neck_c[0]) ** 2 + (Y - neck_c[1]) ** 2))
        return np.maximum(d, Z - (neck_c[2] - 0.4))  # stop below the neck: the jaw overhangs the chest

    def taper(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        w_ = np.ones(X.shape)
        for c, e in arms:
            ab = e - c
            tt = np.clip(((X - c[0]) * ab[0] + (Y - c[1]) * ab[1] + (Z - c[2]) * ab[2]) / float(ab @ ab), -0.3, 1.0)
            dd = np.sqrt((X - c[0] - ab[0] * tt) ** 2 + (Y - c[1] - ab[1] * tt) ** 2 + (Z - c[2] - ab[2] * tt) ** 2)
            w_ = np.minimum(w_, np.clip((dd - 1.9 * s) / 0.8, 0.0, 1.0))
        return w_
    slo = np.array([pel[0] - 7.0, pel[1] - 7.0, zt])
    shi = np.array([pel[0] + 7.0, pel[1] + 7.0, J["neck"][2] - 0.2])
    shell_panel(f, config.fdm_pick(0.5, 0.65), bp_region, slo, shi, k=0.06, taper=taper)
    med = [f.surface_point(Pc((0, 0.2, z)), fwd_c, t_max=6.0) for z in np.linspace(-2.6, 2.0, 8)]
    med = [q for q in med if q is not None]
    ridge_line(f, med, rf(0.25), k=0.1)  # medial ridge
    wz = np.array([pel[0], pel[1], zt + 1.0])
    trim = surface_ring(f, wz, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=44, out=0.05)
    tube(f, trim + trim[:1], rf(0.3), k=0.08)  # rolled trim at the waist
    if not config.FDM:  # engraved line above it
        eng = surface_ring(f, wz + np.array([0, 0, 0.75]), Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.0, n=44)
        groove_line(f, eng + eng[:1], r=0.07, k=0.03, sink=0.02, max_gap=1.6)
    # gorget: two lames round the base of the neck, the upper one engraved
    for j, (dz, r) in enumerate(((0.55, 2.35), (1.25, 2.0))):
        c0 = J["neck"] - up_c * (1.6 - dz)
        hl = config.fdm_pick(0.35, 0.6)  # FDM: taller lames, so the flange over the neck is >= 1.0 mm
        f.add(Cone(c0 - up_c * hl, c0 + up_c * hl, r * s, (r - 0.2) * s), k=0.08)
        f.add(Torus(c0 + up_c * hl, up_c, (r - 0.2) * s, rf(0.18)), k=0.04)
    # ---- belt and tabard
    belt = surface_ring(f, np.array([pel[0], pel[1], zt + 0.35]), Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4, n=44, out=0.1, t_max=7.0)
    add_strap(f, belt, np.array([pel[0], pel[1], zt + 0.35]), config.fdm_min(0.75 * s, 1.3), config.fdm_min(0.42, 1.0), k=0.1)
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(front + nq * 0.22, (0.62, 0.55, config.fdm_min(0.2, 0.5)), 0.12, Mb), k=0.05)
        f.sub(Box(front + nq * 0.44, (0.38, 0.3, 0.2), 0.06, Mb), k=0.03)
    kz = J[("knee", 1)][2] - 1.6
    tt_ = config.fdm_pick(0.8, 1.35)
    qf = f.surface_point(np.array([pel[0], pel[1], zt]), (0, -1.0, 0), t_max=7.0)
    qb = f.surface_point(np.array([pel[0], pel[1], zt]), (0, 1.0, 0), t_max=7.0)
    yf = qf[1] if qf is not None else pel[1] - 3.0
    yb = qb[1] if qb is not None else pel[1] + 3.0
    tab_f = Drape(pel[0], 1.75, 2.0, yf - 0.35, yf - 0.95, zt + 0.2, kz, tt_, seed + 40, lam=2.1, fold=0.42, phase=0.3)
    tab_b = Drape(pel[0], 1.85, 2.1, yb + 0.35, yb + 1.2, zt + 0.2, kz + 0.6, tt_, seed + 41, lam=2.1, fold=0.42, phase=1.4)
    f.add(tab_f, k=0.1)
    f.add(tab_b, k=0.1)
    bc = np.array([pel[0], yf - 0.6, zt - 3.0])
    q = f.surface_point(bc + np.array([0, 2.0, 0]), (0, -1.0, 0), t_max=4.0)
    if q is not None:  # raised diamond badge on the front panel
        nq = grad(f, q)
        Md = np.stack([_n(np.array([1.0, 0, 0]) - nq * nq[0]), np.array([0, 0, 1.0]), nq], 1) @ np.array(
            [[math.cos(math.pi / 4), -math.sin(math.pi / 4), 0], [math.sin(math.pi / 4), math.cos(math.pi / 4), 0], [0, 0, 1]])
        f.add(Box(q + nq * 0.05, (0.75, 0.75, config.fdm_min(0.2, 0.45)), 0.08, Md), k=0.04)
    cloth_noise(f, J, seed, amp=0.03, cell=1.3, keep_clear=[(hc, 4.5), (rh, 2.0), (lh, 2.0), (J["chest"], 4.5)])
    # ---- cloak behind, from the shoulders; clasps
    f.apply(cloak, "add", 0.3)
    # the cloak's top drapes over the shoulders and closes round the back of the neck: a sloping yoke from
    # the skirt's top edge up behind the gorget, a soft rolled collar, folds fanning from the collar
    yc = np.array([pel[0] - 0.1, pel[1] + 1.2, z_sh])
    nk = J["neck"]
    yoke = Union([Ellipsoid(yc, np.array([4.1 * s + 0.8, 2.95 * s + 0.8, 1.9 * s]), _basis((0, 0, 1.0), (0, -1.0, 0))),
                  Ellipsoid(nk - up_c * 0.3 * s + fwd_c * 0.05 * s, np.array([2.4, 2.2, 2.45]) * s, Rc)], k=1.5 * s)
    behind = Plane(nk + fwd_c * 0.1 * s, fwd_c)
    f.add(Inter(Inter(yoke, behind, 0.4), Plane(np.array([0, 0, z_sh - 0.3]), (0, 0, -1.0)), 0.3), k=1.1)
    col = []
    for a in np.linspace(-1.5, 1.5, 13):
        d = _n(np.cos(a) * -fwd_c + np.sin(a) * (Rc @ np.array([1.0, 0, 0])))
        q = f.surface_point(nk + up_c * (1.0 * s - 0.45 * abs(a)), d, t_max=6.0)
        if q is not None:
            col.append(q)
    cr = config.fdm_pick(0.5, 0.62) * s
    for i, (a_, b_) in enumerate(zip(col[:-1], col[1:])):
        if np.linalg.norm(b_ - a_) < 2.0:  # the collar thins out where it tucks under the pauldrons
            ra = cr * min(1.0, 0.45 + 0.55 * min(i, len(col) - 1 - i) / 2.0)
            rb = cr * min(1.0, 0.45 + 0.55 * min(i + 1, len(col) - 2 - i) / 2.0)
            f.add(Cone(a_, b_, ra, rb), k=0.3)
    hem = []  # rolled hem following the folds
    for a in np.radians(np.arange(-180, 181, 10)):
        th = (a - cloak.yaw + math.pi) % (2 * math.pi) - math.pi
        if abs(th) < cloak.o1 + 0.03:
            continue
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        zh = cloak.zb + 0.35 + cloak.hem_amp * (math.sin(5 * th + 1.3) + 0.4 * math.sin(13 * th + 0.4))
        q = f.surface_point(np.array([pel[0] - 0.1, pel[1] + 1.1, zh]), d, t_max=10.0)
        if q is not None:
            hem.append(q)
    for a_, b_ in zip(hem[:-1], hem[1:]):
        if np.linalg.norm(b_ - a_) < 2.5:
            f.add(Cone(a_, b_, config.fdm_pick(0.55, 0.8)), k=0.25)
    for e in (col[0], col[-1]) if len(col) > 1 else ():  # clasps where it fastens at each shoulder
        q = f.surface_point(e - fwd_c * 1.5 + up_c * 0.3, fwd_c + up_c * 0.6, t_max=4.0)
        if q is not None:
            nq = grad(f, q)
            f.add(Disc(q + nq * 0.2, nq, 0.75, config.fdm_pick(0.45, 0.8), rr=0.15), k=0.05)
            f.add(Sphere(q + nq * 0.4, 0.42), k=0.05)
    # ---- pauldrons, vambrace cuffs, cuisses, poleyns, greaves, sabatons
    pt = config.fdm_pick(0.02, 0.06)  # near-hard unions keep the plate steps crisp
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        out = _n(Rc @ np.array([sx * 1.0, 0, 0.45]))
        outp = _n(out - ax * (out @ ax))
        dc = sh + out * 0.3 * s + up_c * 0.25
        # pauldron: a flatter cap cut square at its lower edge and four lames over the top and outside of
        # the arm, each flaring to a proud lower edge that overlaps the next (no dome and stacked rings)
        cap = Ellipsoid(dc, np.array([2.15, 2.2, 1.15]) * s, _basis(out, fwd_c))
        f.add(Inter(cap, Plane(sh + ax * 1.05 * s, ax), 0.05), k=0.12)
        if not config.FDM:
            rim = []
            for a_ in np.linspace(-1.35, 1.35, 11):
                d = _n(outp * math.cos(a_) + np.cross(ax, outp) * math.sin(a_))
                q = f.surface_point(sh + ax * 0.92 * s, d, t_max=4.0)
                if q is not None:
                    rim.append(q)
            rim = [q for q in rim if abs((q - sh) @ ax - 0.92 * s) < 0.5]
            for q0, q1 in zip(rim[:-1], rim[1:]):
                if np.linalg.norm(q1 - q0) < 1.2:
                    f.add(Cone(q0, q1, 0.13), k=0.04)
        for k_ in range(4):
            t0 = (0.95 + 0.56 * k_) * s
            c0, c1 = sh + ax * t0 + outp * 0.12, sh + ax * (t0 + 0.72 * s) + outp * 0.12
            r0, r1 = (1.52 - 0.09 * k_) * s, (1.72 - 0.09 * k_) * s
            f.add(Inter(Cone(c0, c1, r0, r1), Plane(sh - outp * 0.55 * s, -outp), 0.04), k=pt)
            for a_ in (-1.15, 1.15):  # rivets near the front and back ends of each lame
                d = _n(outp * math.cos(a_) + np.cross(ax, outp) * math.sin(a_))
                q = f.surface_point(lerp(c0, c1, 0.5), d, t_max=3.0)
                if q is not None and not config.FDM:
                    f.add(Sphere(q, 0.09), k=0.02)
        wr = J[("wrist", sx)]
        axf = _n(wr - el)
        f.add(Cone(el + axf * 0.6, wr + axf * 0.1, 1.15 * s, 0.95 * s), k=0.08)  # vambrace
        f.add(Torus(wr + axf * 0.05, axf, 0.93 * s, rf(0.18)), k=0.03)
        if not config.FDM:  # elbow cop: a small rounded plate over the point of the elbow
            eo = _n(el - lerp(sh, wr, 0.5))
            f.add(Ellipsoid(el + eo * 0.55 * s, np.array([0.8, 0.8, 0.42]) * s, _basis(eo, axf)), k=0.1)
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        kfw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        side_k = np.cross(kfw, (0, 0, 1.0))
        th_ax = _n(kn - hp)
        # cuisse: a plate shell over the front and outside of the thigh, its lower edge rolled above the knee
        cf = _n(kfw * 0.85 - side_k * sx * 0.55)
        ca, cb = lerp(hp, kn, 0.18), kn - th_ax * 0.55 * s
        cuisse = Inter(Cone(ca, cb, 1.72 * s, 1.42 * s), Plane(lerp(ca, cb, 0.5) - cf * 0.15 * s, -cf), 0.15)
        f.add(cuisse, k=pt)
        f.add(Inter(Torus(cb, th_ax, 1.42 * s, rf(0.16)), Plane(cb - cf * 0.25 * s, -cf), 0.05), k=0.03)
        f.add(Ellipsoid(kn + kfw * 0.62 * s, np.array([1.15, 0.65, 1.15]) * s, _basis(kfw, (0, 0, 1.0))[:, [0, 2, 1]]), k=0.15)  # poleyn
        f.add(Torus(kn + kfw * 0.75 * s, kfw, 0.95 * s, rf(0.16)), k=0.04)
        f.add(Ellipsoid(kn + kfw * 0.2 * s - side_k * sx * 0.85 * s, np.array([0.45, 0.8, 0.8]) * s), k=0.2)  # side wing
        sh_ax = _n(an - kn)
        g0, g1 = kn + sh_ax * 0.95, an - sh_ax * 0.1
        f.add(Cone(g0, g1, 1.28 * s, 1.0 * s), k=0.12)  # greave, a smooth closed tube
        f.add(Torus(g1, sh_ax, 0.98 * s, rf(0.14)), k=0.03)  # rolled lower edge over the instep
        # sabatons: four overlapping lames stepping down from the ankle to the toe cap
        for j in range(4):
            x = (0.3 + 0.58 * j) * s
            top = f.surface_point(np.array([an[0], an[1], g + 0.55]) + kfw * x, (0, 0, 1.0), t_max=1.9 * s)
            if top is None:
                continue
            nrm = _n(kfw * (0.35 + 0.2 * j) + np.array([0, 0, 1.0]))
            c0 = top + nrm * config.fdm_pick(0.0, 0.08) + kfw * 0.15 * s
            f.add(Ellipsoid(c0, np.array([1.08 - 0.07 * j, 0.62, config.fdm_pick(0.26, 0.5)]) * np.array([s, s, 1.0]),
                            _basis(nrm, side_k)[:, [1, 0, 2]]), k=pt)
    # ---- longsword in salute, ornate guard
    tip = rh + sax_up * (BLADE + 0.9 + GRIP / 2)
    g_, gc, pc = longsword(f, tip, -sax_up, (0.0, -1.0, 0.0), blade=BLADE, grip=GRIP)
    nn = _n(np.array([0.0, -1.0, 0.0]) - sax_up * (np.array([0.0, -1.0, 0.0]) @ sax_up))
    wd = np.cross(nn, -sax_up)
    for sg in (-1, 1):  # swept wing tips on the quillons
        e = g_ - sax_up * (0.55 - 0.08 * 7.84) + wd * sg * 2.8
        f.add(Cone(e, e + wd * sg * 0.35 - sax_up * 0.8, rf(0.34), rf(0.26)), k=0.05)
    f.add(Plate(g_ - sax_up * 0.75, -sax_up, wd, [(0.0, -0.42), (1.25, 0.0), (0.0, 0.42)], config.fdm_pick(0.85, 1.25), rr=0.12), k=0.05)  # langet
    INFO["sword_tip"] = float(tip[2] - H)
    # ---- heater shield on the left forearm
    el, wr = J[("elbow", 1)], J[("wrist", 1)]
    fa = lerp(el, wr, 0.55)
    t_s = config.fdm_pick(0.85, 1.2)
    sc_c = fa + sh_n * (1.1 * s + t_s / 2 + 0.25) + np.array([0, 0, -0.9])
    heater_shield(f, sc_c, sh_n, (0, 0, 1.0))
    axf = _n(wr - el)
    for t_ in (0.3, 0.85):
        f.add(Torus(lerp(el, wr, t_), axf, 1.1 * s, rf(0.3)), k=0.06)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float((hc + hR @ np.array([0, 0.2, 0.8 + 0.62]))[2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Top of the skull table above the base top (the horns and the sword rise above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dragonborn_paladin.py",
#  "items": [
#   {"id": "detail:dragonborn_paladin", "name": "Dragonborn Paladin", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/dragonborn_paladin.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["claws", "cloak", "horns", "pauldrons", "scales", "tail"],
#     "gear": ["belt", "heater shield", "tabard"],
#     "pose": ["saluting"],
#     "race": ["dragonborn"],
#     "role": ["paladin"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
