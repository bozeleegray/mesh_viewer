"""Violet Fungus, Medium, 25 mm base: a man-high toadstool that shuffles across the cave floor on its root
mat and lashes at prey with rotting tendrils.

Pose: the fungus leans a little toward the viewer, its broad cap tipped forward and to its right. Four
tendrils sprout from the stalk below the ring. The front-right tendril rears up and forward in an S with a
hooked, curling tip, ready to strike; the left one sweeps out sideways with its tip drooping; the rear one
hangs and trails back over the floor; the front-left one creeps low along the ground and coils round the
skull of an earlier victim.

Body: a thick fibrous stalk, swollen in the middle, rising from a flared foot that splits into a mat of
lumpy rootlets spreading over the floor. Fibrous striations of uneven length wander and twist up the stalk.
Two thirds of the way up hangs the annulus, a thin membranous skirt in soft pleats with a ragged, torn hem. The cap is a broad, lumpy, slightly lopsided
dome, an even shell with a wavy flat-cut rim and a straight inner rim wall (no thin wedge at the lip); its
top is studded with flat, irregular veil patches (the violet blotches of the creature), and its underside is hollow
with radial gill grooves round the stalk apex. FDM mode drops the stalk fibre grooves and blister pits.

Tendrils (realism pass): each one seamless tube tapering from 0.85 mm to the feature minimum, swelling and
pinching irregularly along its length, with sunken rot blisters (some burst), the tips curled.

Base (earth): a half-buried skull with a rusted, dented open helm beside it, a long bone, a clump of young
button mushrooms (the fungus's spawn) at the back, rot patches of fungal growth on the soil, and pebbles.

Conventions: millimetres, Z up, the fungus faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.imp import _n, _perp, _rf
from detailed.kobold import catmull
from detailed.parts import bone_ops, skull_ops
from detailed.canine import FlatCone
from detailed.undead import Tube

META = {"name": "Violet Fungus", "diam": 25.0, "size": "M", "height": 22.0, "color": (146, 112, 168)}
TAGS = {"category": "monster", "race": "violet fungus", "creature_type": "plant", "role": "monster",
        "weapons": [], "gear": ["skull", "rusted helm", "bone"], "armor": "none", "features": ["mushroom cap",
        "stalk", "tendrils"], "pose": "leaning"}


def _chain(ops, pts, r0, r1, k=0.08, disp=None, amp=0.0):
    """Tapered tube along a dense point list."""
    n = len(pts)
    for i in range(n - 1):
        ra = r0 + (r1 - r0) * i / (n - 1)
        rb = r0 + (r1 - r0) * (i + 1) / (n - 1)
        p = Cone(pts[i], pts[i + 1], ra, rb)
        ops.add(Displace(p, disp, amp) if disp is not None else p, k)


def _resample(pts, step):
    """Resample a polyline to roughly uniform spacing."""
    pts = np.asarray(pts, float)
    seg = np.linalg.norm(np.diff(pts, axis=0), axis=1)
    s = np.concatenate([[0.0], np.cumsum(seg)])
    n = max(2, int(math.ceil(s[-1] / step)) + 1)
    t = np.linspace(0.0, s[-1], n)
    return np.stack([np.interp(t, s, pts[:, k]) for k in range(3)], 1)


# ------------------------------------------------------------------ stalk
def _stalk_axis(T):
    """Centre line of the stalk from the foot to the cap apex (slight S, leaning forward-right)."""
    ctrl = [(0.0, 0.6, T - 0.3), (0.1, 0.5, T + 4.0), (-0.3, 0.0, T + 8.5), (-0.5, -0.6, T + 12.5),
            (-0.6, -1.1, T + 15.6)]
    return _resample(catmull(ctrl, 8), 0.35)


def _stalk_radius(s):
    """Stalk radius at fraction s of its length: flared foot, swollen middle, narrower neck."""
    foot = 1.6 * math.exp(-((s / 0.07) ** 2))
    belly = 0.35 * math.exp(-(((s - 0.4) / 0.18) ** 2))
    return 2.0 - 0.35 * s + foot + belly


def _axis_at(axis, s):
    i = min(int(s * (len(axis) - 1)), len(axis) - 2)
    u = s * (len(axis) - 1) - i
    p = axis[i] * (1 - u) + axis[i + 1] * u
    t = _n(axis[i + 1] - axis[i])
    return p, t


# ------------------------------------------------------------------ tendrils
def _tendril_ops(ops, det, cut, pts, r0, r1, skin, rng):
    """Realism pass: one seamless tendril (Tube) whose radius swells and pinches irregularly as it tapers
    (no ring cuts, no bead at every sample), drawn to a fine curled tip; sunken rot blisters (flattened,
    surface-aligned lumps, some with a burst pit) scattered along it instead of round balls."""
    pts = np.asarray(pts, float)
    n = len(pts)
    us = np.linspace(0.0, 1.0, n)
    ph = rng.uniform(0, 2 * math.pi)
    rs = []
    for u in us:
        base = r1 + (r0 - r1) * (1 - u) ** 1.25
        wob = 1.0 + 0.12 * math.sin(11.0 * u + ph) * (1 - u) + 0.06 * math.sin(23.0 * u + 2 * ph)
        rs.append(max(r1, base * wob))
    ops.add(Displace(Tube(pts, rs), skin, 0.04), 0.14)
    pr = config.fdm_pick(0.3, 0.5)
    for i in range(3, int(n * 0.8)):
        r = rs[i]
        if rng.uniform() > 0.3 or r < 0.45:
            continue
        t = _n(pts[min(i + 1, n - 1)] - pts[i - 1])
        side = _perp(rng.normal(size=3), t)
        b = _rf(pr * rng.uniform(0.8, 1.2) * min(1.0, r / 0.7 + 0.2))
        c = pts[i] + side * (r - b * 0.25)
        M = np.stack([_perp(t, side), np.cross(side, _perp(t, side)), side], 1)
        det.add(Ellipsoid(c, (b * 1.3, b, max(b * 0.55, config.fdm_pick(0.2, 0.5))), M), 0.06)
        if not config.FDM and b > 0.28 and rng.uniform() < 0.5:
            cut.add(Sphere(c + side * b * 0.5, b * 0.42), 0.03)                    # burst blister


def _clamp_footprint(pts, rmax, zmin):
    for q in pts:
        rr = math.hypot(q[0], q[1])
        if rr > rmax:
            q[:2] *= rmax / rr
        q[2] = max(q[2], zmin)
    return pts


# ------------------------------------------------------------------ build
def build(seed=3141):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    T = H
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 24.0), config.vox(0.095))
    n1 = Noise3(0.35, seed + 1)
    n2 = Noise3(1.4, seed + 2)
    n3 = Noise3(0.15, seed + 3)
    n4 = Noise3(2.6, seed + 4)

    def skin(X, Y, Z):
        return 0.03 * n3(X, Y, Z) + 0.035 * n1(X, Y, Z)

    def flesh(X, Y, Z):
        return 0.08 * n1(X, Y, Z) + 0.04 * n3(X, Y, Z) + 0.12 * n2(X, Y, Z)

    def bark(X, Y, Z):
        return 0.05 * n1(X, Y, Z) + 0.025 * n3(X, Y, Z) + 0.03 * n2(X, Y, Z)

    def soil(X, Y, Z):
        return 0.06 * n2(X, Y, Z) + 0.03 * n3(X, Y, Z)

    axis = _stalk_axis(T)
    na = len(axis)
    rmax = R_top - 1.1

    # --------------------------------------------------------------- root mat
    ops = OpList()
    for i in range(8):
        th = math.radians(20 + 45 * i + rng.uniform(-12, 12))
        d = np.array([math.cos(th), math.sin(th), 0.0])
        L = rng.uniform(4.6, 6.6)
        if d[1] < -0.5:  # shorter in front, the skull sits there
            L *= 0.75
        c0 = axis[0] + d * 2.4 + np.array([0, 0, 1.1])
        ctrl = [c0, c0 + d * L * 0.35 + np.array([0, 0, -0.7]),
                c0 + d * L * 0.7 + _perp(np.cross(d, (0, 0, 1)), d) * rng.uniform(-0.8, 0.8) + np.array([0, 0, -1.0]),
                c0 + d * L + np.array([0, 0, -1.1])]
        pts = _clamp_footprint(_resample(catmull(ctrl, 6), 0.3), rmax + 0.4, T + 0.25)
        _chain(ops, pts, config.fdm_pick(0.9, 1.0), _rf(0.32), k=0.25, disp=flesh, amp=0.12)
        if rng.uniform() < 0.6:  # a side rootlet
            j = len(pts) // 2
            sd = _n(d + np.cross((0, 0, 1), d) * rng.choice([-1, 1]) * 0.9)
            sp = _clamp_footprint(_resample([pts[j], pts[j] + sd * 1.6 + np.array([0, 0, -0.2]),
                                             pts[j] + sd * 2.8 + np.array([0, 0, -0.3])], 0.3), rmax + 0.4, T + 0.22)
            _chain(ops, sp, config.fdm_pick(0.5, 0.65), _rf(0.3), k=0.15)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- stalk
    ops = OpList()
    for i in range(na - 1):
        s0, s1 = i / (na - 1), (i + 1) / (na - 1)
        ops.add(Displace(Cone(axis[i], axis[i + 1], _stalk_radius(s0), _stalk_radius(s1)), bark, 0.1), 0.25)
    f.apply_ops(ops.ops)
    # fibre grooves
    cut = OpList()
    gw = config.fdm_pick(0.12, 0.2)
    for g in range(0 if config.FDM else 26):  # FDM: no fibre grooves
        # realism pass: fibrous striations of uneven length and spacing that wander and twist up the stalk,
        # some splitting the flesh higher up, instead of 16 even, ruler-straight flutes
        ph = 2 * math.pi * g / 26 + rng.uniform(-0.1, 0.1)
        s0 = rng.uniform(0.12, 0.4)
        s1 = min(0.95, s0 + rng.uniform(0.25, 0.6))
        wig = rng.uniform(0, 6)
        line = []
        for s in np.linspace(s0, s1, 22):
            p, t = _axis_at(axis, s)
            u = _perp((1, 0, 0), t)
            v = np.cross(t, u)
            q = ph + 0.55 * s + 0.05 * math.sin(14 * s + wig)
            line.append(p + (u * math.cos(q) + v * math.sin(q)) * (_stalk_radius(s) + 0.05))
        w = gw * rng.uniform(0.75, 1.15)
        prof = [w * (0.4 + 0.6 * math.sin(math.pi * j / 21)) for j in range(22)]  # fades in and out
        cut.add(Tube(np.array(line), prof), 0.05)
    f.apply_ops([("sub", p, k) for _o, p, k in cut.ops])

    # --------------------------------------------------------------- ring (annulus): drooping flaps
    ops = OpList()
    s_ring = 0.72
    pr_, tr_ = _axis_at(axis, s_ring)
    rr = _stalk_radius(s_ring)
    u0 = _perp((1, 0, 0), tr_)
    v0 = np.cross(tr_, u0)
    # realism pass: the annulus is a thin membranous skirt torn from the cap margin, flaring and hanging
    # down in soft pleats with a ragged, uneven hem (overlapping tapered gores), instead of a ring of
    # puffy lobes
    t_flap = config.fdm_pick(0.62, 1.0)
    n_g = 26
    torn = set(rng.choice(n_g, 3, replace=False).tolist())
    for i in range(n_g):
        q = 2 * math.pi * i / n_g + rng.uniform(-0.05, 0.05)
        out = u0 * math.cos(q) + v0 * math.sin(q)
        tang = np.cross(tr_, out)
        pleat = 0.14 * (1 if i % 2 else -1) + rng.uniform(-0.05, 0.05)
        a0 = pr_ + out * (rr + 0.05) + tr_ * 0.25
        L = 0.9 if i in torn else rng.uniform(1.2, 2.6) * (1.0 + 0.15 * math.sin(2 * q))   # lopsided, torn
        flare = rng.uniform(0.2, 0.55) + 0.12 * L
        a1 = pr_ + out * (rr + 0.15 + flare + pleat) - tr_ * L + tang * rng.uniform(-0.2, 0.2)
        w1 = rng.uniform(0.3, 0.6)
        ops.add(FlatCone(a0, a1, 0.4, _rf(w1), t_flap, side=tang, rr=0.4 * t_flap), 0.1)
    ops.add(Displace(Cone(pr_ - tr_ * 0.1, pr_ + tr_ * 0.45, rr + 0.3, rr + 0.1), skin, 0.04), 0.2)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- cap
    apex = axis[-1]
    cap_tilt = rot_matrix(-12, -9, 0)            # tipped forward (toward -Y) and to its right
    cz = apex + cap_tilt @ np.array([0.0, 0.0, 0.6])
    cap_up = cap_tilt @ np.array([0.0, 0.0, 1.0])
    CR, CH = 6.6, 3.5
    t_cap = config.fdm_pick(1.3, 1.6)      # even shell thickness of the dome
    lip = 0.9                              # rim hangs this far below the cap centre

    def rim_wave(X, Y, Z):
        return 0.22 * n4(X, Y, Z) + 0.08 * n2(X, Y, Z) + 0.03 * n3(X, Y, Z)

    ops = OpList()
    ops.add(Displace(Ellipsoid(cz, (CR, CR * 0.96, CH), cap_tilt), rim_wave, 0.3), 0.5)
    for _ in range(5):  # lumps that make the dome lopsided
        a = rng.uniform(0, 2 * math.pi)
        rl = rng.uniform(1.5, 3.8)
        p = cz + cap_tilt @ np.array([rl * math.cos(a), rl * math.sin(a), CH * math.sqrt(max(1 - (rl / CR) ** 2, 0)) - 1.0])
        ops.add(Ellipsoid(p, (1.8, 1.6, 1.0), cap_tilt), 0.9)
    f.apply_ops(ops.ops)
    inner_c = cz
    IH = CH - t_cap
    f.apply_ops([("sub", Ellipsoid(cz, (CR - t_cap, CR * 0.96 - t_cap, IH), cap_tilt), 0.3),
                 ("sub", Ellipsoid(cz - cap_up * lip, (CR - t_cap, CR * 0.96 - t_cap, IH), cap_tilt), 0.3),  # straight inner rim wall
                 ("sub", Displace(Box(cz - cap_up * (lip + 1.4), (10.0, 10.0, 1.4), 0.0, cap_tilt), rim_wave, 0.3), 0.2)])
    # stalk apex filling the cap hollow
    ops = OpList()
    for i in range(int(na * 0.55), na - 1):  # re-seat the upper stalk the hollow cut away
        s0, s1 = i / (na - 1), (i + 1) / (na - 1)
        ops.add(Displace(Cone(axis[i], axis[i + 1], _stalk_radius(s0), _stalk_radius(s1)), bark, 0.1), 0.25)
    ops.add(Displace(Cone(axis[-3], inner_c + cap_up * (IH - 0.3), _stalk_radius(0.97), 1.6), flesh, 0.1), 0.6)
    f.apply_ops(ops.ops)
    # radial gill grooves on the underside
    cut = OpList()
    gw = config.fdm_pick(0.12, 0.2)
    n_gill = 22 if not config.FDM else 16
    a1 = CR - t_cap
    for g in range(n_gill):
        q = 2 * math.pi * g / n_gill
        line = []
        for r in np.linspace(3.0, a1 - 0.35, 6):
            zz = IH * math.sqrt(max(1 - (r / a1) ** 2, 0.0))
            line.append(inner_c + cap_tilt @ np.array([r * math.cos(q), r * 0.96 * math.sin(q), zz + 0.02]))
        for a, b in zip(line[:-1], line[1:]):
            cut.add(Cone(a, b, gw), 0.03)
    f.apply_ops([("sub", p, k) for _o, p, k in cut.ops])
    # warty scales on top of the cap
    ops = OpList()
    for _ in range(64):  # realism pass: flat, irregular veil patches, larger and denser toward the centre
        a = rng.uniform(0, 2 * math.pi)
        rl = CR * math.sqrt(rng.uniform(0.0, 0.8))
        zz = CH * math.sqrt(max(1 - (rl / CR) ** 2, 0.0))
        nrm = _n(cap_tilt @ np.array([rl * math.cos(a) / CR ** 2, rl * math.sin(a) / CR ** 2, zz / CH ** 2]))
        p = cz + cap_tilt @ np.array([rl * math.cos(a), rl * 0.96 * math.sin(a), zz]) - nrm * 0.12
        rs = config.fdm_pick(rng.uniform(0.5, 0.95), rng.uniform(0.6, 0.9)) * (1.0 - 0.45 * rl / CR)
        tx = _perp(rng.normal(size=3), nrm)
        ops.add(Displace(Ellipsoid(p + nrm * 0.05, (rs * rng.uniform(1.0, 1.4), rs * 0.8, max(rs * 0.38, config.fdm_pick(0.3, 0.5))), np.stack([tx,
                                                                           np.cross(nrm, tx), nrm], 1)),
                         skin, 0.04), 0.12)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- tendrils
    s_t = 0.52
    root, tt = _axis_at(axis, s_t)
    rs_ = _stalk_radius(s_t)
    skull_c = np.array([-4.6, -6.9, T + 1.0])
    specs = {
        # front-right: rears up and forward, S-curve, hooked tip
        "strike": [(-0.6, -0.8, 0.2), (-2.6, -2.0, 0.8), (-4.6, -3.2, 1.8), (-6.0, -4.8, 2.8), (-6.4, -6.6, 3.2),
                   (-5.4, -7.6, 2.6), (-4.8, -7.2, 1.8)],
        # left: sweeps out sideways, tip drooping
        "sweep": [(0.8, -0.2, 0.1), (3.0, -0.6, 0.9), (5.6, -1.4, 2.4), (7.6, -2.2, 2.0), (8.6, -3.2, 0.4),
                  (8.4, -4.0, -0.6)],
        # rear: hangs and trails over the floor
        "trail": [(0.3, 0.8, -0.1), (1.6, 2.8, -1.6), (2.4, 4.6, -4.4), (2.0, 6.6, -6.6), (0.8, 8.4, -6.9),
                  (-0.6, 9.4, -6.7)],
    }
    ops, det, cut = OpList(), OpList(), OpList()
    r0 = config.fdm_pick(0.85, 0.95)
    for key, ctrl in specs.items():
        pts = [root + np.array(c) * np.array([1, 1, 1]) for c in ctrl]
        pts[0] = root + _n(np.array(ctrl[0]) * np.array([1, 1, 0]) + 1e-6) * (rs_ - 0.3)
        pts = _clamp_footprint(_resample(catmull(pts, 7), 0.3), rmax, T + 0.5)
        _tendril_ops(ops, det, cut, pts, r0, _rf(0.3), skin, rng)
    # front-left: creeps along the ground and coils round the skull
    ctrl = [root + _n(np.array([-0.2, -1.0, 0.0])) * (rs_ - 0.3), root + np.array([-0.3, -2.2, -1.6]),
            np.array([-1.6, -4.4, T + 1.0]), np.array([-3.2, -5.4, T + 0.65])]
    ang0 = math.atan2(-5.4 - skull_c[1], -3.2 - skull_c[0])
    for j in range(1, 9):  # spiral round the skull, rising over its crown
        a = ang0 - j * 0.62
        rr_ = 2.0 - 0.06 * j
        ctrl.append(skull_c + np.array([rr_ * math.cos(a), rr_ * math.sin(a), -0.3 + 0.32 * j]))
    pts = _clamp_footprint(_resample(catmull(ctrl, 6), 0.3), rmax, T + 0.5)
    _tendril_ops(ops, det, cut, pts, r0, _rf(0.3), skin, rng)
    f.apply_ops(ops.ops)
    f.apply_ops(det.ops)
    f.apply_ops([("sub", p, k) for _o, p, k in cut.ops])
    # stalk swellings where the tendrils sprout
    ops = OpList()
    for d in ((-0.6, -0.8), (0.8, -0.2), (0.3, 0.8), (-0.2, -1.0)):
        dd = _n(np.array([d[0], d[1], 0.0]))
        ops.add(Displace(Ellipsoid(root + dd * (rs_ - 0.1), (0.9, 0.9, 0.75)), flesh, 0.08), 0.4)
    f.apply_ops(ops.ops)
    # pustules / budding buttons on the lower stalk
    ops = OpList()
    for _ in range(9):
        s = rng.uniform(0.08, 0.45)
        p, t = _axis_at(axis, s)
        a = rng.uniform(0, 2 * math.pi)
        u = _perp((1, 0, 0), t)
        v = np.cross(t, u)
        o = u * math.cos(a) + v * math.sin(a)
        ops.add(Sphere(p + o * (_stalk_radius(s) + 0.05), rng.uniform(0.35, 0.6)), 0.15)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- base dressing
    ops = OpList()
    ops.ops += skull_ops(skull_c, yaw=25.0, pitch=8.0, roll=6.0, scale=config.fdm_pick(0.7, 0.8), decay_seed=seed)
    ops.add(Displace(Ellipsoid(skull_c + np.array([0, 0, -1.1]), (2.0, 1.8, 0.5)), soil, 0.08), 0.4)  # half-buried
    # rusted, dented open helm lying on its side
    hc = np.array([5.6, -5.9, T + 1.4])
    hR = rot_matrix(80, 0, -35)
    t_helm = config.fdm_pick(0.6, 1.05)
    f.apply_ops(ops.ops)
    f.apply_ops([("add", Displace(Ellipsoid(hc, (1.9, 1.9, 2.1), hR), lambda X, Y, Z: 0.08 * n2(X, Y, Z), 0.08), 0.0)])
    f.apply_ops([("sub", Ellipsoid(hc - hR @ np.array([0, 0, 0.35]), (1.9 - t_helm, 1.9 - t_helm, 2.1 - t_helm), hR), 0.05),
                 ("sub", Box(hc - hR @ np.array([0, 0, 2.55]), (3.0, 3.0, 2.0), 0.0, hR), 0.0),
                 ("sub", Sphere(hc + hR @ np.array([1.6, 0.6, 0.8]), 0.7), 0.4)])  # dent
    ops = OpList()
    rim = [hc - hR @ np.array([0, 0, 0.55]) + hR @ np.array([1.85 * math.cos(q), 1.85 * math.sin(q), 0])
           for q in np.linspace(0, 2 * math.pi, 19)]
    _chain(ops, rim, config.fdm_pick(0.32, 0.5), config.fdm_pick(0.32, 0.5), k=0.08)
    ops.add(Cone(hc + hR @ np.array([0, -1.75, 0.6]), hc + hR @ np.array([0, -1.6, -1.9]), config.fdm_pick(0.34, 0.5)), 0.1)  # nasal bar
    ops.add(Sphere(hc + hR @ np.array([0, -0.4, 2.0]), 0.45), 0.3)  # crown knob
    # long bone
    ops.ops += bone_ops((1.6, -9.0, T + 0.4), (6.2, -8.2, T + 0.45), r=0.5, knob=0.8)
    # spawn: clump of young button mushrooms at the back
    buttons = (((-6.4, 5.6), 2.4, 1.05), ((-7.6, 4.2), 1.6, 0.8), ((-5.4, 7.0), 1.2, 0.65),
               ((6.8, 5.4), 1.9, 0.9), ((7.8, 3.9), 1.1, 0.6))
    for (x, y), hgt, cr in buttons:
        b = np.array([x, y, T + 0.1])
        tp = np.array([x + 0.2, y + 0.15, T + hgt])
        ops.add(Cone(b, tp, config.fdm_pick(0.5, 0.6), config.fdm_pick(0.38, 0.5)), 0.15)
        ops.add(Displace(Ellipsoid(tp + np.array([0, 0, 0.1]), (cr, cr, cr * 0.7)), skin, 0.04), 0.12)
        for _ in range(3):
            a = rng.uniform(0, 2 * math.pi)
            ops.add(Sphere(tp + np.array([cr * 0.5 * math.cos(a), cr * 0.5 * math.sin(a), cr * 0.55]), 0.22 * cr + 0.12), 0.06)
    # rot patches: lumpy fungal growth on the soil
    for (x, y), rx, ry in (((-2.2, 7.4), 1.8, 1.2), ((8.6, -0.6), 1.2, 1.6), ((-8.4, -1.4), 1.4, 1.1)):
        ops.add(Displace(Ellipsoid((x, y, T + 0.05), (rx, ry, 0.45)), lambda X, Y, Z: 0.2 * n4(X, Y, Z) + 0.08 * n1(X, Y, Z), 0.2), 0.35)
    for c, r in (((-9.2, 2.8), 0.6), ((9.4, -4.2), 0.5), ((-1.0, -9.6), 0.45), ((3.4, 9.2), 0.55),
                 ((-8.0, -5.0), 0.42)):
        ops.add(Displace(Ellipsoid((c[0], c[1], T + 0.12), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
                         lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.15)
    f.apply_ops(ops.ops)
    cut = OpList()  # gills under the button caps
    for (x, y), hgt, cr in buttons[:2] + buttons[3:4]:
        tp = np.array([x + 0.2, y + 0.15, T + hgt])
        cut.add(Ellipsoid(tp - np.array([0, 0, 0.4]), (cr * 0.7, cr * 0.7, 0.22)), 0.06)
    f.apply_ops([("sub", p, k) for _o, p, k in cut.ops])
    ops = OpList()
    for (x, y), hgt, cr in buttons[:2] + buttons[3:4]:
        tp = np.array([x + 0.2, y + 0.15, T + hgt])
        ops.add(Cone(tp - np.array([0, 0, 0.9]), tp, config.fdm_pick(0.38, 0.5)), 0.05)
    f.apply_ops(ops.ops)

    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + fig
    FIG_TOP = out.bounding_box()[5] - H
    return out


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/violet_fungus.py",
#  "items": [
#   {"id": "detail:violet_fungus", "name": "Violet Fungus", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/violet_fungus.jpg", "hp": 18, "armor_class": 5, "challenge": 0.25, "stat_block": "Violet Fungus (SRD 5.1)", "engraved": "HP 18",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "damage": ["necrotic"],
#     "environment": ["caves", "forest", "swamp", "underdark"],
#     "features": ["mushroom cap", "stalk", "tendrils"],
#     "gear": ["bone", "rusted helm", "skull"],
#     "pose": ["leaning"],
#     "race": ["violet fungus"],
#     "role": ["monster"],
#     "theme": ["mushroom"]}}
#  ]}
# ///
