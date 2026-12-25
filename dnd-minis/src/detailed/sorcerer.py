"""Half-Elf Sorcerer, Medium, 25 mm base: a young half-elf sorcerer in a casting stance on a flagstone floor.

Pose: left foot forward and turned out, right foot back, weight forward, chest and head turned toward
the casting side. The right arm is thrown out forward with an open, spread hand; from its palm a round,
jagged lightning bolt strikes the floor (three forks, a few crackle sparks at the palm, a scorch burst
at the strike point); the left hand holds a short carved wand pointing forward-down. Head: a young
half-elf face with short pointed ears and long hair blown up, back and sideways by the magic: 34 tapered,
flattened locks over the crown all streaming the same way, hugging the scalp and lifting at their pointed
tips (they were round tousled clumps), and 11 broad locks down the back, the lowest resting on the upper back. Robe: a folded under-robe and a slightly larger open outer coat with
a rolled edge whose hem is swept back and sideways by the wind, a stiff standing collar open in front,
billowing sleeves with hollow, turned cuffs and long drapes, a sash with a knot and two wind-blown
tails. An arcane ring with twelve raised runes is fused to the hem and held on the floor by three
flame-like wisps. Soft shoes.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus, cloth_noise
from detailed import bandit_kit as kit
from detailed.human import (add_strap, arm_ops, fist_ops, head_ops, open_hand_ops, solve_pose, surface_ring,
                            torso_ops)

META = {"name": "Half-Elf Sorcerer", "diam": 25.0, "size": "M", "height": 31.5, "color": (126, 118, 140)}
TAGS = {"category": "hero", "race": "half-elf", "creature_type": "humanoid", "role": "sorcerer",
        "weapons": ["wand"], "gear": ["sash", "arcane ring"], "armor": "none", "features": ["pointed ears",
        "long hair", "robe", "coat", "lightning", "magic effect"], "pose": "casting"}
INFO = {}
CROWN = 31.5
GROOVES = False
WAND_DIR = _n((0.15, -0.86, -0.5))  # forward and down, 30 degrees below horizontal


# ------------------------------------------------------------------ pose
def pose(H):
    s = 1.08
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.3, -0.3, 0.0), "pelvis_rot": (1, 0, -8), "chest_rot": (3, 0, -7),
         "head_rot": (3, 0, -10),
         "ankle": {1: (2.5, -3.4, za), -1: (-2.3, 1.8, za)},
         "toe": {1: (0.34, -0.94, 0), -1: (-0.3, -0.95, 0)},
         "knee_pole": {1: (0.1, -1.0, 0.0), -1: (-0.1, -1.0, 0.0)},
         "hand": {1: (4.0, -3.0, H + 12.5), -1: (-5.4, -7.0, H + 20.5)},
         "elbow_pole": {1: (0.6, 0.8, -0.5), -1: (-0.3, 0.5, -0.9)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.3, -0.3, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ helpers
def collar_shell(base, axis, fwd, h, r0, r1, th, cut_deg):
    """Standing collar: frustum shell round `axis` from base, radius r0 -> r1 over h, wall th, with a
    front sector of 2 * cut_deg cut away (toward fwd)."""
    base, axis = np.asarray(base, float), _n(axis)
    fw = _n(np.asarray(fwd, float) - axis * (np.asarray(fwd, float) @ axis))
    sd = np.cross(axis, fw)
    cc = math.cos(math.radians(cut_deg))

    def fn(X, Y, Z):
        dx, dy, dz = X - base[0], Y - base[1], Z - base[2]
        t = dx * axis[0] + dy * axis[1] + dz * axis[2]
        pu = dx * fw[0] + dy * fw[1] + dz * fw[2]
        pv = dx * sd[0] + dy * sd[1] + dz * sd[2]
        r = np.sqrt(pu * pu + pv * pv)
        rc = r0 + (r1 - r0) * np.clip(t / h, 0, 1)
        d = np.abs(r - rc) - th / 2
        d = np.maximum(d, np.maximum(-t, t - h))
        cosang = pu / np.maximum(r, 1e-6)
        return np.maximum(d, (cosang - cc) * 1.5)

    e = r1 + h + 1.0
    return Func(fn, base - e, base + e), fw, sd


def wedge_w(Z, z_waist, z_top, z_hem):
    """Width of the open front of the outer coat: narrow at the chest, 2 mm at the waist, 3 mm at the hem."""
    up = 0.5 + 2.1 * np.clip((z_top - Z) / (z_top - z_waist), 0, 1)
    dn = 2.6 + 0.8 * np.clip((z_waist - Z) / (z_waist - z_hem), 0, 1.2)
    return np.where(Z > z_waist, up, dn)


# ------------------------------------------------------------------ model
def swept_hair(P, Rh, hs, rng, n=34):
    """Hair blown by the spell (detail pass): a scalp cap, then n tapered, flattened locks rooted over
    the crown and sides, all streaming the same way (up, back and toward +x, away from the casting hand)
    and lifting toward their tips, each lock a chain of flat ellipsoids lying on the one beneath, so the
    hair reads as a wind-swept mass of pointed locks instead of round clumps. Local head frame:
    P maps local -> world, hs is the head scale."""
    cc, cr = np.array([0, 0.2, 0.1]), np.array([1.95, 2.25, 2.25])
    rf = config.r_feature
    ops = [("add", Ellipsoid(P(cc + np.array([0, 0.2, 0.2])), cr * 1.03 * hs, Rh), 0.25 * hs)]  # scalp cap
    wind = _n(np.array([0.45, 0.8, 0.6]))
    th0, th1 = config.fdm_pick(0.42, 0.6), config.fdm_pick(0.31, 0.52)
    k = tries = 0
    while k < n and tries < 40 * n:
        tries += 1
        u = _n(rng.normal(size=3))
        if u[2] < -0.05 or (u[1] < -0.35 and u[2] < 0.6) or (abs(u[0]) > 0.8 and u[2] < 0.25):
            continue  # keep the face and ears clear
        root = cc + u * cr * 0.98
        nrm = _n(u / cr)
        L = float(rng.uniform(1.4, 2.2)) * (1.15 if u[1] > 0.2 else 1.0)
        dv = wind + rng.normal(0, 0.08, 3)
        dv = _n(dv - nrm * (dv @ nrm) * 0.7)
        pts, nrms = [], []
        for t in np.linspace(0.0, 1.0, 6):
            q = root + dv * L * t
            v = (q - cc) / cr
            r = float(np.linalg.norm(v))
            q = cc + (q - cc) / r * (1.04 + 0.28 * t ** 3)  # hugging the scalp, only the tip lifting off
            pts.append(q)
            nrms.append(_n((q - cc) / cr))
        for j in range(len(pts)):
            a_, b_ = pts[max(j - 1, 0)], pts[min(j + 1, len(pts) - 1)]
            tg = Rh @ _n(b_ - a_)
            tt = j / (len(pts) - 1)
            w = max(0.62 * (1 - tt) + 0.2 * tt, rf(0.3) / hs)
            th = th0 + (th1 - th0) * tt
            seg = float(np.linalg.norm(b_ - a_)) / 2 * hs
            ops.append(("add", Ellipsoid(P(pts[j]), (w * hs, th, seg * 0.8 + 0.2), _basis(tg, Rh @ nrms[j])), 0.12))
        k += 1
    return ops


def build(seed=31):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.106, 0.108))
    rf, rh_ = config.r_feature, config.r_haft
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    rng = np.random.default_rng(seed)
    pel = J["pelvis"]
    ops = torso_ops(J, belly=0.0, chest_mul=0.9)
    ops += kit.torso_extra_ops(J)
    for sx in (-1, 1):
        ops += kit.arm_ops(J, sx, sleeve=0.95)
    hb, hd, P = kit.head_ops(J, ears=True, hair=None, jaw=0.88)
    up_h = Rh @ np.array([0, 0, 1.0])
    # ---- face: straight brows, defined cheekbones, narrow chin, closed lips (lips and mouth line from head_ops)
    face = []
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    for sx in (-1, 1):
        face.append(("add", Cone(P((sx * 0.22, -2.1, 0.44)), P((sx * 1.02, -2.02, 0.5)), rf(0.15 * hs), rf(0.13 * hs)), 0.06))  # straight brows
        # short pointed half-elf ear: top extended 0.6 mm up and back
        top = P((sx * 1.99, 0.2, 0.28))
        tip = top + Rh @ np.array([sx * 0.15, 0.3, 0.0]) + up_h * 0.6
        face.append(("add", Cone(top - up_h * 0.25, tip, rf(0.3), rf(0.2)), 0.1))
    hair = swept_hair(P, Rh, hs, rng)
    hair.append(("add", Ellipsoid(P((0, 0.9, -1.2)), np.array([1.8, 1.3, 1.9]) * hs, Rh), 0.5))  # nape
    waist = pel + Rp @ (np.array([0, 0, 1.3]) * s)
    cx, cy = pel[0], pel[1] - 0.05
    z_top = J["chest"][2] + 2.6
    z_hem = H
    under = Dress((cx, cy, 0), 3.0 * s, 2.5 * s, waist[2] + 0.5, g - 0.15, flare=0.115, folds=(0.22, 14), hem_amp=0.15,
                  bead=0.24, seed=seed, back_bulge=0.3)
    over_raw = Dress((cx, cy, 0), 2.75, 2.2, z_top, g - 0.2, flare=0.115, folds=(0.3, 13),
                     hem_amp=0.22, bead=0.3, seed=seed + 1, back_bulge=0.4, yaw=8)
    olo, ohi = over_raw.bbox()

    def wedge(X, Y, Z):
        w = wedge_w(Z, waist[2], z_top, z_hem)
        return np.maximum(np.abs(X - cx - 0.05 * (z_top - Z)) - w / 2, Y - (cy + 0.4))

    over = Func(lambda X, Y, Z: np.maximum(over_raw(X, Y, Z), -wedge(X, Y, Z)), olo, ohi)
    # ---- right hand and bolt geometry
    rh = J[("hand", -1)]
    rax = _n(rh - J[("wrist", -1)])
    rpalm = _n(np.array([0.1, -0.35, -1.0]) - rax * (np.array([0.1, -0.35, -1.0]) @ rax))
    hand_r = open_hand_ops(rh, rax, rpalm, s=s, spread=1.3)
    lh = J[("hand", 1)]
    fb_l, fd_l = fist_ops(lh, WAND_DIR, (0.8, 0.25, 0.6), s=s * 0.95, rh=rh_(0.5))
    lo = np.array([-R_top - 0.3, -R_top - 0.3, H - 1.0])
    hi = np.array([R_top + 0.3, R_top + 0.3, J["crown"][2] + 6.0])
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    f.apply(under, "add", 0.6)
    f.apply(over, "add", 0.5)
    # ---- wind-swept hem of the outer coat: flattened folds pulled out toward +x and back
    d_full = z_top - (g - 0.2)
    for th_d, ext in ((40, 0.8), (70, 1.1), (100, 1.3), (130, 1.5), (160, 1.4), (190, 1.2), (220, 0.9)):
        th = math.radians(th_d + 8)
        r_h = float(over_raw.rc(th, d_full - 1.4))
        rad = np.array([math.sin(th), -math.cos(th), 0.0])
        c0 = np.array([cx, cy, 0]) + rad * (r_h + ext - 1.0) + np.array([0, 0, H + 0.5])
        f.add(Ellipsoid(c0, (2.0, 1.0, 1.0), _basis(np.array([0, 0, 1.0]), rad)), k=0.6)
    for th_d, ext in ((85, 1.4), (125, 1.5), (165, 1.3)):  # billowing lobes on the +x / back side
        th = math.radians(th_d + 8)
        r_h = float(over_raw.rc(th, d_full - 1.4))
        rad = np.array([math.sin(th), -math.cos(th), 0.0])
        c0 = np.array([cx, cy, 0]) + rad * (r_h + ext - 0.4) + np.array([0, 0, H + 0.8])
        f.add(Ellipsoid(c0, (1.6, 1.0, 0.8), _basis(np.array([0, 0, 1.0]), rad)), k=0.6)
    for th_d in np.sort(rng.uniform(55, 305, 7)):  # tubular fold ridges on the sides and back
        th = math.radians(th_d)
        dd = np.array([math.sin(th), -math.cos(th), 0.0])
        fz = np.linspace(waist[2] - 0.5, H + 0.8, 6)
        fpts = []
        for z in fz:
            q = f.surface_point(np.array([cx, cy, z]), dd, t_max=10.0)
            if q is not None:
                fpts.append(q + dd * 0.05)
        if len(fpts) > 2:
            rr_ = [rf(0.25) + 0.3 * j / (len(fpts) - 1) for j in range(len(fpts))]
            tube(f, fpts, rr_, k=0.4)
    # ---- soft shoes under the hem (no upturn)
    for sx, (x, y, yaw) in ((1, (2.5, -4.2, 20)), (-1, (-2.4, -1.5, -20))):
        fw = np.array([math.sin(math.radians(yaw)), -math.cos(math.radians(yaw)), 0.0])
        c0 = np.array([x, y, H + 0.55])
        f.add(Ellipsoid(c0, (0.85, 1.3, 0.6), _basis((0, 0, 1), fw)), k=0.3)
        tube(f, [c0 + fw * 0.8, c0 + fw * 1.7 + np.array([0, 0, 0.0]), c0 + fw * 2.2 + np.array([0, 0, -0.1])],
             [0.6, 0.45, rf(0.3)], k=0.2)
    # ---- billowing sleeves
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        cuff = wr + ax * 0.35
        drop = 3.0 if sx == -1 else 2.3
        f.add(Cone(sh + np.array([0, 0, 0.2]), el, 1.3 * s, 1.1 * s), k=0.5)
        f.add(Cone(el - ax * 0.4, cuff, 1.12 * s, 1.9 * s * 0.92), k=0.4)
        d0 = lerp(el, cuff, 0.25) + np.array([0, 0.2, -0.4])
        d1 = cuff + np.array([0, 0.6, -drop]) * 1.0 - ax * 0.4
        f.add(Cone(d0, d1, 0.8 * s, 1.05 * s), k=0.7)  # long drape, pushed back by the wind
        f.add(Cone(lerp(d0, d1, 0.5) + np.array([0, 0.2, 0]), d1 + np.array([0, 0.25, -0.2]), 0.8 * s, 0.95 * s), k=0.4)
        f.sub(Cone(cuff - ax * 0.7, cuff + ax * 2.0, config.fdm_pick(0.9, 0.75) * s, config.fdm_pick(1.2, 0.95) * s), k=0.35)
        f.add(Torus(cuff - ax * 0.15, ax, 1.9 * s * 0.88, rf(0.32 * s)), k=0.12)  # turned cuff
        f.add(Cone(wr - ax * 1.2, wr + ax * 0.6, 0.62 * s, 0.56 * s), k=0.15)
    cloth_noise(f, J, seed, amp=0.05, cell=1.4, keep_clear=[(J["head"], 3.0 * hs)])
    # ---- rolled edge along both front edges of the outer coat
    for sg in (-1, 1):
        pts = []
        for z in np.linspace(z_top - 0.8, H + 0.1, 16):
            w = float(wedge_w(np.array(z), waist[2], z_top, z_hem))
            x = cx + 0.05 * (z_top - z) + sg * (w / 2 + 0.1)
            q = f.surface_point(np.array([x, cy + 0.3, z]), (0, -1.0, 0), t_max=9.0)
            if q is not None:
                pts.append(q + np.array([0, 0.05, 0]))
        tube(f, pts, rf(0.28), k=0.12)
    # ---- standing collar, open in front, with rolled top edge
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    cb = J["neck"] + up_c * 0.0 + np.array([0, 0.35, 0]) - up_c * 0.9
    col_t = config.fdm_min(0.6, 1.0)
    collar, fw_c, sd_c = collar_shell(cb, up_c, _n(Rh @ np.array([0, -1.0, 0])), 2.4, 2.4, 2.9, col_t, 50)
    f.add(collar, k=0.2)
    for sg in (-1, 1):
        pass
    top_c = cb + up_c * 2.4
    arc = [top_c + (fw_c * math.cos(a) + sd_c * math.sin(a)) * 2.9 for a in np.radians(np.linspace(52, 308, 17))]
    tube(f, arc, rf(0.3), k=0.1)
    for sg in (-1, 1):  # rolled front edges of the collar
        a = math.radians(50 * sg)
        e0 = cb + (fw_c * math.cos(a) + sd_c * math.sin(a)) * 2.4
        tube(f, [e0, top_c + (fw_c * math.cos(a) + sd_c * math.sin(a)) * 2.9], rf(0.25), k=0.1)
    # ---- sash with knot and wind-blown tails
    belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=44, out=0.1)
    add_strap(f, belt, waist, 1.0, config.fdm_min(0.4, 1.0), k=0.14)
    kd = Rp @ _n((0.75, -1.0, 0))
    kq = f.surface_point(waist, kd, t_max=9.0)
    if kq is not None:
        f.add(Ellipsoid(kq + kd * 0.3, (0.7, 0.55, 0.6), _basis(kd, (0, 0, 1))), k=0.12)
        for ox, ln, lift in ((-0.25, 5.2, 0.9), (0.3, 4.2, 1.3)):
            pts = [kq + kd * 0.3]
            for dz in np.linspace(0.8, ln, 5):
                t = dz / ln
                o = waist - np.array([0, 0, dz]) + Rp @ np.array([0.7 + ox, 0, 0])
                dd = _n(kd + np.array([0.9 * t, 0, 0]))
                q2 = f.surface_point(o, dd, t_max=9.0)
                if q2 is not None:
                    pts.append(q2 + grad(f, q2) * 0.3 + np.array([lift * t ** 1.5, 0.5 * t, 0.0]))
            for a_, b_ in zip(pts[:-1], pts[1:]):
                M = _basis(b_ - a_, grad(f, b_) if f.sample(b_[None])[0] < 0.7 else np.array([0, -1.0, 0]))
                f.add(Box(lerp(a_, b_, 0.5), (0.5, config.fdm_min(0.38, 0.55), float(np.linalg.norm(b_ - a_)) / 2 + 0.15), 0.12, M), k=0.1)
            e = pts[-1]
            for t_ in (-0.3, 0.0, 0.3):
                f.add(Cone(e, e + np.array([t_ * 0.6 + 0.2, 0.1, -0.8]), rf(0.2), rf(0.18)), k=0.06)
    # ---- head, face
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face:
        f.apply(q, op, k)
    for op, q, k in hair:
        f.apply(q, op, k)
    # ---- hair: 11 broad flattened locks from the hairline over the crown, down the back and toward +x
    back = _n(Rh @ np.array([0, 1.0, 0]))
    chest_z = J["chest"][2]
    head_c = P(np.array([0, 0.2, 0.1]))
    thin_h = max(0.5, config.fdm_min(0.3, 0.6))
    locks = []
    for i, phi0 in enumerate(np.linspace(-1.05, 1.05, 11)):
        uf = _n(np.array([math.sin(phi0) * 0.9, -0.55, 0.85]))
        ub = _n(np.array([math.sin(phi0 * 0.6) * 0.95, 0.9, -0.2]))
        pts, nrm = [], []
        for tt in (0.0, 0.25, 0.5, 0.75):
            u = _n(uf * (1 - tt) + ub * tt)
            u = _n(u + np.array([0.12 * math.sin(2 * math.pi * tt) * (1 if i % 2 else -1), 0, 0]))
            q = f.surface_point(head_c, Rh @ u, t_max=6.0)
            if q is None:
                continue
            n_ = _n(q - head_c)
            pts.append(q + n_ * 0.12)
            nrm.append(n_)
        if len(pts) < 3:
            continue
        drift = float(rng.uniform(1.5, 2.5))
        z0 = pts[-1][2]
        z_end = chest_z + 0.8 + float(rng.uniform(0.0, 1.2))
        for j in (1, 2, 3):
            z = z0 + (z_end - z0) * j / 3
            ox = pts[-1][0] if j == 1 else ox
            ox = pts[3][0] if False else (pts[min(len(pts) - 1, 3)][0] + drift * j / 3 + 0.3 * math.sin(math.pi * j / 1.5) * (1 if i % 2 else -1))
            yy = J["head"][1] + (J["chest"][1] - J["head"][1]) * float(np.clip((31.5 - z) / 6.0, 0, 1))
            q = f.surface_point(np.array([ox, yy, z]), _n(np.array([0.25, 1.0, 0.0])), t_max=8.0)
            if q is None:
                continue
            n_ = grad(f, q)
            pts.append(q + n_ * 0.12)
            nrm.append(n_)
        w0, w1 = 0.75, 0.5
        npt = len(pts)
        for j in range(npt):
            tg = _n(pts[min(j + 1, npt - 1)] - pts[max(j - 1, 0)])
            u_ = j / max(npt - 1, 1)
            wj = max(w0 + (w1 - w0) * u_, rf(0.3))
            seg = float(np.linalg.norm(pts[min(j + 1, npt - 1)] - pts[max(j - 1, 0)])) / 2
            M = _basis(tg, nrm[j])
            f.add(Ellipsoid(pts[j], (wj, thin_h, seg * 0.85 + 0.3), M), k=0.35)
        locks.append((pts, nrm))
    if not config.FDM and GROOVES:
        for pts, nrm in locks:
            for sgn in (-1, 1):
                gp = []
                for q, n_, j in zip(pts, nrm, range(len(pts))):
                    tg = _n(pts[min(j + 1, len(pts) - 1)] - pts[max(j - 1, 0)])
                    sd_ = _n(np.cross(tg, n_))
                    gp.append(q + sd_ * 0.3 * sgn + n_ * (thin_h + 0.02))
                for a_, b_ in zip(gp[:-1], gp[1:]):
                    f.sub(Cone(a_, b_, 0.08), k=0.02)
    INFO["locks"] = len(locks)
    # ---- arcane ring on the hem with twelve raised runes and three wisps
    zr, Rr = H + 2.2, 5.7
    ctr = np.array([cx, cy, zr])
    rt = rh_(0.6)
    f.add(Torus(ctr, (0, 0, 1.0), Rr, rt), k=0.3)
    ang = [math.radians(a) for a in (40, 165, 285)]
    for a in ang:  # flame-like wisps from the ring down to the floor
        rad = np.array([math.sin(a), -math.cos(a), 0.0])
        tang = np.array([math.cos(a), math.sin(a), 0.0])
        w0 = ctr + rad * Rr
        pts = [w0, w0 + rad * 0.15 + tang * 0.35 + np.array([0, 0, -0.7]),
               w0 + rad * 0.55 - tang * 0.15 + np.array([0, 0, -1.5]),
               w0 + rad * 0.9 + tang * 0.2 + np.array([0, 0, -2.45])]
        tube(f, pts, [rh_(0.5), rh_(0.45), rh_(0.4), rf(0.35)], k=0.15)
    n_gl = 0
    upz = np.array([0, 0, 1.0])
    for i in range(12):
        a = math.radians(i * 30 + 15)
        rad = np.array([math.sin(a), -math.cos(a), 0.0])
        tang = np.array([math.cos(a), math.sin(a), 0.0])
        nn = _n(rad + upz)  # top-outer face, 45 degrees
        vv = _n(upz - rad)  # up the slope of the face
        c0 = ctr + rad * Rr + nn * rt
        nb = int(rng.integers(2, 4))
        wd_ = config.fdm_pick(0.5, 1.0)
        for b in range(nb):
            ang_b = math.radians(float(rng.choice([0, 45, 90, 135])))
            dirb = tang * math.cos(ang_b) + vv * math.sin(ang_b)
            off = (b - (nb - 1) / 2) * (0.5 if nb == 3 else 0.7)
            cb_ = c0 + vv * off * 0.7 + tang * float(rng.uniform(-0.1, 0.1)) + nn * -0.05
            L = float(rng.uniform(0.6, 1.0))
            M = np.stack([_n(np.cross(dirb, nn)), nn, dirb], 1)
            f.add(Box(cb_, (wd_ / 2, 0.25, L / 2), 0.05, M), k=0.03)
            n_gl += 1
    INFO["glyph_bars"] = n_gl
    # ---- sleeves done; hands, bolt, wand
    for op, q, k in hand_r:
        f.apply(q, op, k)
    for op, q, k in fb_l + fd_l:
        f.apply(q, op, k)
    # wand: handle with rings, groove, pommel; shaft with a rounded tip
    wd = WAND_DIR
    hr = rh_(0.5) * 1.1
    f.add(Cone(lh - wd * 1.3, lh + wd * 1.3, hr, hr), k=0.05)
    for z in (-1.3, -0.85, 0.85, 1.3):
        f.add(Torus(lh + wd * z, wd, hr + 0.15, max(rf(0.2), 0.3)), k=0.05)
    pom = lh - wd * (1.3 + 0.6)
    f.add(Ellipsoid(pom, (0.7, 0.7, 0.85), _basis(wd, (1, 0, 0))), k=0.12)
    tipc = lh + wd * (1.3 + 3.9)
    tube(f, [lh + wd * 1.2, lh + wd * 1.3 + wd * 2.0, tipc], [rh_(0.5), rh_(0.5) * 0.97, rh_(0.45)], k=0.05)
    f.add(Sphere(tipc, rh_(0.45)), k=0.05)
    if not config.FDM:
        u_ = _n(np.cross(wd, (0, 0, 1.0)))
        v_ = np.cross(wd, u_)
        for t in np.linspace(0, 1, 28):
            a = t * 2 * math.pi * 2.5
            f.sub(Sphere(lh + wd * (-0.8 + 1.6 * t) + (u_ * math.cos(a) + v_ * math.sin(a)) * hr, 0.12), k=0.03)
    # lightning: forward almost horizontally, then sharp zig-zags down to the strike point
    S = np.array([-6.2, -9.0, H - 0.15])
    p0 = rh + rpalm * 0.3
    d0 = _n(np.array([-0.1, -1.0, -0.15]))
    pa = p0 + d0 * 3.2
    pts = [p0, p0 + d0 * 1.6, pa]
    n_z = 14
    axis = _n(S - pa)
    la = _n(np.cross(axis, (0.0, 1.0, 0.0)))
    for i in range(1, n_z + 1):
        tq = i / n_z
        bp = pa + (S - pa) * tq
        if i == n_z:
            pts.append(S)
        else:
            pts.append(bp + la * (0.62 if i % 2 else -0.62))
    nm = len(pts)
    rr = [rh_(0.55 - 0.1 * i / (nm - 1)) for i in range(nm)]
    tube(f, pts, rr, k=0.02)
    for i0, side in ((5, 1), (9, 1), (12, 1)):  # three forks at about 50 degrees
        md = _n(pts[i0 + 1] - pts[i0])
        lat = _n(np.cross(md, (0.0, 1.0, 0.0)))
        out = _n(md * math.cos(math.radians(50)) + lat * side * math.sin(math.radians(50)))
        zz = _n(np.cross(out, (0.0, 1.0, 0.0)))
        fp = [pts[i0]]
        for j in range(3):
            dj = _n(out + zz * (0.7 if j % 2 else -0.7))
            fp.append(fp[-1] + dj * 1.0)
        tube(f, fp, [rf(0.4), rf(0.37), rf(0.34), rf(0.3)], k=0.02)
        f.add(Cone(fp[-1], fp[-1] + _n(fp[-1] - fp[-2]) * 0.6, rf(0.3), rf(0.15)), k=0.02)
    la2 = _n(np.cross(d0, (0.0, 0.0, 1.0)))
    lb2 = np.cross(d0, la2)
    for k_ in range(6):  # crackle sparks at the palm
        ph = k_ * 2 * math.pi / 6 + 0.4
        dr = _n(la2 * math.cos(ph) + lb2 * math.sin(ph) + d0 * 0.25)
        a0 = p0 + d0 * 0.4 + dr * 0.25
        f.add(Cone(a0, a0 + dr * 1.2, rf(0.35), rf(0.15)), k=0.03)
    # scorch burst at the strike point
    f.add(Torus(S + np.array([0, 0, 0.2]), (0, 0, 1.0), config.fdm_pick(0.9, 0.55), rf(0.15)), k=0.05)
    for k_ in range(5):
        ph = k_ * 2 * math.pi / 5 + 0.3
        dr = np.array([math.cos(ph), math.sin(ph), 0.0])
        ln = 1.2
        while np.hypot(*(S[:2] + dr[:2] * ln)) > R_top - config.fdm_pick(0.2, 0.75) and ln > 0.3:
            ln -= 0.1
        f.add(Cone(S + np.array([0, 0, 0.25]), S + dr * ln + np.array([0, 0, 0.15]), rf(0.3), rf(0.2)), k=0.05)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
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
# {"path": "dnd-minis/src/detailed/sorcerer.py",
#  "items": [
#   {"id": "detail:half_elf_sorcerer", "name": "Half-Elf Sorcerer", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.5, "preview": "dnd-minis/previews/detail/half_elf_sorcerer.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["coat", "lightning", "long hair", "magic effect", "pointed ears", "robe"],
#     "gear": ["arcane ring", "sash"],
#     "pose": ["casting"],
#     "race": ["half-elf"],
#     "role": ["sorcerer"],
#     "weapons": ["wand"]}}
#  ]}
# ///
