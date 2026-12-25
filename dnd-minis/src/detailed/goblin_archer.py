"""Goblin Archer (#52), Small, 25 mm base: a lean, wiry goblin skirmisher at full draw, standing side-on to
the target with its left shoulder leading. The bow arm is extended almost straight from the shoulder with
the elbow rotated down and out; the drawing hand hooks the string with three fingers (index above the
arrow, two below) and anchors under the corner of the mouth, the draw forearm in line with the arrow and
the elbow raised behind the head. The feet are planted across the line of the shot, knees flexed by IK,
the pelvis shifted over the forward (left) foot and the trunk pitched a little into the shot, the head
turned to look down the shaft.

Body and head are the lean goblin of the Goblin (scimitar) (`goblin_scimitar.py`): a sloping-browed face
with deep-set lidded eyes, a long hooked nose, an underbite with uneven fangs, wrinkles and warts; long
swept-back ears with helix, antihelix, concha and notches (the right ear torn); ribs under taut skin with
a costal arch and sternal furrow, clavicles, scapulae and vertebra knobs; stringy deltoids, thin biceps and
triceps, knobbly elbows, forearm tendons and bony wrists; quadriceps, hamstrings, knobbly knees, tibial
crest and lean calves; long-toed feet with knuckles and hooked nails; knuckled three-segment fingers.

Gear: a cloth cowl, its hood thrown back and bunched on the nape, the collar over the shoulders draped in
radial folds with a ragged hem, so the bare head and ears stay free; a belted cloth kilt hanging in folds to mid-thigh with a torn hem and a hide
flap behind; a leather bracer laced on the bow forearm; cloth wraps spiralling round the shins and the
draw forearm. Bow: a self bow with a thick, wrapped riser, flat limbs tapering toward static recurved
tips with horn nocks, bent back at full draw, and a string from both tips to the drawing fingers. A
nocked arrow: straight shaft with a nock swelling, three swept vanes with thread bindings, an iron leaf
head on a socket. Back quiver: a stitched leather tube with a rolled, stiffened mouth behind the right
shoulder, leather grain, strap rings and a stiffening band, a capped bottom, a sling strap over the left shoulder and across the chest, and six fletched
arrows of uneven height. Earth base.

FDM: no pupils, wrinkles, scapha grooves, small ear notches, costal arch, sternal furrow or quiver stitching;
three fingers per hand; vanes, arrowhead, bow limbs and string at least 1.0 mm; the cloth wraps become a
rounded 1 mm cord half sunk into the limb instead of flat strips.

Conventions: millimetres, Z up, the archer aims along -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Local, Sphere, frame, rot_matrix
from detailed.biped import grad, lerp, rays_points, strap, tube
from detailed.bugbear import _perp
from detailed.canine import FlatCone, _basis, _n, _tip
from detailed.goblin import layer, member, skin_pass, texture
from detailed.goblin_scimitar import (Flap, arm_ops, foot_ops, head_ops, head_top, head_wrinkles,
                                      leg_ops, nape_ops, torso_ops, wrap_spiral)
from detailed.human import two_bone
from detailed.imp import _Limb
from detailed.membrane import Slab
from detailed.undead import Garment

META = {"name": "Goblin Archer", "diam": 25.0, "size": "S", "height": 19.0, "color": (118, 130, 92)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "archer", "weapons": ["bow"],
        "gear": ["quiver", "arrows", "bracer"], "armor": "none", "features": ["cowl", "pointed ears", "fangs",
        "warts"], "pose": "aiming"}
HEAD_TOP = None
Y0 = 2.0  # the figure sits back so the bow and arrow stay inside the base


# ------------------------------------------------------------------ arrows and bow
def arrow(f, nock, d, length, seed, head=True, vanes=True, cock=None):
    """Straight arrow from `nock` along d: a nock swelling, a shaft barrelled slightly toward the middle,
    three swept vanes (cock vane toward `cock`) with thread bindings at both ends, an iron leaf head on a
    socket."""
    rng = np.random.default_rng(seed)
    nock, d = np.asarray(nock, float), _n(d)
    r = config.r_haft(0.42)
    tipb = nock + d * length
    f.add(Cone(nock + d * 0.1, nock + d * length * 0.5, r, r * 1.04), k=0.03)
    f.add(Cone(nock + d * length * 0.5, tipb, r * 1.04, r * 0.96), k=0.03)
    f.add(Ellipsoid(nock + d * 0.12, (r * 1.22, r * 1.22, 0.24), _basis(d, (0, 0, 1.0))), k=0.05)  # nock swelling
    up = np.array([0, 0, 1.0]) if abs(d[2]) < 0.9 else np.array([1.0, 0, 0])
    side = _n(np.cross(d, up))
    u0 = _n(np.cross(side, d)) if cock is None else _perp(cock, d)
    w0 = np.cross(d, u0)
    if vanes:
        th = config.fdm_pick(0.62, 1.0)
        f0, f1 = 0.42, 2.0 + rng.uniform(-0.1, 0.1)  # vane from just above the nock to here
        hgt = config.fdm_pick(0.62, 0.7)
        for k_ in range(3):
            a = math.radians(120 * k_)
            rad = math.cos(a) * u0 + math.sin(a) * w0
            base = lambda t: nock + d * t + rad * r * 0.6
            top = lambda t, h: nock + d * t + rad * (r + h)
            # swept profile: low and fine at the front, full height near the back, cut square at the rear
            f.add(Slab(base(f0), base(f1), top(f0 + 0.15, hgt), th), k=0.03)
            f.add(Slab(base(f1), top(f0 + 0.15, hgt), top(lerp(f0, f1, 0.55), hgt * 0.72), th), k=0.03)
        for t_ in (f0 - 0.08, f1 + 0.06):  # thread bindings
            f.add(Cone(nock + d * (t_ - 0.07), nock + d * (t_ + 0.07), r * 1.16), k=0.02)
    if head:
        f.add(Cone(tipb - d * 0.1, tipb + d * 0.45, r * 1.18, r * 0.95), k=0.04)  # socket
        th = config.fdm_pick(0.6, 1.0)
        hs = _perp(up, d)  # blade laid flat (horizontal), so it never stands as a thin vertical fin
        f.add(FlatCone(tipb + d * 0.3, tipb + d * 1.35, 0.5, _tip(0.08), th, side=np.cross(d, hs), rr=0.2), k=0.04)
        f.add(Cone(tipb + d * 0.3, tipb + d * 1.15, config.r_feature(0.3), _tip(0.12)), k=0.04)  # midrib
    return tipb


def bow(f, G, up, ad, N, seed):
    """Self bow at full draw gripped at G: a thick riser with a cord-wrapped grip, flat limbs (wide across,
    thin toward the archer) tapering and bending back toward the archer, static recurved tips with horn
    nocks, and the string from both nocks to N. Returns the nock points."""
    up = _n(up)
    bk = _perp(-ad, up)  # toward the archer
    side = _n(np.cross(up, bk))  # across the limbs
    rg = config.r_haft(0.62)
    rf = config.r_feature
    f.add(Cone(G - up * 2.0, G + up * 2.0, rg, rg), k=0.1)  # riser
    for s_ in (-1, 1):  # riser swelling into the limb fades
        f.add(Ellipsoid(G + up * s_ * 2.0 + bk * 0.05, (rg * 1.05, rg * 0.95, 0.9), _basis(up, bk)), k=0.2)
    n_turn = 6  # leather thong wrapped over the grip, its turns showing above and below the hand
    pts = [G + up * (-1.55 + 3.1 * t) + (rg - 0.12) * (math.cos(2 * math.pi * n_turn * t) * bk + math.sin(2 * math.pi * n_turn * t) * side)
           for t in np.linspace(0, 1, n_turn * 10)]
    tube(f, pts, rf(0.16), k=0.06)
    tips = []
    tw = config.fdm_pick(0.7, 1.05)
    for s_, Lb in ((1, 5.0), (-1, 4.5)):  # the lower limb a little shorter (the grip sits below centre)
        P = []
        for u in np.linspace(0, 1, 10):
            back = 2.05 * u ** 1.7 - 1.15 * max(0.0, (u - 0.72) / 0.28) ** 2.2  # drawn back, then recurving forward
            P.append(G + up * s_ * (2.4 + Lb * u) + bk * back)
        hw = np.linspace(config.fdm_pick(0.68, 0.75), config.fdm_pick(0.34, 0.5), len(P))
        for i in range(len(P) - 1):
            f.add(FlatCone(P[i], P[i + 1], hw[i], hw[i + 1], tw * (1.0 - 0.12 * i / len(P)), side=side, rr=0.22), k=0.08)
        f.add(Cone(G + up * s_ * 2.0, P[1], rg * 0.95, hw[1] * 0.95), k=0.15)  # fade from the riser
        tip = P[-1]
        tips.append(tip)
        e = _n(P[-1] - P[-2])
        f.add(Cone(tip - e * 0.45, tip + e * 0.25, rf(0.4), rf(0.32)), k=0.06)  # horn nock
        f.add(Sphere(tip - e * 0.15 + bk * 0.12, rf(0.36)), k=0.05)  # string loop
        f.add(Cone(tip - e * 0.15 + bk * 0.12, N, rf(0.3)), k=0.04)  # drawn string
    return tips


def hand_ops(c, axis, out, rh, s=0.75, thumb_end=1, a1=250.0, nf=None):
    """Goblin hand closed round a bar of radius rh at c (goblin_scimitar.grip_hand_ops at scale s): the back
    of the hand toward `out`, knuckled three-segment fingers (three on FDM) with pointed nails, the thumb at
    the `thumb_end` end of the bar. Returns ops."""
    c = np.asarray(c, float)
    u, v, w = frame(axis, up=out)
    nf = nf or config.fdm_pick(4, 3)
    rf = max(config.fdm_pick(0.3, 0.5) * s, config.min_feature() / 2)
    sp = max(config.fdm_pick(0.56, 0.98) * s, rf * 2.0)
    Mh = np.stack([u, v, w], 1)
    ops = [("add", Ellipsoid(c + v * (rh + 0.5 * s), (0.75 * s, 0.45 * s, nf * sp * 0.55 + 0.15 * s), Mh), 0.25 * s)]
    rr = rh + rf * 0.95
    ring = lambda z, a, r=rr: c + w * z + r * (math.cos(a) * v + math.sin(a) * u)
    for kf in range(nf):
        z = (kf - (nf - 1) / 2) * sp
        a0, j1, j2, ae = (math.radians(q) for q in (-35, 55, 140, a1))
        ops.append(("add", Sphere(ring(z, a0, rr + 0.12 * s), rf * 1.15), 0.08))  # knuckle
        for p, q in ((a0, j1), (j1, j2), (j2, ae)):
            ops.append(("add", Cone(ring(z, p), ring(z, q), rf), 0.05))
        tp = ring(z, ae)
        tg = -math.sin(ae) * v + math.cos(ae) * u
        inward = -(math.cos(ae) * v + math.sin(ae) * u)
        ops.append(("add", Cone(tp, tp + tg * 0.28 * s + inward * 0.1 * s, config.r_feature(0.2), _tip(0.07)), 0.03))  # nail
        if not config.FDM:  # tendon over the back of the hand
            ops.append(("add", Cone(c + v * (rh + 0.9 * s) + w * z * 0.5, ring(z, a0, rr + 0.25 * s), 0.08), 0.06))
    zt = thumb_end * ((nf - 1) / 2 * sp + 0.25 * s)
    t0 = c + v * (rh + 0.35 * s) + u * (rh + 0.35 * s) + w * (zt - thumb_end * 0.35 * s)
    t1 = c + v * 0.05 - u * (rh + 0.4 * s) + w * (zt + thumb_end * 0.1 * s)
    rt = max(0.34 * s, config.min_feature() / 2)
    ops.append(("add", Cone(t0, t1, rt * 1.1, rt), 0.1))  # thumb
    ops.append(("add", Sphere(lerp(t0, t1, 0.45) + _n(lerp(t0, t1, 0.45) - c) * 0.1, rt), 0.05))  # thumb knuckle
    ops.append(("add", Cone(t1, t1 - u * 0.22 * s - v * 0.12 * s + w * thumb_end * 0.05, config.r_feature(0.2), _tip(0.07)), 0.03))
    return ops


def wrap(f, a, b, turns, w, seed, tail=None):
    """Cloth wrap spiralling round a limb from a to b: goblin_scimitar.wrap_spiral (flat strips) on resin; on
    FDM a rounded 1 mm cord half sunk into the limb, since a strip at the FDM minimums stands off a thin shin
    as a block."""
    if not config.FDM:
        wrap_spiral(f, a, b, turns, w, seed, tail=tail)
        return
    ax = _n(b - a)
    u, v, _w = frame(ax)
    rays = [(lerp(a, b, t), math.cos(2 * math.pi * turns * t) * u + math.sin(2 * math.pi * turns * t) * v + ax * 0.15)
            for t in np.linspace(0, 1, int(turns * 12) + 1)]
    run = []
    for p, nn in rays_points(f, rays, t_max=1.0) + [(None, None)]:
        q = None if p is None else p - a
        if p is not None and np.linalg.norm(q - ax * (q @ ax)) < 1.0 and (not run or np.linalg.norm(p - run[-1]) < 0.9):
            run.append(p - nn * 0.15)
            continue
        if len(run) > 1:
            tube(f, run, 0.5, k=0.12)
        run = [] if p is None else [p - nn * 0.15]


# ------------------------------------------------------------------ build
def build(seed=52):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.07, 0.078))
    Z = lambda z: H + z
    g = H + 0.05
    rf = config.r_feature
    fp = config.fdm_pick
    pelvis = np.array([0.55, Y0 - 0.1, Z(7.35)])  # shifted over the forward (left) foot
    lean = rot_matrix(12, -4, -64)  # side-on, pitched a little into the shot, the right hip dropped
    L = Local(pelvis, lean)
    Rl = lean
    ops, shells = torso_ops(L)
    sh = {sx: L.p((sx * 2.2, 0.2, 4.1)) for sx in (-1, 1)}
    sh[1] = L.p((2.15, 0.1, 4.0))  # bow shoulder set low, pushed toward the target
    sh[-1] = L.p((-2.15, 0.3, 4.25))  # draw shoulder drawn back and up
    for sx in (-1, 1):
        ops.append(("add", Sphere(sh[sx], 0.55), 0.3))
    # ---- neck and head: turned to look down the arrow, chin toward the bow shoulder
    neck0 = L.p((0, 0.25, 4.4))
    head_c = L.p((0.15, -0.55, 7.35))
    head_R = rot_matrix(4, 7, -6)
    P = lambda q: head_c + head_R @ np.asarray(q, float)
    ops.append(("add", Cone(neck0, P((0, 0.35, -1.0)), 0.8, 0.62), 0.45))
    for sx in (-1, 1):  # sternocleidomastoids
        ops.append(("add", Cone(P((sx * 1.05, 0.55, -1.05)), L.p((sx * 0.28, -1.05, 4.5)), fp(0.33, 0.5), fp(0.3, 0.5)), 0.25))
    ops += nape_ops(L, P)
    hb, hd, ears = head_ops(head_c, head_R)
    ops += hb
    det = list(hd)
    # ---- legs: feet across the line of the shot, both knees flexed, the rear leg longer
    hips = {sx: L.p((sx * 1.15, 0.2, -0.35)) for sx in (-1, 1)}
    ankles = {1: np.array([0.15, Y0 - 3.0, Z(1.1)]), -1: np.array([-0.55, Y0 + 3.3, Z(1.1)])}
    poles = {1: (-0.55, -1.0, 0.1), -1: (-1.0, 0.1, 0.0)}
    fwds = {1: (-0.75, -0.75, 0), -1: (-1.0, -0.15, 0)}
    legs, feet = {}, []
    for sx in (-1, 1):
        K, A = two_bone(hips[sx], ankles[sx], 4.1, 3.95, poles[sx])
        legs[sx] = [hips[sx], K, A]
        lo_, _sf = leg_ops(hips[sx], K, A, sx)
        ops += lo_
        fo, fd = foot_ops(A, fwds[sx], g, sx, heel_lift=0.0, shin=K - A)
        ops += fo
        feet += fd
    # ---- the shot: anchor under the right corner of the mouth, aim along -Y
    ad = _n((0.04, -1.0, -0.03))
    up_b = _n((-0.16, 0.0, 1.0))  # bow canted, top toward the archer's right
    N = P((-1.05, -1.45, -1.45))  # nock, at the anchor
    left = _n(np.cross(up_b, ad))
    rg = config.r_haft(0.62)
    out_l = _n(-ad * 0.75 + left * 0.65)  # back of the bow hand: toward the archer and out to the left
    lo_, hi_ = 3.0, 12.0
    for _ in range(30):  # bow position: the bow arm almost straight (5.45 of 5.65 mm)
        Ld = 0.5 * (lo_ + hi_)
        G = N + ad * Ld - up_b * 1.55 - left * (rg + 0.35)
        W_l = G + out_l * (rg + 0.45) - up_b * 0.1
        if np.linalg.norm(W_l - sh[1]) > 5.45:
            hi_ = Ld
        else:
            lo_ = Ld
    rest = G + up_b * 1.55 + left * (rg + 0.35)
    E_l = two_bone(sh[1], W_l, 2.9, 2.75, left * 0.6 - up_b * 0.8)[0]  # elbow rotated down and out
    # draw hand: three fingers on the string, the back of the hand out to the right, the forearm in line
    s_dir = up_b  # string direction at the fingers (the V is symmetric about the arrow)
    out_r = _n(-ad * 0.55 - left * 0.85)
    hc_r = N - s_dir * 0.68 - ad * 0.05  # index above the arrow, three fingers below
    W_r = hc_r + out_r * (0.3 + 0.4) - ad * 0.5 - s_dir * 0.1
    E_r = two_bone(sh[-1], W_r, 2.9, 2.6, -ad * 1.0 - left * 0.3 + np.array([0, 0, 0.35]))[0]
    arms = {1: [sh[1], E_l, W_l], -1: [sh[-1], E_r, W_r]}
    for sx, J in arms.items():
        ops += arm_ops(*J)
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops + ears if op == "add"])
    lo, hi = np.min(los, 0) - 1.5, np.max(his, 0) + 1.5
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    hi[2] = max(hi[2], Z(26.0))
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    f.apply_ops(det)
    skin_pass(f, seed)
    head_wrinkles(f, head_c, head_R, seed)
    f.apply_ops(feet)
    # ---- ribs under taut skin, costal arch, sternal furrow, clavicles, vertebra knobs, navel
    rc = L.p((0, -0.05, 2.95))
    for j, z in enumerate((3.3, 2.85, 2.42, 2.02)):
        for sx in (-1, 1):
            a_end = 35 + 7 * j
            rays = [(rc + Rl @ np.array([0, 0, z - 2.95 - 0.55 * (1 - az / 130.0)]), Rl @ np.array([sx * math.sin(math.radians(az)), -math.cos(math.radians(az)), 0.0]))
                    for az in np.linspace(a_end, 130, 7)]
            pts = [p - nn * 0.07 for p, nn in rays_points(f, rays, t_max=4.0)]
            if len(pts) > 2:
                tube(f, pts, [0.1] + [0.13] * (len(pts) - 2) + [0.1], k=0.14)
    if not config.FDM:
        for sx in (-1, 1):  # costal arch
            rays = [(rc, Rl @ _n((sx * x, -1.0, zz))) for x, zz in ((0.05, -0.35), (0.3, -0.55), (0.6, -0.72), (0.95, -0.8))]
            tube(f, [p + nn * 0.02 for p, nn in rays_points(f, rays, t_max=4.0)], 0.07, k=0.06, op="sub")
        rays = [(rc, Rl @ _n((0, -1.0, zz))) for zz in (-0.3, 0.05, 0.4)]
        tube(f, [p + nn * 0.03 for p, nn in rays_points(f, rays, t_max=4.0)], 0.1, k=0.08, op="sub")  # sternal furrow
    for z in np.linspace(1.3, 3.9, 6):  # vertebra knobs (the collar covers the top of the spine)
        q = f.surface_point(L.p((0, 0.4, z)), Rl @ np.array([0, 1.0, 0.15]), t_max=3.0)
        if q is not None:
            f.add(Sphere(q - Rl @ np.array([0, 0.12, 0]), 0.2), k=0.08)
    for sx, (S, E_, W) in arms.items():  # forearm tendons
        u, v, _w = frame(W - E_)
        for ang in (20, 75, 200, 250):
            a_ = math.radians(ang)
            dd = math.cos(a_) * u + math.sin(a_) * v
            pts = [p - nn * 0.05 for p, nn in rays_points(f, [(lerp(E_, W, t), dd) for t in (0.4, 0.6, 0.8, 0.97)], t_max=2.0)]
            if len(pts) > 2:
                tube(f, pts, [0.08, 0.1, 0.1, 0.09][:len(pts)], k=0.06)
    # ---- cloth kilt from the belt to mid-thigh, hanging in folds, with a torn hem
    gr = fp(0.36, 0.45)
    kops = [("add", Ellipsoid(shells[0][0], shells[0][1] + gr, shells[0][2]), 0.0),
            ("add", Ellipsoid(shells[1][0], shells[1][1] + gr, shells[1][2]), 0.6)]
    for sx in (-1, 1):  # over the tops of the thighs
        _Hp, K, _A = legs[sx]
        kops.append(("add", Cone(hips[sx], lerp(hips[sx], K, 0.3), 1.0 + gr, 0.9 + gr), 0.7))
    kops.append(("add", L.ell((0, 0.15, -0.9), (2.05 + gr, 1.45 + gr, 1.2)), 0.8))  # the skirt hanging across both thighs

    def kilt_cut(X, Y, Zg, d):
        dx, dy, dz = X - pelvis[0], Y - pelvis[1], Zg - pelvis[2]
        lx = Rl[0, 0] * dx + Rl[1, 0] * dy + Rl[2, 0] * dz
        ly = Rl[0, 1] * dx + Rl[1, 1] * dy + Rl[2, 1] * dz
        lz = Rl[0, 2] * dx + Rl[1, 2] * dy + Rl[2, 2] * dz
        ang = np.arctan2(lx, -ly)
        hem = -1.75 + 0.3 * np.sin(ang * 5.0 + 0.5) + 0.12 * np.sin(ang * 11.0)
        e = np.minimum(1.1 - lz, lz - hem)
        fold = np.clip((0.6 - lz) / 2.0, 0.0, 1.0)  # folds deepen toward the hem
        d = d - 0.14 * fold * (np.sin(ang * 9.0 + 0.6 * np.sin(ang * 3.0)) ** 2)
        return np.maximum(d, -e) + gr * 0.65 * np.clip(1.0 - e / 0.5, 0.0, 1.0)
    dk = layer(f, kops, kilt_cut)
    texture(f, member(f, dk), 0.03, 0.55, seed + 5, stretch=(1.0, 1.0, 0.5), band=0.2)
    # ---- belt with a knot, a pouch, and a hide flap behind
    belt = rays_points(f, [(L.p((0, 0.1, 0.95)), Rl @ np.array([math.cos(a), math.sin(a), 0.0])) for a in np.radians(np.arange(0, 360, 12))], t_max=5.0)
    strap(f, belt, 0.6, 0.28, closed=True)
    th = fp(0.85, 1.1)
    pb = L.p((0, 1.6, 0.75))
    f.add(Flap(pb[0] + 0.3, 0.7, 0.9, pb[1] + 0.15, pb[1] + 0.85, pb[2] + 0.1, pb[2] - 2.6, th, seed + 41, lam=1.2, fold=0.3, phase=0.7), k=0.1)
    kn = f.surface_point(L.p((0, 0.1, 0.95)), Rl @ _n((0.5, -1.0, 0)), t_max=5.0)
    if kn is not None:  # knot with two hanging ends
        nk = grad(f, kn)
        f.add(Ellipsoid(kn + nk * 0.2, (0.42, 0.32, 0.36), _basis(nk, (0, 0, 1.0))), k=0.08)
        for sd_, ln in ((-0.25, 1.4), (0.3, 1.0)):
            e0 = kn + nk * 0.25
            e1 = e0 + np.array([sd_, -0.05, -ln]) + nk * 0.15
            f.add(Box(lerp(e0, e1, 0.5), (0.27, fp(0.2, 0.5), float(np.linalg.norm(e1 - e0)) / 2), 0.1, _basis(e1 - e0, nk)), k=0.06)
    p = f.surface_point(L.p((0, 0.1, 0.95)), Rl @ _n((-1.0, -0.4, 0)), t_max=5.0)
    if p is not None:  # pouch on the right hip
        dirv = Rl @ _n((-1.0, -0.4, 0))
        dn = np.array([0, 0, -1.0])
        Mp = _basis(dirv, dn)
        c0 = p + dirv * 0.22 + dn * 0.5
        f.add(Box(c0, (0.5, 0.55, 0.36), 0.25, Mp), k=0.15)
        f.add(Box(c0 - dn * 0.28 + dirv * 0.2, (0.53, 0.33, fp(0.24, 0.3)), 0.12, Mp), k=0.1)  # flap
        f.add(Sphere(c0 + dirv * 0.44 - dn * 0.05, rf(0.13)), k=0.03)  # toggle
    # ---- cloth cowl: a loose hood thrown back off the head, bunched round the neck and over the shoulders,
    # with radial folds and a ragged hem; the bare head and ears stay free
    f.apply_ops(ears)
    cowl_parts = [Cone(P((0, 0.9, -1.35)), L.p((0, 0.3, 4.55)), 1.3, 1.55),  # round the neck
                  Ellipsoid(L.p((0, 0.25, 4.5)), (2.3, 1.75, 0.9), lean),
                  Ellipsoid(L.p((0, 1.25, 4.75)), (1.5, 0.75, 0.75), lean @ rot_matrix(-30, 0, 0))]  # the hood, thrown back, bunched on the nape

    def keep(X, Y, Zg):
        lz = Rl[0, 2] * (X - pelvis[0]) + Rl[1, 2] * (Y - pelvis[1]) + Rl[2, 2] * (Zg - pelvis[2])
        ang = np.arctan2(X - pelvis[0], Y - pelvis[1])
        hem = 3.85 + 0.22 * np.sin(ang * 7.0) + 0.12 * np.sin(ang * 17.0 + 1.0)
        return hem - lz
    head_clear = [Ellipsoid(P((0, -0.2, 0.35)), (1.95, 2.3, 1.85), head_R)]  # the cowl stops short of the skull and jaw
    cowl = Garment(cowl_parts, fp(0.5, 0.65), k=0.6, keep=keep, holes=head_clear)
    dh = layer(f, [("add", cowl, 0.0)])
    texture(f, member(f, dh), 0.04, 0.6, seed + 5, stretch=(1.0, 1.0, 0.6), band=0.2)
    nc = L.p((0, 0.3, 4.6))
    for a in np.radians(np.arange(15, 360, 40)):  # radial folds draping from the neck
        dv = Rl @ np.array([math.sin(a), -math.cos(a), -0.35])
        p = f.surface_point(nc, dv, t_max=4.0)
        if p is not None and member(f, dh)(p[None])[0]:
            nn = grad(f, p)
            dd = _perp(dv, nn)
            f.add(Cone(p - dd * 0.45 - nn * 0.12, p + dd * 0.55 - nn * 0.12, 0.2, 0.15), k=0.2)
    # ---- quiver on the back: the mouth behind the right shoulder, capped bottom by the left hip
    q_top, q_bot = L.p((-1.85, 2.3, 5.05)), L.p((1.45, 2.0, 0.55))
    qa = _n(q_top - q_bot)
    rq = 0.8
    qu = _perp(L.R @ np.array([0, 1.0, 0]), qa)  # outward from the back
    qv = np.cross(qa, qu)
    # a soft leather tube, flattened against the back and flaring a little toward the mouth, slightly
    # bellied where the arrows sit (swept elliptical section, imp `_Limb`)
    wall = fp(0.4, 0.5)
    qprof = [(0.0, 0.66, 0.52, 0.0), (0.12, 0.72, 0.56, 0.02), (0.5, 0.8, 0.6, 0.04), (0.88, 0.86, 0.64, 0.02),
             (1.0, 0.88, 0.66, 0.0)]
    f.add(_Limb(q_bot, q_top, qu, qprof), k=0.3)
    f.add(_Limb(q_top - qa * 0.38, q_top + qa * 0.02, qu, [(0.0, 0.98, 0.76, 0.0), (0.5, 1.04, 0.8, 0.0), (1.0, 1.0, 0.78, 0.0)]), k=0.08)  # rolled, stiffened mouth
    f.sub(_Limb(q_top - qa * 1.2, q_top + qa * 0.6, qu, [(0.0, 0.86 - wall, 0.64 - wall, 0.0), (1.0, 0.88 - wall, 0.66 - wall, 0.0)], rmin=0.2), k=0.05)
    f.add(_Limb(q_bot - qa * 0.12, q_bot + qa * 0.3, qu, [(0.0, 0.72, 0.58, 0.0), (1.0, 0.8, 0.64, 0.0)]), k=0.12)  # stitched bottom cap
    def in_q(Pk):  # leather grain on the quiver tube
        t = np.clip((Pk - q_bot) @ qa / np.linalg.norm(q_top - q_bot), 0.0, 1.0)
        ax_ = q_bot + np.outer(t, q_top - q_bot)
        return np.linalg.norm(Pk - ax_, axis=1) < rq + 0.35
    texture(f, in_q, 0.05, 0.5, seed + 9, stretch=(1.0, 1.0, 1.0), band=0.2)
    for t_ in (0.28, 0.72):  # two narrow strap loops, not a stack of rings
        c_ = lerp(q_bot, q_top, t_)
        w_ = 0.72 + 0.12 * t_ + 0.09
        f.add(_Limb(c_ - qa * 0.13, c_ + qa * 0.13, qu, [(0.0, w_, w_ - 0.18, 0.04), (1.0, w_, w_ - 0.18, 0.04)]), k=0.04)
    if not config.FDM:  # stitched seam up the side
        sp = [lerp(q_bot, q_top, t) + qv * (0.68 + 0.18 * t - 0.03) for t in np.linspace(0.1, 0.9, 10)]
        tube(f, sp, 0.05, k=0.02, op="sub")
        for a_, b_ in zip(sp[:-1], sp[1:]):
            m = (a_ + b_) / 2
            f.sub(Cone(m - qu * 0.18, m + qu * 0.18, 0.05), k=0.015)
    for k_, (ang, ln) in enumerate(((0.2, 2.6), (1.25, 3.2), (2.3, 2.3), (3.35, 2.9), (4.4, 2.45), (5.4, 3.05))):
        off = (qu * math.cos(ang) * 0.75 + qv * math.sin(ang)) * 0.36
        d = _n(qa + off * 0.8)  # fanned out of the mouth
        nock = q_top - qa * 0.7 + off + d * ln
        arrow(f, nock, -d, ln + 0.6, seed + k_, head=False, cock=off)
    pts = []
    for q in ((-1.6, 2.4, 5.1), (-0.4, 1.4, 5.2), (1.6, -0.1, 4.95), (2.1, -1.3, 3.8), (1.35, -2.0, 2.4),
              (0.0, -2.05, 1.6), (-1.4, -1.7, 1.15)):
        o = L.p((0, 0.3, 2.8))
        p = f.surface_point(o + (L.p(q) - o) * 0.2, L.p(q) - o, t_max=6.0)
        if p is not None:
            pts.append((p, grad(f, p)))
    strap(f, pts, 0.6, 0.26)  # sling strap over the left shoulder, across the chest to the belt
    # ---- wraps round the shins and the draw forearm; a laced bracer on the bow forearm
    for sx in (-1, 1):
        _Hp, K, A = legs[sx]
        wrap(f, lerp(A, K, -0.02), lerp(A, K, 0.45), 2.6, 0.42, seed + sx, tail=(0.15, -0.2, -0.4) if sx > 0 else None)
    S, E_, W = arms[-1]
    wrap(f, lerp(E_, W, 0.5), lerp(E_, W, 0.92), 2.0, 0.4, seed + 7)
    S, E_, W = arms[1]
    a0, a1 = lerp(E_, W, 0.3), lerp(E_, W, 0.9)
    f.add(Cone(a0, a1, fp(0.6, 0.7), fp(0.46, 0.66)), k=0.08)  # bracer
    f.add(Cone(a0 - _n(W - E_) * 0.05, a0 + _n(W - E_) * 0.12, fp(0.66, 0.76)), k=0.04)  # rolled edges
    f.add(Cone(a1 - _n(W - E_) * 0.12, a1 + _n(W - E_) * 0.05, fp(0.52, 0.72)), k=0.04)
    lace_side = _perp(-left + np.array([0, 0, -0.4]), W - E_)  # lacing on the inside of the forearm
    for i, t in enumerate(np.linspace(0.38, 0.82, 4)):
        c_ = lerp(E_, W, t)
        r_ = fp(0.6, 0.7) + (fp(0.46, 0.66) - fp(0.6, 0.7)) * (t - 0.3) / 0.6
        x_ = _n(np.cross(W - E_, lace_side)) * 0.28
        f.add(Cone(c_ + lace_side * r_ - x_, c_ + _n(W - E_) * 0.25 + lace_side * r_ + x_, rf(0.1)), k=0.03)
        f.add(Cone(c_ + lace_side * r_ + x_, c_ + _n(W - E_) * 0.25 + lace_side * r_ - x_, rf(0.1)), k=0.03)
    # ---- bow, nocked arrow and hands
    bow(f, G, up_b, ad, N, seed + 20)
    arrow(f, N, ad, float(np.linalg.norm(rest - N)) + 0.8, seed + 11, cock=-left)
    for op, p, k in hand_ops(G, up_b, out_l, rg, s=0.7, thumb_end=1):
        f.apply(p, op, k)
    for op, p, k in hand_ops(hc_r, s_dir, out_r, rf(0.3), s=0.68, thumb_end=1, a1=215.0):
        f.apply(p, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    HEAD_TOP = head_top(head_c, head_R) - H
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the head (under the hood; ears excluded) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_archer.py",
#  "items": [
#   {"id": "detail:goblin_archer", "name": "Goblin Archer", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/goblin_archer.jpg", "hp": 7, "armor_class": 15, "challenge": 0.25, "stat_block": "Goblin (SRD 5.1)", "engraved": "HP 7 (Goblin)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["cowl", "fangs", "pointed ears", "warts"],
#     "gear": ["arrows", "bracer", "quiver"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["aiming"],
#     "race": ["goblin"],
#     "role": ["archer"],
#     "weapons": ["bow"]}}
#  ]}
# ///
