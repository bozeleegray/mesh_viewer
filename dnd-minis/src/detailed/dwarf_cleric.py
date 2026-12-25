"""Dwarf Cleric (#22), Medium, 25 mm base: a stout battle-priest in a broad stance, a flanged mace raised upright
beside the right shoulder, a heater shield with a hammer-and-anvil emblem held forward on the left forearm.

Head: a rounded riveted iron helm (brow band with rivets, no nasal bar) with a short curved horn on each
side (ridged, with a metal collar at the root) and a cheek guard hinged at the brow band beside each cheek,
so the whole face stays open. Face: a heavy brow ridge, deep-set eyes under bushy eyebrows, a big bulbous
nose, broad cheekbones; thick drooping moustache with hair grooves over a full beard (strand grooves down
the front) that parts into two braids running down the chest to the belt, each bound with a two-band metal
ring at two heights. Body: a mail hauberk (ring relief on the skirt and the upper sleeves) to the knee under
a plate breastplate with a raised central ridge and a holy symbol (a hammer in relief on a disc, hung on a
chain of small links round the neck); plate pauldrons of a dome and three lames, each with a rolled edge;
gauntlets with flared cuffs and lames over the back of the hand; a wide belt with a large buckle; heavy
boots with a reinforced toe cap and an instep strap.
Mace: a flanged mace (a wrapped haft, a pommel, a head of six radial flanges on a collared core and a top
spike). Shield: a heater shield, slightly bowed, with a rolled rim and a raised emblem of an anvil and a
hammer, held against the forearm. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostrils, lips, human ears)
with dwarven character: a broad, fleshy nose, a heavy brow and bushy strand-drawn brows. The noisy beard
becomes a flowing mass over the cheeks and jaw with strand grooves, a combed texture and a forked point,
under a parted, drooping moustache; two three-strand plaits run out to either side of the chest down to the
belt, each bound by a pair of metal rings. The blocky breastplate panels give way to a domed, barrel-chested
cuirass (front and back plates, a plackart over the belly, a rolled neck edge) with mail over the shoulders,
and a cleric's tabard hangs over it front and back from the neck to below the belt (raised cloth edges
widening to the hem, a hem bead, slanting drape folds, an anvil embroidered on the front skirt). The holy
symbol is now a domed medallion with a rolled rim, a hammer above an anvil in high relief and a bail, on a
chain of alternating links round the neck, hung below the beard between the plaits. Helm: four riveted
spangenhelm ridges and a finial boss on the skull, a nasal bar with a flared tip, thicker horns tapering to a
point. Plate greaves (rolled edges, a front ridge) and poleyns with fan wings over the knees above the heavy
boots. The mace leans further out from the horn: collars at the pommel and both ends of the head, six
bevelled flanges and a top spike. Base: a closed prayer book (boards, page block, clasp, a cross on the
cover) behind his right heel. FDM leaves off the beard and moustache grooves and texture, the brow line, the
helm-ridge rivets, the tabard folds and the book's page lines and cover cross, turns the chain into a 1 mm
cord and thickens the nasal bar, the tabard, the medallion relief and the flanges.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.arms import Plate
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.blacksmith import plait
from detailed.dwarf import DWARF, LEG_LEN, cheek_guard, belt_top, heavy_boot, skull_cap, wide_belt
from detailed.folk import Dress, Torus, cloth_noise
from detailed.goblin_boss import Disc
from detailed.goblin import texture
from detailed.human import (Inter, Plane, arm_ops, boot_ops, fist_ops, grip_wrap, leg_ops, solve_pose, surface_ring,
                            torso_ops)
from detailed.tailor import mail_texture, ridge_line, shell_panel, surface_path

META = {"name": "Dwarf Cleric", "diam": 25.0, "size": "M", "height": 23.0, "color": (138, 130, 120)}
TAGS = {"category": "hero", "race": "dwarf", "creature_type": "humanoid", "role": "cleric", "weapons": ["mace"],
        "gear": ["heater shield", "holy symbol", "chain", "belt", "tabard", "prayer book"], "armor": "mixed",
        "features": ["helm", "horns", "nasal", "moustache", "beard", "braids", "boots", "greaves"], "pose": "broad stance"}
INFO = {}
CROWN = 23.0
MACE_UP = _n((-0.32, 0.3, 1.0))
H_LO, H_HI = 1.8, 5.2  # haft below and above the fist


def pose(H):
    s = 1.0
    g = H - 0.15
    za = g + 1.35 * s
    p = dict(DWARF, pelvis=(0.0, 0.0, 0.0), pelvis_rot=(0, 0, -12), chest_rot=(4, 0, -6), head_rot=(-2, 0, 14),
             ankle={1: (2.6, -1.6, za), -1: (-2.7, 1.4, za)},
             toe={1: (0.35, -1.0, 0), -1: (-0.35, -1.0, 0)},
             knee_pole={1: (0.35, -1.0, 0.0), -1: (-0.35, -1.0, 0.0)},
             hand={1: (3.4, -3.6, H + CROWN - 11.5), -1: (-4.2, 0.2, H + CROWN - 7.5)},
             elbow_pole={1: (1.0, 0.1, -0.7), -1: (-1.0, 0.5, -0.6)})
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.0, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    J = solve_pose(p)
    for sx in (-1, 1):
        d = float(np.linalg.norm(J[("hip", sx)] - np.asarray(p["ankle"][sx])))
        assert d < 0.98 * LEG_LEN, ("leg overextended", sx, d, LEG_LEN)
    return p, g


# ------------------------------------------------------------------ helm: horns and cheek guards
def horn_ops(J, P, sx):
    """Curved tapering horn on the helm (a chain of cones along a quadratic bezier), ridge rings, root collar."""
    rf = config.r_feature
    p0, p1, p2 = (np.array(P((sx * 2.3, 0.1, 1.0))), np.array(P((sx * 4.6, 0.3, 1.2))), np.array(P((sx * 4.3, -1.4, 3.6))))
    B = lambda t: (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2
    dB = lambda t: _n(2 * (1 - t) * (p1 - p0) + 2 * t * (p2 - p1))
    rad = lambda t: 0.92 * (1 - t) ** 0.85 + rf(0.16) * t  # thick at the root, tapering to a point
    ts = np.linspace(0, 1, 17)
    ops = [("add", Cone(B(a), B(b), rad(a), rad(b)), 0.06) for a, b in zip(ts[:-1], ts[1:])]
    ops.append(("add", Torus(B(0.1), dB(0.1), rad(0.1) + 0.05, rf(0.22)), 0.05))  # metal collar
    for t in (0.2, 0.35, 0.5, 0.65) if not config.FDM else ():  # faint incised growth rings
        ops.append(("sub", Torus(B(t), dB(t), rad(t) - 0.02, 0.05), 0.03))
    return ops


# ------------------------------------------------------------------ shield
def heater_shield(f, c, nrm, up_hint, seed):
    """Heater shield, slightly bowed, with a rolled rim and a raised anvil-and-hammer emblem. Returns (frame, t)."""
    c, nrm = np.asarray(c, float), _n(nrm)
    M = _basis(nrm, up_hint)
    a_, b_ = M[:, 0], M[:, 1]
    t = config.fdm_pick(0.9, 1.25)
    rf = config.r_feature
    poly = [(-3.6, 4.3), (3.6, 4.3)]
    poly += [(3.6 * math.cos(th), 0.9 - 5.2 * math.sin(th)) for th in np.linspace(0, math.pi / 2, 8)]
    poly += [(-3.6 * math.cos(th), 0.9 - 5.2 * math.sin(th)) for th in np.linspace(math.pi / 2, 0, 9)[1:]]
    plate = Plate(c, a_, b_, poly, t, rr=0.2)
    assert np.allclose(plate.n, nrm, atol=1e-6)
    bow = Sphere(c - nrm * (30.0 - t / 2 - 0.15), 30.0)  # large sphere: bows the front
    f.add(Inter(plate, bow, 0.05), k=0.0)
    W = lambda x, y, z=0.0: c + a_ * x + b_ * y + nrm * z
    ring = [W(x, y) for x, y in poly] + [W(*poly[0])]
    tube(f, ring, max(t * 0.6, rf(0.4)), k=0.05)  # rolled rim
    zf = t / 2 + 0.15 + 0.2  # emblem plane, in front of the bowed face
    te = config.fdm_pick(0.5, 0.8)
    anvil = [(-1.9, 0.9), (1.9, 0.9), (1.3, 0.35), (0.6, 0.25), (0.6, -0.6), (1.15, -1.15), (-1.15, -1.15), (-0.6, -0.6),
             (-0.6, 0.25), (-1.0, 0.35), (-1.9, 0.6)]
    anvil = [(x, y - 0.6) for x, y in anvil]
    f.add(Plate(W(0, 0, zf), a_, b_, anvil, te, rr=0.1), k=0.04)
    ang = math.radians(35)
    hu, hv = a_ * math.cos(ang) + b_ * math.sin(ang), -a_ * math.sin(ang) + b_ * math.cos(ang)  # handle frame
    hc = W(0.0, 2.0, zf)
    hw, hl = max(0.35, rf(0.35) * 1.1), 2.6
    f.add(Plate(hc, hu, hv, [(-hw / 2, -hl / 2), (hw / 2, -hl / 2), (hw / 2, hl / 2), (-hw / 2, hl / 2)], te, rr=0.08), k=0.04)
    top = hc + hv * hl / 2
    f.add(Plate(top, hu, hv, [(-0.75, -0.35), (0.75, -0.35), (0.75, 0.35), (-0.75, 0.35)], te, rr=0.1), k=0.04)
    return M, t


# ------------------------------------------------------------------ realism helpers
def helm_frame(f, J, P, seed):
    """Spangenhelm detail on the skull cap: four riveted ridges from the brow band to a finial, a nasal bar."""
    hs, Rh = J["hs"], J["Rh"]
    rf = config.r_feature
    c, r = np.array([0, 0.25, 0.6]), np.array([2.55, 2.75, 2.5])
    for k_, phi in enumerate(np.radians([0, 90, 180, 270])):
        pts = []
        for el in np.linspace(0.12, 1.45, 9):
            loc = c + r * np.array([math.cos(el) * math.sin(phi), -math.cos(el) * math.cos(phi), math.sin(el)]) * 1.01
            pts.append(P(loc))
        tube(f, pts, rf(0.24 * hs), k=0.06)
        if not config.FDM:
            for q in pts[1:7:2]:
                nq = _n(q - P(c))
                f.add(Sphere(q + nq * 0.2 * hs, rf(0.17 * hs)), k=0.03)
    top = P(c + np.array([0, 0, r[2] * 1.02]))
    f.add(Sphere(top, 0.42 * hs), k=0.12)  # finial boss
    # nasal bar hanging from the brow band, clear of the nose tip
    a, b = np.array(P((0, -2.62, 0.95))), np.array(P((0, -2.98, -0.42)))
    v = _n(b - a)
    side = Rh @ np.array([1.0, 0, 0])
    nrm = _n(np.cross(v, side))
    if nrm @ (Rh @ np.array([0, -1.0, 0])) < 0:
        nrm = -nrm
    L = float(np.linalg.norm(b - a))
    M = np.stack([side, nrm, v], 1)
    f.add(Box(lerp(a, b, 0.5), (config.fdm_min(0.26 * hs, 0.55), config.fdm_pick(0.3, 0.5), L / 2), 0.1, M), k=0.06)
    f.add(Box(b - v * 0.1, (config.fdm_min(0.36 * hs, 0.6), config.fdm_pick(0.32, 0.5), 0.22), 0.12, M), k=0.04)  # flared tip


def face_features(f, J, P):
    """Dwarven features on the naturalistic head: broad fleshy nose, heavy brow, strand-drawn brows, cheeks."""
    hs, Rh = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    f.add(Cone(P((0, -2.2, 0.15)), P((0, -2.62, -0.7)), 0.24 * hs, 0.33 * hs), k=0.12)  # broad nose bridge
    f.add(Sphere(P((0, -2.66, -0.8)), 0.36 * hs), k=0.12)  # fleshy tip
    f.add(E((0, -1.98, 0.47), (1.32, 0.36, 0.28)), k=0.22)  # heavy brow
    for sx in (-1, 1):
        f.add(E((sx * 0.36, -2.42, -0.9), (0.26, 0.25, 0.2)), k=0.08)  # nostril wings
        f.add(E((sx * 1.05, -1.72, -0.62), (0.45, 0.38, 0.34)), k=0.3)  # cheeks
        for j in range(6):  # bushy brows: fine strands swept up and out
            x0 = 0.2 + 0.17 * j
            b0 = P((sx * x0, -2.24 + 0.04 * j, 0.42 + 0.02 * j))
            b1 = P((sx * (x0 + 0.4), -2.18 + 0.07 * j, 0.6 + 0.05 * j))
            f.add(Cone(b0, b1, rf(0.12 * hs), rf(0.08 * hs)), k=0.04)
    if not config.FDM:
        for sx in (-1, 1):  # a single line of concentration between the brows
            f.sub(Cone(P((sx * 0.12, -2.42, 0.36)), P((sx * 0.05, -2.42, 0.7)), 0.045 * hs), k=0.03)


def beard_and_plaits(f, J, P, z_end, spread, seed):
    """Flowing beard over the cheeks and jaw (strand grooves, combed texture), a parted drooping moustache, and
    two three-strand plaits from the beard's point down the chest to z_end, `spread` (mm) either side."""
    hs, Rh, Rc, s = J["hs"], J["Rh"], J["Rc"], J["s"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    fwd_c = Rc @ np.array([0, -1.0, 0])
    f.add(E((0, -1.55, -1.95), (1.75, 0.98, 1.05)), k=0.4)
    f.add(E((0, -1.8, -2.9), (1.5, 0.88, 1.2)), k=0.45)  # flowing down under the chin
    f.add(E((0, -1.8, -3.8), (1.15, 0.7, 0.9)), k=0.4)
    for sx in (-1, 1):
        f.add(E((sx * 1.32, -1.05, -1.35), (0.56, 0.82, 1.08)), k=0.35)  # over the cheeks, joining the sideburns
        f.add(E((sx * 1.62, -0.2, -0.6), (0.36, 0.56, 0.86)), k=0.3)  # sideburn
    for sx in (-1, 1):  # moustache drooping round the mouth into the beard
        a0, a1, a2 = P((sx * 0.08, -2.64, -1.2)), P((sx * 0.78, -2.5, -1.45)), P((sx * 1.05, -2.32, -2.25))
        f.add(Cone(a0, a1, 0.31 * hs, 0.27 * hs), k=0.1)
        f.add(Cone(a1, a2, 0.27 * hs, rf(0.15 * hs)), k=0.08)
        if not config.FDM:
            for off in (-0.08, 0.1):
                f.sub(Cone(lerp(a0, a1, 0.2) + Rh @ np.array([0, -0.22, off]) * hs,
                           a2 + Rh @ np.array([0, -0.15, off]) * hs, 0.045 * hs), k=0.02)
    if not config.FDM:
        f.sub(Cone(P((0, -2.9, -1.05)), P((0, -2.88, -1.35)), 0.05 * hs), k=0.02)  # parting under the nose
        f.sub(Cone(P((0, -2.5, -3.5)), P((0, -2.35, -4.5)), 0.07 * hs), k=0.04)  # fork of the beard point
        rng = np.random.default_rng(seed + 11)
        for x in np.linspace(-1.8, 1.8, 19):  # strand grooves combed down the beard
            pts = []
            z0 = -1.55 if abs(x) < 0.65 else -0.9 - 0.35 * (1.8 - abs(x))
            for z in np.linspace(z0, -4.5, 10):
                xx = x * (1.0 - 0.45 * (z0 - z) / 3.2) + rng.uniform(-0.04, 0.04)
                q = f.surface_point(P((xx, -0.6, z)), Rh @ _n(np.array([xx * 0.35, -1.0, 0])), t_max=5.0)
                if q is not None:
                    pts.append(q)
            for a_, b_ in zip(pts[:-1], pts[1:]):
                if np.linalg.norm(b_ - a_) < 0.9:
                    f.sub(Cone(a_, b_, 0.06), k=0.03)
        C = J["head"]

        def where(X):
            ql = (X - C) @ Rh / hs
            return (ql[:, 1] < -0.3) & (ql[:, 2] < -1.7) & (ql[:, 2] > -4.7) & (np.abs(ql[:, 0]) < 1.8 + 0.2 * (ql[:, 2] + 1.7))
        texture(f, where, 0.05, 0.12, seed + 6, stretch=(1.4, 1.4, 0.4), band=0.25)
    rb = config.fdm_pick(0.68, 0.8)
    fwd_h = _n(fwd_c * np.array([1, 1, 0]))
    side_h = _n(np.cross((0, 0, 1.0), fwd_h)) * -1.0  # +x side of the figure
    ends = []
    for sx in (-1, 1):
        start = np.array(P((sx * 0.85, -1.85, -3.3)))
        pts = [start]
        for t_ in np.linspace(0.25, 1.0, 5):
            z = start[2] + (z_end - start[2]) * t_
            o = np.array([J["chest"][0], J["chest"][1], z]) + side_h * sx * (0.9 + (spread - 0.9) * min(1.0, t_ * 1.6))
            q = f.surface_point(o, fwd_h, t_max=8.0)
            if q is not None and q[2] < pts[-1][2] - 0.05:
                pts.append(q + fwd_h * (rb * 0.6))
        plait(f, pts, rb, fwd_h, seed + sx)
        for z_band in (0.3, 0.8):  # two-band metal rings
            q = lerp(pts[0], pts[-1], z_band)
            ax = _n(pts[-1] - pts[0])
            for o_ in (-0.18, 0.18):
                f.add(Torus(q + ax * o_, ax, rb * 0.62, config.fdm_pick(0.18, 0.42)), k=0.04)
        f.add(Sphere(pts[-1] - _n(pts[-1] - pts[-2]) * 0.0 + np.array([0, 0, -0.25]), rb * 0.55), k=0.15)  # tuft
        ends.append(pts[-1])
    return ends


def cuirass(f, J):
    """Barrel-chested cuirass (front and back plates): a smooth shell over the chest, a sculpted plackart
    over the belly, a raised medial ridge, a rolled neck edge. Returns the neck-edge Z."""
    s, Rc = J["s"], J["Rc"]
    rf = config.r_feature
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    shell = Ellipsoid(Pc((0, 0.05, 0.05)), np.array([3.75, 3.0, 2.75]) * s, Rc)
    f.add(Ellipsoid(Pc((0, 0.45, 2.0)), np.array([2.7, 1.7, 1.1]) * s, Rc), k=0.8)  # trapezius: shoulders slope from the neck
    f.add(shell, k=0.5)  # domed over the top so the shoulders round into the neck
    f.add(Ellipsoid(Pc((0, -0.45, -1.9)), np.array([3.45, 2.55, 1.7]) * s, Rc), k=0.6)  # plackart over the belly
    ring = surface_ring(f, Pc((0, 0, 2.05)), up_c, Rc @ np.array([0, -1.0, 0]), 0.3, n=40, out=0.05, t_max=8.0)
    if len(ring) > 6:
        tube(f, ring + [ring[0]], rf(0.26), k=0.06)  # rolled neck edge
    return float(Pc((0, 0, 2.35))[2])


def tabard(f, J, z_top, z_hem, seed, emblem=True):
    """Cleric's tabard: a front and a back panel grown off the armour and mail (stiff cloth edges), a hem
    bead, slanting drape folds on the skirt, an anvil embroidered on the front."""
    s, Rc, pel = J["s"], J["Rc"], J["pelvis"]
    rf = config.r_feature
    cc = J["chest"]
    fwd_c = Rc @ np.array([0, -1.0, 0])
    side_c = Rc @ np.array([1.0, 0, 0])
    t = config.fdm_pick(0.55, 0.9)
    hw = lambda Z: 1.35 * s + 0.8 * s * np.clip((z_top - 1.0 - Z) / 7.0, 0.0, 1.0)  # narrow at the neck, widening to the hem

    def mk(front):
        def region(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            q = np.stack([X - cc[0], Y - cc[1], Z - cc[2]], -1)
            fw, sd = q @ fwd_c, q @ side_c
            fwd_term = -(fw - 0.3) if front else (fw + 0.3)
            return np.maximum.reduce([z_hem - Z, Z - z_top, fwd_term, np.abs(sd) - hw(Z)])
        return region
    lo, hi = np.array([cc[0] - 9, cc[1] - 9, z_hem - 1]), np.array([cc[0] + 9, cc[1] + 9, z_top + 1])
    for front in (True, False):
        shell_panel(f, t, mk(front), lo, hi, k=0.05)
    # hem bead and drape folds
    for front in (True, False):
        d0 = fwd_c if front else -fwd_c
        dxy = _n(d0 * np.array([1, 1, 0]))
        hem = []
        for u in np.linspace(-1.0, 1.0, 11):
            o = np.array([pel[0], pel[1], z_hem + 0.2]) + side_c * u * (hw(z_hem) - 0.15)
            q = f.surface_point(o, dxy, t_max=8.0)
            if q is not None:
                hem.append(q)
        if len(hem) > 3:
            tube(f, hem, rf(config.fdm_pick(0.22, 0.45)), k=0.05)
        if not config.FDM:
            z_b = belt_top(J, config.fdm_min(1.15, 1.5)) - 1.6
            for u in (-0.62, 0.62):
                rays = [(np.array([pel[0], pel[1], z]) + side_c * (u * 1.75 * s + 0.15 * (z_b - z)), dxy)
                        for z in np.linspace(z_b, z_hem + 0.5, 7)]
                pts = surface_path(f, rays, t_max=8.0)
                for a_, b_ in zip(pts[:-1], pts[1:]):
                    f.sub(Cone(a_, b_, 0.09), k=0.05)
    if emblem:  # anvil embroidered on the front skirt
        z_b = belt_top(J, config.fdm_min(1.15, 1.5)) - 1.0
        zc = 0.5 * (z_b + z_hem) + 0.2
        q = f.surface_point(np.array([pel[0], pel[1], zc]), _n(fwd_c * np.array([1, 1, 0])), t_max=8.0)
        if q is not None:
            nq = grad(f, q)
            Ma = _basis(nq, (0, 0, 1.0))
            anvil = [(-1.25, 0.55), (1.25, 0.55), (0.85, 0.2), (0.38, 0.12), (0.38, -0.38), (0.75, -0.75),
                     (-0.75, -0.75), (-0.38, -0.38), (-0.38, 0.12), (-0.65, 0.2), (-1.25, 0.35)]
            f.add(Plate(q + nq * 0.05, Ma[:, 0], Ma[:, 1], anvil, config.fdm_pick(0.3, 0.45), rr=0.06), k=0.03)


def holy_symbol(f, J, c_hint, seed):
    """Hammer-and-anvil medallion on the breastplate: a domed disc with a rolled rim, a hammer above an anvil
    in high relief, a bail and a chain of alternating links (a cord on FDM) running up round the neck."""
    s, Rc = J["s"], J["Rc"]
    rf = config.r_feature
    up_c = Rc @ np.array([0, 0, 1.0])
    side_c = Rc @ np.array([1.0, 0, 0])
    fwd_xy = _n((Rc @ np.array([0, -1.0, 0])) * np.array([1, 1, 0]))
    q0 = f.surface_point(c_hint - fwd_xy * 3.0, fwd_xy, t_max=10.0)
    if q0 is None:
        return
    nq = _n(fwd_xy * 0.85 + grad(f, q0) * 0.15)
    Mh = _basis(nq, up_c)
    ah, bh = Mh[:, 0], Mh[:, 1]
    R0 = 1.15
    td = config.fdm_pick(0.5, 0.7)
    dc = q0 + nq * (td / 2 + 0.05)
    f.add(Disc(dc, nq, R0, td, rr=0.15), k=0.06)
    f.add(Torus(dc + nq * td * 0.35, nq, R0 - 0.08, rf(0.15)), k=0.03)  # rolled rim
    zf = dc + nq * (td / 2)
    M3 = np.stack([ah, bh, nq], 1)
    te = config.fdm_pick(0.28, 0.4)
    # hammer: head across the top, handle down to the anvil
    f.add(Box(zf + bh * 0.55 + nq * te / 2, (0.62, 0.22, te / 2), 0.06, M3), k=0.02)
    f.add(Box(zf + bh * 0.05 + nq * te / 2, (config.fdm_min(rf(0.15), 0.25), 0.42, te / 2), 0.04, M3), k=0.02)
    anvil = [(-0.85, -0.28), (0.85, -0.28), (0.55, -0.48), (0.28, -0.52), (0.28, -0.78), (0.55, -0.98),
             (-0.55, -0.98), (-0.28, -0.78), (-0.28, -0.52), (-0.45, -0.48), (-0.85, -0.38)]
    f.add(Plate(zf + nq * te / 2, ah, bh, anvil, te, rr=0.04), k=0.02)
    bail = dc + bh * (R0 + 0.2)
    f.add(Torus(bail, ah, 0.32, rf(0.13)), k=0.03)
    # chain up to the neck on either side
    for sx in (-1, 1):
        a0 = bail + bh * 0.2
        a1 = J["neck"] + side_c * sx * 1.35 * s - up_c * 0.3
        mid = lerp(a0, a1, 0.5) + side_c * sx * 0.6
        path = []
        for i in range(13):
            t_ = i / 12
            pp = (1 - t_) ** 2 * a0 + 2 * (1 - t_) * t_ * mid + t_ * t_ * a1
            qq = f.surface_point(pp - fwd_xy * 2.5, fwd_xy, t_max=6.0)
            if qq is not None:
                path.append(qq + grad(f, qq) * 0.12)
        if len(path) < 3:
            continue
        if config.FDM:
            tube(f, path, 0.5, k=0.04)
            continue
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))]
        pitch = 0.62
        for j, u in enumerate(np.arange(0.1, L[-1], pitch)):
            i = min(np.searchsorted(L, u, side="right") - 1, len(path) - 2)
            tt = (u - L[i]) / max(L[i + 1] - L[i], 1e-6)
            c = lerp(path[i], path[i + 1], tt)
            ax = _n(path[i + 1] - path[i])
            ng = grad(f, c)
            ring_ax = ng if j % 2 == 0 else _n(np.cross(ax, ng))
            ring_ax = _n(ring_ax - ax * (ring_ax @ ax))
            f.add(Torus(c, ring_ax, 0.36, rf(0.1)), k=0.0)


def greaves(f, J, sx, s):
    """Plate greave over the shin (a shell grown round the leg with a raised front ridge and a rolled top) and
    a poleyn with a fan wing over the knee."""
    rf = config.r_feature
    kn, an = J[("knee", sx)], J[("ankle", sx)]
    ax = _n(kn - an)
    fd = J[("toe", sx)]
    fd = _n(np.array([fd[0], fd[1], 0.0]))
    fd = _n(fd - ax * (fd @ ax))
    L = float(np.linalg.norm(kn - an))
    def rad_at(t):
        c = an + ax * L * t
        q = f.surface_point(c, fd, t_max=4.0)
        return 0.9 * s if q is None else float(np.linalg.norm(q - c))
    r0, r1 = rad_at(0.35), rad_at(0.8)
    a, b = an + ax * L * 0.3, an + ax * L * 0.9
    tg = config.fdm_pick(0.35, 0.5)
    f.add(Cone(a, b, r0 + tg, r1 + tg), k=0.25)
    f.add(Torus(b - ax * 0.05, ax, r1 + tg - 0.05, rf(0.16)), k=0.05)  # rolled top edge
    f.add(Torus(a + ax * 0.05, ax, r0 + tg - 0.05, rf(0.16)), k=0.05)
    pts = []
    for t in np.linspace(0.32, 0.88, 7):
        q = f.surface_point(an + ax * L * t, fd, t_max=4.0)
        if q is not None:
            pts.append(q)
    if len(pts) > 2:
        ridge_line(f, pts, rf(0.18), k=0.05)
    pc = kn + fd * 0.85 * s
    Mk = _basis(fd, ax)
    f.add(Ellipsoid(pc, np.array([0.95, 1.0, 0.62]) * s, Mk), k=0.15)  # poleyn cop
    side = _n(np.cross(ax, fd)) * -sx
    f.add(Ellipsoid(pc + side * 0.75 * s - fd * 0.25 * s, np.array([0.7, 0.75, 0.3]) * s, _basis(_n(fd + side), ax)), k=0.12)  # fan wing


def prayer_book(f, c, ang, H):
    """Closed prayer book lying on the flagstones: boards, a page block, a strap and a clasp."""
    M = _basis((0, 0, 1.0), (math.cos(ang), math.sin(ang), 0.0))  # columns: side, fwd, up
    a, b, u = M[:, 0], M[:, 1], M[:, 2]
    c = np.array([c[0], c[1], H])
    tb = config.fdm_pick(0.28, 0.45)
    hp = config.fdm_pick(0.42, 0.5)
    f.add(Box(c + u * (tb / 2), (1.55, 1.12, tb / 2), 0.08, M), k=0.08)  # lower board
    f.add(Box(c + u * (tb + hp / 2) + a * 0.02, (1.45, 1.02, hp / 2), 0.04, M), k=0.02)  # page block
    f.add(Box(c + u * (1.5 * tb + hp), (1.55, 1.12, tb / 2), 0.08, M), k=0.04)  # upper board
    f.add(Cone(c - a * 1.55 - b * 1.12 + u * (tb + hp / 2), c - a * 1.55 + b * 1.12 + u * (tb + hp / 2), tb + hp / 2), k=0.06)  # rounded spine
    if not config.FDM:
        for z in np.linspace(tb + 0.1, tb + hp - 0.1, 3):  # page lines on the fore-edge
            f.sub(Box(c + a * 1.47 + u * z, (0.06, 0.95, 0.025), 0.01, M), k=0.0)
    f.add(Box(c + a * 1.35 + u * (tb + hp / 2), (0.32, 0.3, tb + hp / 2 + 0.06), 0.06, M), k=0.03)  # clasp
    if not config.FDM:
        f.add(Box(c + u * (2 * tb + hp) - a * 0.2, (0.5, 0.5, 0.06), 0.03, M), k=0.03)  # cross on the cover
        f.add(Box(c + u * (2 * tb + hp) - a * 0.2, (0.16, 0.85, 0.06), 0.03, M), k=0.03)


# ------------------------------------------------------------------ model
def build(seed=22):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.125)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    side_c = Rc @ np.array([1.0, 0, 0])
    ops, det = [], []
    ops += torso_ops(J, belly=0.6, chest_mul=1.3)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2)
        ops += leg_ops(J, sx, trouser=1.1)
        b, d = boot_ops(J, sx, cuff=True, top=0.55, ground=g)
        ops += b
        det += d
    hb, hd, P = natural_head_ops(J, ears=True, hair=None, jaw=1.15, age=0.8)
    cap = skull_cap(J, P)
    guards = [cheek_guard(J, P, sx) for sx in (-1, 1)]
    horns = horn_ops(J, P, -1) + horn_ops(J, P, 1)
    zt = pel[2] + 1.0 * s
    hauberk = Dress((pel[0], pel[1] + 0.05, 0), 3.5 * s, 2.7 * s, zt, J[("knee", 1)][2] + 0.6, flare=0.2,
                    folds=(0.12, 12), hem_amp=0.12, bead=config.fdm_pick(0.3, 0.55), seed=seed)
    rh, lh = J[("hand", -1)], J[("hand", 1)]
    fb_r, fd_r = fist_ops(rh, MACE_UP, (-0.75, 0.0, -0.3), s=s * 1.05, rh=config.r_haft(0.45))
    sh_n = _n((0.3, -1.0, 0.05))
    fb_l, fd_l = fist_ops(lh, (0.05, 0.1, 1.0), _n(np.cross(sh_n, (0, 0, 1.0))) * -1.0, s=s * 1.05, rh=0.4)
    allops = ops + det + hb + hd + cap + horns + guards + [("add", hauberk, 0)] + fb_r + fb_l
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.4, np.max(his, 0) + 1.4
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], rh[2] + H_HI + 4.5, H + CROWN + 6.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    for sx in (-1, 1):
        heavy_boot(f, J, sx, g)
        greaves(f, J, sx, s)
    pitch, amp = config.fdm_pick(0.82, 1.3), config.fdm_pick(0.075, 0.11)
    # ---- mail sleeves (upper arm below the pauldron)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        for a, b in ((sh, el), (el, wr)):
            ax = _n(b - a)

            def where(X, a=a, b=b, ax=ax):
                q = X - a
                tt = (q @ ax) / float(np.linalg.norm(b - a))
                perp = np.linalg.norm(q - np.outer(q @ ax, ax), axis=1)
                return (tt > (0.5 if a is sh else 0.05)) & (tt < 1.1) & (perp < 1.8 * s)
            mail_texture(f, where, a, ax, -up_c if sx < 0 else up_c, pitch, amp)
    # ---- hauberk skirt with mail
    f.apply(hauberk, "add", 0.3)
    mail_texture(f, lambda X: (X[:, 2] < zt - 0.2) & (X[:, 2] > hauberk.zb - 0.6) & (np.hypot(X[:, 0] - pel[0], X[:, 1] - pel[1]) < 6.5),
                 (pel[0], pel[1], 0), (0, 0, 1.0), (0, 1.0, 0), pitch, amp)
    # mail over the shoulders and round the neck (the cuirass covers the rest)
    cc = J["chest"]
    mail_texture(f, lambda X: (X[:, 2] > cc[2] + 1.0 * s) & (X[:, 2] < J["neck"][2] + 0.6) & (np.linalg.norm(X - cc, axis=1) < 6.5 * s),
                 cc, up_c, fwd_c, pitch, amp)
    cloth_noise(f, J, seed, amp=0.03, cell=1.3, keep_clear=[(J["head"], 3.8 * hs), (rh, 2.0), (lh, 2.0)])
    # ---- cuirass, then the tabard over it, then the belt
    z_neck_edge = cuirass(f, J)
    tabard(f, J, z_neck_edge - 0.35, hauberk.zb + 1.0, seed)
    bw = config.fdm_min(1.15, 1.5)
    z_belt = belt_top(J, bw)
    wide_belt(f, J)
    # ---- pauldrons and gauntlets
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        out = _n(Rc @ np.array([sx * 1.0, 0, 0.45]))
        dc = sh + out * 0.35 * s + up_c * 0.3
        f.add(Ellipsoid(dc, np.array([2.0, 2.05, 1.3]) * s, _basis(out, fwd_c)), k=0.12)
        f.add(Torus(dc + out * 0.55 * s, out, 1.92 * s, rf(0.24)), k=0.06)
        for k_ in range(3):
            c0 = sh + ax * (1.05 + 0.68 * k_) * s + out * 0.15
            rr = (1.62 - 0.1 * k_) * s * 1.1
            half = Plane(c0, -_n(out - ax * (out @ ax)))  # keep only the outer half of the arm
            f.add(Inter(Cone(c0 - ax * 0.32, c0 + ax * 0.36, rr + 0.08, rr + 0.02), half), k=0.12)
            f.add(Inter(Torus(c0 + ax * 0.33, ax, rr - 0.03, rf(0.12)), half), k=0.12)
            if k_ == 0:
                q = f.surface_point(c0, out, t_max=3.0)
                if q is not None:
                    f.add(Sphere(q, rf(0.2)), k=0.03)
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        axf = _n(wr - el)
        f.add(Cone(wr - axf * 1.15, wr + axf * 0.2, 1.3 * s, 0.9 * s), k=0.08)
        f.add(Torus(wr - axf * 1.1, axf, 1.26 * s, rf(0.16)), k=0.03)
    # ---- head: naturalistic dwarven face, helm, beard with plaits
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    face_features(f, J, P)
    for op, q, k in cap:
        f.apply(q, op, k)
    helm_frame(f, J, P, seed)
    for op, q, k in guards + horns:
        f.apply(q, op, k)
    INFO["braid_end"] = [round(float(q[2] - H), 2) for q in beard_and_plaits(f, J, P, z_belt + 0.15, 2.25 * s, seed)]
    # ---- holy symbol below the beard's point, between the plaits
    z_bt = float(P((0, -1.8, -4.7))[2])  # lowest point of the beard
    zc = max(min(z_bt - 1.6, cc[2] + 0.5), z_belt + 1.4)
    INFO["symbol_z"] = round(zc - H, 2)
    holy_symbol(f, J, np.array([cc[0], cc[1], zc]), seed)
    # ---- mace, raised upright beside the right shoulder
    up = MACE_UP
    rhh = config.r_haft(0.45)
    f.add(Cone(rh - up * H_LO, rh + up * H_HI, rhh), k=0.05)
    grip_wrap(f, rh + up * 0.2, up, 2.6, rhh, turns=5, s=s)
    f.add(Sphere(rh - up * H_LO, 0.6), k=0.05)  # pommel
    f.add(Torus(rh - up * (H_LO - 0.45), up, rhh + 0.1, rf(0.16)), k=0.04)  # pommel collar
    top = rh + up * H_HI
    f.add(Cone(top - up * 0.3, top + up * 2.4, 0.62, 0.55), k=0.06)  # core
    f.add(Torus(top - up * 0.15, up, 0.68, rf(0.22)), k=0.05)  # lower collar
    f.add(Torus(top + up * 2.35, up, 0.6, rf(0.18)), k=0.05)  # upper collar
    Ub = _n(np.cross(up, (0, -1.0, 0)))
    Vb = np.cross(up, Ub)
    ft = config.fdm_pick(0.62, 1.0)
    for a in np.radians(np.arange(0, 360, 60) + 15):
        d = math.cos(a) * Ub + math.sin(a) * Vb
        f.add(Plate(top, d, up, [(0.2, 0.15), (1.15, 0.55), (1.25, 1.45), (1.05, 2.0), (0.2, 2.25)], ft, rr=0.1), k=0.05)
    f.add(Cone(top + up * 2.4, top + up * 3.1, 0.42, rf(0.18)), k=0.06)  # top spike
    INFO["mace_top"] = float((top + up * 3.1)[2] - H)
    for op, q, k in fb_r + fd_r:
        f.apply(q, op, k)
    # ---- shield on the left forearm
    el, wr = J[("elbow", 1)], J[("wrist", 1)]
    fa = lerp(el, wr, 0.6)
    sc_c = fa + sh_n * (0.95 * s + config.fdm_pick(0.9, 1.25) / 2 - 0.1) + np.array([1.8, 0.0, -0.3])
    heater_shield(f, sc_c, sh_n, (0, 0, 1.0), seed + 5)
    for op, q, k in fb_l + fd_l:
        f.apply(q, op, k)
    # gauntlet lames over the backs of the hands
    for hand, bk in ((rh, (-0.75, 0.0, -0.3)), (lh, _n(np.cross(sh_n, (0, 0, 1.0))) * -1.0)):
        bkn = _n(np.asarray(bk, float))
        for j in range(3):
            q = f.surface_point(hand - bkn * 0.3, bkn, t_max=3.0)
            if q is None:
                continue
            ax2 = _n(J[("wrist", 1 if hand is lh else -1)] - hand)
            f.add(Ellipsoid(q + ax2 * (0.35 + 0.42 * j) * s + bkn * 0.05, np.array([0.75, 0.24, 0.3]) * s,
                            _basis(bkn, ax2)[:, [0, 2, 1]]), k=0.06)
    # ---- base: a prayer book on the flagstones behind his right heel
    prayer_book(f, (-6.6, 4.6), math.radians(-35), H)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the horns and the mace rise above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dwarf_cleric.py",
#  "items": [
#   {"id": "detail:dwarf_cleric", "name": "Dwarf Cleric", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/dwarf_cleric.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "boots", "braids", "greaves", "helm", "horns", "moustache", "nasal"],
#     "gear": ["belt", "chain", "heater shield", "holy symbol", "prayer book", "tabard"],
#     "pose": ["broad stance"],
#     "race": ["dwarf"],
#     "role": ["cleric"],
#     "weapons": ["mace"]}}
#  ]}
# ///
