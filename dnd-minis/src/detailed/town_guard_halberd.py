"""Town Guard (halberd) (#41), Medium, 25 mm base: a gate guard standing his post, feet apart, the halberd
grounded beside his right foot and held upright in his right fist, the left hand resting on the hilt of
a sidesword at his hip.

Helm: a sallet (a rounded skull with a midline comb, the tail sweeping down and out over the nape, a
visor over the eyes with a horizontal sight slit under a flanged brow, pivot rivets at the temples)
over a bevor that covers the chin and throat, its top edge rolled. Body: a brigandine (a cloth-covered
coat of small plates, shown as rows of rivet heads on a quilted cover, rolled borders at the neck, arm
holes and hem, a buckled belt) over a mail skirt with a ring texture that hangs to mid-thigh; spaulders
of three lames on each shoulder, vambraces with flared cuffs, knee cops with side wings, hose and
boots. Halberd: shaft with an iron butt cap, two riveted langets, a socket with two collars, an axe
blade with a convex bevelled edge, a beard and a pierced hole, a downturned back spike and a long
four-sided top spike. Sidesword: scabbard with a locket and chape, cross-guard, wrapped grip, pommel.
Cobblestone base (the gate road).

Realism pass: the visor is raised and rests over the brow, so the face shows between the sallet's
cheeks and the bevor: a naturalistic head (open eyes, nasolabial folds, crow's feet) with a broken
nose and stubble on the cheeks. The sight slit and the flanged lower edge stay on the raised visor. A
livery badge (a shield with the town's tower, as on the mayor's medallion) is riveted to the left
breast; a ring of three gate keys and a flap pouch hang from the belt; the brigandine has a centre-back
seam; the halberd carries a tassel of cords under the socket; the vambraces are strapped and buckled.
Base: a cast horseshoe with its nail holes and a loose, sunken cobble. FDM leaves the visor plate,
back seam, vambrace straps and keys off (they fall below 1 mm) and thickens the badge and tassel.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.arms import first_hit, halberd, rivet_grid
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus, cloth_noise
from detailed.goblin import texture
from detailed.goblin_boss import mail_pass
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.goblin_boss import Disc
from detailed.human import (Inter, Plane, Union, add_strap, arm_ops, boot_ops, fist_ops, grip_wrap, leg_ops,
                            sleeve_folds, solve_pose, surface_ring, torso_ops)

META = {"name": "Town Guard (halberd)", "diam": 25.0, "size": "M", "height": 31.0, "color": (122, 124, 128)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "guard",
        "weapons": ["halberd", "sword"], "gear": ["belt", "keys", "pouch", "livery badge"], "armor": "mixed",
        "features": ["helm", "boots", "raised visor", "stubble", "tassel"], "pose": "standing"}
INFO = {}
CROWN = 31.0
B_HALBERD = (-5.4, -1.9)
AX_HALBERD = (-0.04, -0.02, 1.0)


def halberd_point(H, z):
    ax = _n(AX_HALBERD)
    B = np.array([B_HALBERD[0], B_HALBERD[1], H - 0.2])
    return B + ax * (z - B[2]) / ax[2]


def pose(H):
    s = 1.03
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.4, 0.0), "pelvis_rot": (0, 0, -4), "chest_rot": (-3, 0, 6),
         "head_rot": (2, 0, -4),
         "ankle": {1: (2.15, 0.3, za), -1: (-2.0, 0.5, za)},
         "toe": {1: (0.35, -1.0, 0), -1: (-0.3, -1.0, 0)},
         "knee_pole": {1: (0.2, -1.0, 0.0), -1: (-0.2, -1.0, 0.0)},
         "hand": {1: (4.1, -1.6, H + 13.6), -1: tuple(halberd_point(H, H + 17.8))},
         "elbow_pole": {1: (1.0, 0.8, -0.4), -1: (-1.0, 0.7, -0.7)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.4, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


def rot_x(deg):
    a = math.radians(deg)
    return np.array([[1, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]])


# ------------------------------------------------------------------ helm
def sallet_ops(J, P):
    """Sallet with a visor and sight slit, over a bevor. Returns (body ops, detail ops)."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    rf = config.r_feature
    shell = Union([E((0, 0.2, 0.35), (2.45, 2.75, 2.6)),
                   E((0, 2.15, -1.3), (2.6, 2.35, 1.0))], k=0.7 * s)  # the tail flaring over the nape
    keep_above = Plane(P((0, 0, -1.25)), R @ -_n(np.array([0, 0.25, 1.0])))
    sallet = Inter(shell, keep_above, 0.08 * s)
    bev = Union([E((0, -0.95, -1.75), (2.2, 1.95, 1.45)),
                 E((0, -0.3, -3.05), (2.35, 2.2, 1.15))], k=0.6 * s)
    keep_below = Plane(P((0, 0, -1.15)), R @ _n(np.array([0, 0.25, 1.0])))
    bevor = Inter(bev, keep_below, 0.06 * s)
    body = [("add", sallet, 0.1), ("add", bevor, 0.12)]
    det = []
    # face opening: cut back through the shell between the brow and the bevor (the head is re-applied
    # afterwards, so the face fills the opening with a shadowed gap round it)
    det.append(("sub", Box(P((0, -2.55, -0.38)), np.array([1.5, 1.3, 0.78]) * s, 0.35 * s, R), 0.15))
    # raised visor: a plate lying over the brow and forehead, pivoted at the temples
    vis = Inter(Inter(E((0, 0.1, 0.4), (2.56, 2.8, 2.72)), Plane(P((0, 0, 0.42)), R @ np.array([0, 0, -1.0])), 0.05 * s),
                Inter(Plane(P((0, 0, 1.85)), R @ _n(np.array([0, 0.35, 1.0]))), Plane(P((0, -0.6, 0)), R @ np.array([0, 1.0, 0])), 0.05 * s),
                0.05 * s)
    if not config.FDM:  # FDM: the plate's edges print as slivers; the rolled edge and slit stay
        det.append(("add", vis, 0.05))
    pts = [P((x, -2.62 + 0.24 * x * x, 0.5)) for x in np.linspace(-1.75, 1.75, 9)]  # its rolled lower edge
    det += [("add", Cone(a, b, rf(0.2 * s)), 0.06) for a, b in zip(pts[:-1], pts[1:])]
    det.append(("sub", Box(P((0, -2.72, 1.22)), np.array([1.35, 0.5, 0.13]) * s, 0.05, R @ rot_x(-25)), 0.04))  # sight slit, now facing up
    # comb along the midline
    comb = [P((0, -1.7 + 0.5 * i, 2.15 + 0.85 * math.sin(math.pi * (i + 1) / 10))) for i in range(9)]
    det += [("add", Cone(a, b, rf(0.26 * s), rf(0.24 * s)), 0.25) for a, b in zip(comb[:-1], comb[1:])]
    # visor pivot rivets, brim rivets along the lower edge of the skull
    for sx in (-1, 1):
        det.append(("add", Sphere(P((sx * 2.4, -0.55, 0.15)), rf(0.28 * s)), 0.05))
        det.append(("add", Sphere(P((sx * 2.35, 0.9, -0.7)), rf(0.2 * s)), 0.04))
        det.append(("add", Sphere(P((sx * 1.6, 2.7, -1.45)), rf(0.2 * s)), 0.04))
    # bevor top edge rolled; a central ridge down its front
    rim = [P((math.sin(a) * 2.1, -math.cos(a) * 1.95 - 0.55, -1.15 + 0.25 * (math.cos(a) * 1.95 + 0.55) * 1.0 - 0.15))
           for a in np.linspace(-1.35, 1.35, 11)]
    det += [("add", Cone(a, b, rf(0.22 * s)), 0.06) for a, b in zip(rim[:-1], rim[1:])]
    det.append(("add", Cone(P((0, -2.5, -1.2)), P((0, -2.3, -3.0)), rf(0.2 * s), rf(0.16 * s)), 0.15))
    return body, det


# ------------------------------------------------------------------ model
def build(seed=41):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.11)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    ops, det = [], []
    ops += torso_ops(J, chest_mul=1.06)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    # brigandine: a stiff coat over the chest and belly
    ops.append(("add", Ellipsoid(Pc((0, 0.1, -0.4)), np.array([3.55, 2.55, 3.2]) * s, Rc), 1.0))
    ops.append(("add", Ellipsoid(Pp((0, -0.05, 2.0)), np.array([3.2, 2.45, 2.2]) * s, Rp), 1.0))
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12)
        ops += leg_ops(J, sx, trouser=0.98)
        b, d = boot_ops(J, sx, cuff=True, top=0.4, ground=g)
        ops += b
        det += d
    hb, hd, P = natural_head_ops(J, ears=False, hair=None, age=0.5)
    hd = hd + face_extras(J, P)
    helm, helm_det = sallet_ops(J, P)
    zt = pel[2] + 0.9 * s
    skirt = Dress((pel[0], pel[1] + 0.05, 0), 3.2 * s, 2.55 * s, zt, J[("knee", 1)][2] + 2.0, flare=0.22,
                  folds=(0.12, 14), hem_amp=0.12, bead=config.fdm_pick(0.32, 0.55), seed=seed)
    # ---- right fist on the halberd, left on the sword hilt
    rh = J[("hand", -1)]
    ax_h = _n(AX_HALBERD)
    B = halberd_point(H, H - 0.2)
    rs = config.r_haft(0.5)
    fb_r, fd_r = fist_ops(rh, ax_h, (-1.0, -0.35, 0.0), s=s * 0.98, rh=rs)
    lh = J[("hand", 1)]
    d_s = _n((0.25, 0.75, -1.0))
    fb_l, fd_l = fist_ops(lh, -d_s, (0.95, -0.2, 0.3), s=s * 0.98, rh=0.42)
    guard = lh + d_s * 1.35
    T_est = halberd_point(H, H + 31.5)
    props = base_props(H, seed)
    allops = ops + det + hb + hd + helm + [("add", skirt, 0)] + fb_r + fb_l + props
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], T_est[2] + 9.5)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    f.apply(skirt, "add", 0.3)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    # mail on the skirt below the brigandine hem
    z_hem = pel[2] + 1.2 * s
    mail_pass(f, lambda X: (X[:, 2] < z_hem - 0.3) & (X[:, 2] > skirt.zb + 0.8), seed,
              pitch=config.fdm_pick(0.5, 0.75), amp=config.fdm_pick(0.075, 0.1))
    # hose: soft folds at the knees and ankles
    for sx in (-1, 1):
        sleeve_folds(f, J[("knee", sx)], J[("ankle", sx)], 1.0 * s, n=2, s=s, side=J[("hip", sx)] - J[("knee", sx)])
    cloth_noise(f, J, seed, amp=0.03, cell=1.4, keep_clear=[(J["head"], 3.2 * hs), (J["chest"], 4.6 * s)])
    # ---- brigandine: hem, neck and arm borders; rivets in rows; front closure
    hem = surface_ring(f, z_hem * np.array([0, 0, 1.0]) + np.array([pel[0], pel[1], 0]), (0, 0, 1.0), (0, -1.0, 0), 0.3, n=44)
    add_strap(f, hem, np.array([pel[0], pel[1], z_hem]), config.fdm_min(0.55 * s, 1.3), config.fdm_min(0.4, 1.0), k=0.12)
    neck = surface_ring(f, J["neck"] - up_c * 0.6 * s, up_c, fwd_c, 0.3, n=30, t_max=5.0)
    for a_, b_ in zip(neck, neck[1:] + neck[:1]):
        if np.linalg.norm(b_ - a_) < 2.0:
            f.add(Cone(a_, b_, config.r_feature(0.36)), k=0.15)
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        ring = surface_ring(f, sh - Rc @ np.array([sx * 0.5, 0, 0]) * s, Rc @ np.array([1.0, 0, 0]), up_c, 0.3, n=20, t_max=4.0)
        for a_, b_ in zip(ring, ring[1:] + ring[:1]):
            if np.linalg.norm(b_ - a_) < 1.6:
                f.add(Cone(a_, b_, config.r_feature(0.3)), k=0.12)
    rays = []
    zs = np.arange(-3.6, 2.3, 0.95)
    for i, z in enumerate(zs):
        for a in np.radians(np.arange(-160, 181, 13) + (6.5 if i % 2 else 0.0)):
            if abs(math.degrees(a)) < 6:  # front opening
                continue
            d = Rc @ np.array([math.sin(a), -math.cos(a), 0.0])
            o = J["chest"] + Rc @ (np.array([0, 0.1, z]) * s)
            rays.append((o, d))
    for z in np.arange(-0.9, 2.6, 0.95):
        for a in np.radians(np.arange(-160, 181, 13)):
            if abs(math.degrees(a)) < 6:
                continue
            rays.append((Pp((0, 0, z + 0.9)), Rp @ np.array([math.sin(a), -math.cos(a), 0.0])))
    sel = []
    for o, d in rays:
        q = first_hit(f, o, d, t_max=5.5)
        if q is None or abs(grad(f, q) @ np.array([0, 0, 1.0])) > 0.7:
            continue
        if q[2] > J["chest"][2] + 2.6 * s or q[2] < z_hem + 0.45:
            continue
        if any(np.linalg.norm(q - J[("sh", sx)]) < 1.75 * s for sx in (-1, 1)):
            continue
        sel.append((o, d))
    INFO["rivets"] = rivet_grid(f, sel, r=config.fdm_pick(0.2, 0.5), t_max=5.5, sink=0.07)
    # quilting between the rivet rows (shallow horizontal channels)
    if not config.FDM:
        for z in zs[:-1] + 0.475:
            ring = surface_ring(f, J["chest"] + Rc @ (np.array([0, 0.1, z]) * s), up_c, fwd_c, 0.0, n=36, t_max=5.0)
            for a_, b_ in zip(ring, ring[1:] + ring[:1]):
                if np.linalg.norm(b_ - a_) < 1.2 and min(np.linalg.norm(a_ - J[("sh", sx)]) for sx in (-1, 1)) > 1.9 * s:
                    f.sub(Cone(a_, b_, 0.07), k=0.04)
    # front closure: a placket with three strap-and-buckle pairs
    for z in (1.6, -0.6, -2.8):
        q = f.surface_point(J["chest"] + Rc @ (np.array([0, 0.1, z]) * s), fwd_c, t_max=6.0)
        if q is None:
            continue
        nq = grad(f, q)
        uu = _n(np.cross(up_c, nq))
        M = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(q + nq * 0.06 - uu * 0.55, (0.62, 0.3, config.fdm_min(0.25, 0.5)), 0.1, M), k=0.05)
        f.add(Box(q + nq * 0.14 + uu * 0.25, (0.36, 0.38, config.fdm_min(0.25, 0.5)), 0.1, M), k=0.05)
        if not config.FDM:
            f.sub(Box(q + nq * 0.3 + uu * 0.25, (0.17, 0.2, 0.14), 0.04, M), k=0.02)
    # belt over the brigandine hem with a buckle
    wc = np.array([pel[0], pel[1], z_hem + 0.9 * s])
    belt = surface_ring(f, wc, (0, 0, 1.0), (0, -1.0, 0), 0.4, n=44, out=0.1)
    add_strap(f, belt, wc, config.fdm_min(0.7 * s, 1.3), config.fdm_min(0.36 * s, 1.0), k=0.1)
    if belt:
        front = min(belt, key=lambda q: q[1])
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(front + nq * 0.22 + uu * 0.5, (0.5, 0.48, config.fdm_min(0.18, 0.5)), 0.1, Mb), k=0.05)
        f.sub(Box(front + nq * 0.42 + uu * 0.5, (0.28, 0.26, 0.2), 0.05, Mb), k=0.03)
    # ---- spaulders (three lames), vambraces, knee cops
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        out = _n(Rc @ np.array([sx * 1.0, 0, 0.4]))
        f.add(Ellipsoid(sh + out * 0.35 * s + up_c * 0.2, np.array([1.75, 1.85, 1.15]) * s, _basis(out, fwd_c)), k=0.3)
        for k_ in range(3):
            c0 = sh + ax * (0.9 + 0.75 * k_) * s + out * 0.1
            f.add(Cone(c0 - ax * 0.3, c0 + ax * 0.38, (1.42 - 0.1 * k_) * s, (1.36 - 0.1 * k_) * s), k=0.06)
        for k_ in range(3):  # lame edges
            c0 = sh + ax * (0.9 + 0.75 * k_ + 0.38) * s + out * 0.1
            if not config.FDM:
                f.sub(Torus(c0, ax, (1.36 - 0.1 * k_) * s + 0.02, 0.07), k=0.03)
        f.add(Sphere(sh + out * 1.55 * s + up_c * 0.35, config.r_feature(0.3)), k=0.06)  # rivet at the point
        axf = _n(wr - el)
        f.add(Cone(el + axf * 0.7, wr - axf * 0.1, 0.88 * s, 0.82 * s), k=0.2)  # vambrace
        f.add(Cone(wr - axf * 0.35, wr + axf * 0.15, 0.85 * s, 0.98 * s), k=0.06)  # flared cuff
        f.add(Torus(el + axf * 0.7, axf, 0.86 * s, config.r_feature(0.14)), k=0.04)
        sleeve_folds(f, el, sh, 1.05 * s, n=1, s=s, side=wr - el)
        kn = J[("knee", sx)]
        kfw = _n(np.cross(J[("ankle", sx)] - J[("hip", sx)], np.array([1.0, 0, 0]))) * -1
        kfw = kfw if kfw[1] < 0 else -kfw
        f.add(Ellipsoid(kn + kfw * 0.65 * s, np.array([1.05, 0.6, 1.1]) * s, _basis(kfw, (0, 0, 1.0))[:, [0, 2, 1]]), k=0.15)
        f.add(Ellipsoid(kn + kfw * 0.2 * s + np.array([0.85 * sx, 0, 0]) * s, np.array([config.fdm_pick(0.45, 0.6), 0.75, 0.75]) * s), k=0.2)  # side wing
    # ---- sidesword at the left hip
    throat = guard + d_s * 0.25
    tip = throat + d_s * 10.0
    tube(f, [throat, tip - d_s * 0.6], [0.58, 0.45], k=0.05)
    f.add(Cone(tip - d_s * 0.9, tip, 0.55, config.fdm_pick(0.34, 0.5)), k=0.06)
    f.add(Cone(throat - d_s * 0.05, throat + d_s * 0.7, 0.68), k=0.05)
    gx = _n(np.cross(d_s, (0, -1.0, 0.25)))
    f.add(Cone(guard - gx * 1.45, guard + gx * 1.45, config.r_feature(0.3)), k=0.06)
    for sg in (-1, 1):
        f.add(Sphere(guard + gx * sg * 1.5, config.r_feature(0.38)), k=0.05)
    f.add(Cone(guard - d_s * 0.1, lh - d_s * 1.3, 0.4, 0.38), k=0.04)
    if not config.FDM:
        grip_wrap(f, lh - d_s * 0.2, d_s, 2.0, 0.4, turns=5, s=1.0)
    f.add(Sphere(lh - d_s * 1.6, 0.58), k=0.06)
    # ---- head, helm
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in helm:
        f.apply(q, op, k)
    for op, q, k in helm_det:
        f.apply(q, op, k)
    # the face again, inside the opening; cuts (eye sockets, temples) are limited to the opening so
    # they do not bite into the helm
    opening = Box(P((0, -2.55, -0.38)), np.array([1.5, 1.3, 0.78]) * hs, 0.35 * hs, Rh)
    for op, q, k in hb + hd:
        f.apply(q if op == "add" else Inter(q, opening, 0.0), op, k)
    # ---- halberd and hands
    INFO["halberd_top"] = float(halberd(f, B, ax_h, (-0.9, 0.45, 0.0), (T_est - B) @ ax_h, rs)[2] - H)
    guard_extras(f, J, B, ax_h, rs, belt, seed)
    for op, q, k in props:
        f.apply(q, op, k)
    for op, q, k in fb_r + fd_r + fb_l + fd_l:
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + m_body


def face_extras(J, P):
    """Broken nose bump and stubble stipple over the cheeks and upper lip. Returns detail ops."""
    s = J["hs"]
    ops = [("add", Sphere(P((0.05, -2.45, -0.3)), 0.2 * s), 0.08)]
    if not config.FDM:
        rng = np.random.default_rng(7)
        for _ in range(40):
            x = rng.uniform(-1.25, 1.25)
            z = rng.uniform(-1.35, -0.75)
            if abs(x) < 0.55 and z > -1.0:
                continue  # leave the nose clear
            y = -2.3 + 0.35 * x * x
            ops.append(("sub", Sphere(P((x, y, z)), 0.05 * s), 0.0))
    return ops


def guard_extras(f, J, B, ax_h, rs, belt, seed):
    s, Rc, Rp = J["s"], J["Rc"], J["Rp"]
    rf = config.r_feature
    up = np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    # ---- livery badge on the left breast: a heater shield with a tower, riveted at the top corners
    q = f.surface_point(J["chest"] + Rc @ (np.array([1.35, 0.1, 0.9]) * s), _n(fwd_c + Rc @ np.array([0.25, 0, 0])), t_max=6.0)
    if q is not None:
        nq = grad(f, q)
        uu = _n(np.cross(up, nq))
        vv = np.cross(nq, uu)
        M = np.stack([uu, vv, nq], 1)
        t = config.fdm_pick(0.7, 1.0)
        c = q + nq * config.fdm_pick(0.2, 0.3)
        f.add(Box(c + vv * 0.35, (0.95, 0.55, t / 2), 0.08, M), k=0.06)
        f.add(Inter(Sphere(c - vv * 0.1, 1.0), Box(c - vv * 0.3, (1.0, 0.75, t / 2), 0.08, M), 0.05), k=0.06)
        e = c + nq * t * 0.5
        f.add(Box(e - vv * 0.1, (0.3, 0.38, config.fdm_min(0.1, 0.4)), 0.04, M), k=0.03)  # keep
        for x in (-0.22, 0.0, 0.22):
            f.add(Box(e + vv * 0.36 + uu * x, (0.07, 0.1, config.fdm_min(0.1, 0.4)), 0.02, M), k=0.02)
        for sg in (-1, 1):
            f.add(Sphere(e + vv * 0.7 + uu * sg * 0.75, rf(0.16)), k=0.03)
    # ---- centre-back seam of the brigandine cover
    pts = []
    for z in np.linspace(2.0, -3.6, 10):
        o = J["chest"] + Rc @ (np.array([0, 0.1, z]) * s)
        q = f.surface_point(o, -fwd_c, t_max=6.0)
        if q is not None:
            pts.append(q - grad(f, q) * 0.03)
    for a_, b_ in zip(pts[:-1] if not config.FDM else [], pts[1:]):
        f.sub(Cone(a_, b_, 0.09), k=0.04)
    # ---- vambrace straps with buckles (two per forearm; resin only, thin bands on FDM)
    for sx in ((-1, 1) if not config.FDM else ()):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        axf = _n(wr - el)
        for t in (0.35, 0.72):
            c0 = lerp(el + axf * 0.7, wr, t)
            ring = surface_ring(f, c0, axf, (0, 0, 1.0), 0.0, n=18, t_max=3.0)
            add_strap(f, ring, c0, config.fdm_min(0.36, 0.8), config.fdm_min(0.16, 0.6), k=0.04)
            o = _n(np.cross(axf, (0, 0, 1.0)) * -sx)
            q = f.surface_point(c0, o, t_max=3.0)
            if q is not None:
                f.add(Box(q + o * 0.15, (0.32, 0.28, config.fdm_min(0.12, 0.45)), 0.06, _basis(o, axf)[:, [1, 2, 0]]), k=0.03)
    # ---- belt: ring of gate keys at the right rear, a flap pouch at the left rear
    if belt and not config.FDM:  # keys: resin only (below the FDM minimum as separate shanks and bits)
        side = max(belt, key=lambda q: q @ (Rp @ _n(np.array([-1.0, 0.7, 0]))))
        nq = grad(f, side)
        rc = side + nq * 0.6 - up * 1.0
        f.add(Torus(rc, _n(np.cross(nq, up)), 0.75, config.fdm_pick(0.3, 0.7)), k=0.08)  # iron ring
        tube(f, [side + nq * 0.15, rc + up * 0.75], config.fdm_pick(0.32, 0.45), k=0.04)
        for i, (a, L) in enumerate(((-0.45, 2.3), (0.05, 2.8), (0.5, 2.0))):
            d = _n(-up + np.cross(nq, up) * a * 0.6 + nq * 0.25)
            top = rc - up * 0.7 + np.cross(nq, up) * a * 0.5
            f.add(Torus(top - d * 0.2, _n(np.cross(d, nq)), config.fdm_pick(0.36, 0.5), config.fdm_pick(0.3, 0.7)), k=0.08)  # bow
            f.add(Cone(top + d * 0.1, top + d * L, config.fdm_pick(config.r_haft(0.15), 0.6)), k=config.fdm_pick(0.03, 0.1))  # shank
            bit = top + d * (L - 0.35)
            f.add(Box(bit + np.cross(d, nq) * 0.3, (config.fdm_pick(0.3, 0.5), 0.35, config.fdm_min(0.3, 0.65)), 0.08,
                      np.stack([_n(np.cross(d, nq)), d, nq], 1)), k=0.03)  # bit
    if belt:
        side = max(belt, key=lambda q: q @ (Rp @ _n(np.array([1.0, 0.9, 0]))))
        nq = grad(f, side)
        tg = _n(np.cross(up, nq))
        Mq = np.stack([tg, nq, up], 1)
        c = side + nq * 0.55 - up * 0.95
        f.add(Box(c, np.array([0.95, 0.55, 0.95]), 0.3, Mq), k=0.12)
        f.add(Box(c + nq * 0.45 + up * 0.35, np.array([1.0, config.fdm_min(0.28, 0.55), 0.7]), 0.2, Mq), k=0.08)
        f.add(Sphere(c + nq * 0.75 - up * 0.15, rf(0.2)), k=0.04)
    # ---- tassel of cords below the halberd socket
    top = B + ax_h * (J["crown"][2] - B[2] - 3.4)
    f.add(Torus(top, ax_h, rs + 0.18, rf(0.2)), k=0.04)
    for a in np.radians(np.arange(0, 360, 72)):
        d = np.array([math.cos(a), math.sin(a), 0.0])
        tube(f, [top + d * (rs + 0.1), top + d * (rs + 0.45) - up * 1.1, top + d * (rs + 0.35) - up * 2.0],
             [config.fdm_pick(0.34, 0.6), config.fdm_pick(0.32, 0.58), config.fdm_pick(0.3, 0.55)], k=0.08)


def base_props(H, seed):
    """A horseshoe lying on the cobbles and a loose cobble sunk at one corner."""
    rf = config.r_feature
    ops = []
    c = np.array([5.6, -6.4, H + 0.25])
    rot = math.radians(35)
    pts = []
    for a in np.linspace(-1.15 * math.pi, 0.15 * math.pi, 14):
        a2 = a + rot
        pts.append(c + np.array([1.55 * math.cos(a2), 1.75 * math.sin(a2) * 0.92, 0.0]))
    w = config.fdm_pick(0.34, 0.7)
    for a_, b_ in zip(pts[:-1], pts[1:]):
        ops.append(("add", Box((a_ + b_) / 2, np.array([config.fdm_pick(0.42, 0.65), w, np.linalg.norm(b_ - a_) / 2 + 0.05]), 0.12,
                               _basis(b_ - a_, (0, 0, 1.0))), 0.08))
    for i in (2, 4, 9, 11):  # nail holes along the web
        ops.append(("sub", Sphere(pts[i] + np.array([0, 0, w]), 0.13), 0.02))
    for e in (pts[0], pts[-1]):  # calkins
        ops.append(("add", Sphere(e, 0.42), 0.08))
    st = np.array([-7.0, -5.0, H - 0.15])
    ops.append(("add", Box(st, np.array([1.2, 0.95, 0.55]), 0.35, _basis((0.25, 0.1, 1.0), (1.0, 0.4, 0))), 0.1))
    return ops


def measure_height(m):
    """Crown of the skull above the base top (the sallet's comb rises about 1 mm above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/town_guard_halberd.py",
#  "items": [
#   {"id": "detail:town_guard_halberd", "name": "Town Guard (halberd)", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/town_guard_halberd.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "forest", "grassland", "hills", "mountain", "urban"],
#     "features": ["boots", "helm", "raised visor", "stubble", "tassel"],
#     "gear": ["belt", "keys", "livery badge", "pouch"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["guard"],
#     "weapons": ["halberd", "sword"]}}
#  ]}
# ///
