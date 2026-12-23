"""Shared outfit parts for the class kits, sized from the hero's joints, scale and girth."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, bare_foot_ops
from detailed.human import Inter, Plane, Union, add_strap, boot_ops, surface_ring
from detailed.tailor import shell_panel


# ------------------------------------------------------------------ feet
def footwear(hero, sx, kind="boots", top=0.42, cuff=True):
    """Class footwear for side sx, unless the race has its own feet (then nothing: RaceKit.feet).
    kind: boots | softboots | shoes | bare | sandals. Returns (body ops, detail ops)."""
    if hero.race.FEET:
        return [], []
    J, s = hero.J, hero.s
    if kind == "boots":
        return boot_ops(J, sx, cuff=cuff, top=top, ground=hero.g)
    if kind == "softboots":  # bandit-kit soft boots: tall, close-fitting, ankle creases
        from detailed.bandit_kit import boot_ops as soft_boot_ops
        return soft_boot_ops(J, sx, ground=hero.g, top=top, cuff=cuff)
    if kind == "shoes":
        return boot_ops(J, sx, cuff=False, top=0.14, ground=hero.g)
    an = J[("ankle", sx)]
    fw = J[("toe", sx)]
    fw = _n(np.array([fw[0], fw[1], 0.0]))
    body, det = bare_foot_ops(an, fw, hero.g, s=s * hero.body.get("foot_mul", 1.0))
    det = list(det)
    if kind == "sandals":
        side = np.cross(fw, (0, 0, 1.0))
        g = hero.g
        det.append(("add", Ellipsoid(np.array([an[0], an[1], g + 0.16 * s]) + fw * 1.1 * s,
                                     np.array([1.15, 2.6, 0.2]) * s, _basis((0, 0, 1), fw)), 0.05))  # sole
        for t in (0.35, 1.25):  # straps over the instep and the toes
            c = np.array([an[0], an[1], g + 0.55 * s]) + fw * t * s
            det.append(("add", Torus(c, fw, 0.85 * s, config.r_feature(0.17)), 0.04))
        det.append(("add", Torus(an + np.array([0, 0, 0.25 * s]), (0, 0, 1.0), 0.86 * s, config.r_feature(0.17)), 0.04))
    return body, det


# ------------------------------------------------------------------ torso garments
def surcoat(f, hero, zt, emblem="cross", t=None):
    """Sleeveless surcoat grown over the torso from the waist to the neck (feathered armholes) and a
    raised emblem on the chest: 'cross', 'sun', 'chevron' or None."""
    J, s = hero.J, hero.s
    arms = [(J[("sh", sx)], J[("elbow", sx)]) for sx in (-1, 1)]
    nk = J["neck"]
    bulk = hero.body["bulk"]
    hc = J["head"]

    def region(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        hd = np.sqrt((X - hc[0]) ** 2 + (Y - hc[1]) ** 2 + (Z - hc[2]) ** 2)  # never over the head (low, wide heads)
        return np.maximum(np.maximum((zt + 0.4 * s) - Z, 1.35 * s - np.sqrt((X - nk[0]) ** 2 + (Y - nk[1]) ** 2)), 2.3 * hero.hs - hd)

    def taper(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        w = np.ones(X.shape)
        for c, e in arms:
            ab = e - c
            tt = np.clip(((X - c[0]) * ab[0] + (Y - c[1]) * ab[1] + (Z - c[2]) * ab[2]) / float(ab @ ab), -0.3, 1.0)
            dd = np.sqrt((X - c[0] - ab[0] * tt) ** 2 + (Y - c[1] - ab[1] * tt) ** 2 + (Z - c[2] - ab[2] * tt) ** 2)
            w = np.minimum(w, np.clip((dd - 1.85 * s * bulk) / 0.8, 0.0, 1.0))
        return w
    pel = J["pelvis"]
    R = 7.0 * s * hero.girth
    slo = np.array([pel[0] - R, pel[1] - R, zt - 0.5])
    shi = np.array([pel[0] + R, pel[1] + R, nk[2] + 1.0])
    shell_panel(f, t or config.fdm_pick(0.55, 0.65), region, slo, shi, k=0.06, taper=taper)
    if emblem:
        chest_emblem(f, hero, emblem)


def chest_emblem(f, hero, kind="cross", z=-0.6, size=1.0):
    """Raised emblem on the chest front, in the chest frame."""
    s = hero.s
    cc = hero.Pc((0, 0, z))
    ux, uz, fwd = hero.side_c, hero.up_c, hero.fwd_c
    sz = size * s

    def d(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X - cc[0], Y - cc[1], Z - cc[2]], -1)
        x, zz = q @ ux / sz, q @ uz / sz
        front = -(q @ fwd)
        if kind == "cross":
            dist = np.minimum(np.abs(x) - 0.42, np.abs(zz - 0.75) - 0.4)
            dist = np.maximum(np.maximum(dist, zz - 2.6), -2.9 - zz)
            dist = np.maximum(dist, np.abs(x) - 2.3)
        elif kind == "sun":
            r = np.hypot(x, zz)
            th = np.arctan2(zz, x)
            ray = np.maximum(r - (1.35 + 0.65 * np.maximum(np.cos(8 * th), 0) ** 4), 1.15 - r)  # eight rays
            dist = np.minimum(r - 0.9, ray)  # disc and rays
        elif kind == "chevron":
            dist = np.abs(zz + np.abs(x) * 0.8 - 0.3) - 0.38
            dist = np.maximum(dist, np.abs(x) - 2.2)
        else:  # diamond
            dist = np.abs(x) + np.abs(zz) - 1.4
        return np.maximum(dist * sz, front)
    shell_panel(f, config.fdm_pick(0.18, 0.45), d, cc - 5.0 * s, cc + 5.0 * s, k=0.03)


def belt_points(f, hero, dz=1.55, tilt=0.12, n=44):
    J, s = hero.J, hero.s
    pel = J["pelvis"]
    wc = np.array([pel[0], pel[1], pel[2] + dz * s])
    pts = surface_ring(f, wc, hero.Rp @ np.array([0, tilt, 1.0]), hero.Rp @ np.array([0, -1.0, 0]), 0.4, n=n,
                       out=0.1, t_max=8.0 * s * hero.girth + 2.0)
    # drop hits on an arm hanging against the hip: keep the ring on the torso
    r_max = 4.3 * s * hero.girth
    pts = [q for q in pts if np.hypot(q[0] - wc[0], q[1] - wc[1]) < r_max]
    return wc, pts


def side_point(f, hero, pts, d_local):
    return max(pts, key=lambda q: q @ _n(hero.Rp @ np.asarray(d_local, float)))


def on_surface_frame(f, q):
    nq = grad(f, q)
    uu = _n(np.cross((0, 0, 1.0), nq))
    return nq, np.stack([uu, np.cross(nq, uu), nq], 1)


def buckle(f, q, s=1.0):
    nq, M = on_surface_frame(f, q)
    f.add(Box(q + nq * 0.22, (0.6 * s, 0.55 * s, config.fdm_min(0.2, 0.5)), 0.12, M), k=0.05)
    f.sub(Box(q + nq * 0.44, (0.36 * s, 0.3 * s, 0.2), 0.06, M), k=0.03)


def pouch(f, q, s=1.0, drop=0.9):
    nq, M = on_surface_frame(f, q)
    rf = config.r_feature
    pc = q + nq * 0.65 * s - np.array([0, 0, drop * s])
    f.add(Box(pc, (0.85 * s, 0.95 * s, 0.5 * s), 0.35 * s, M), k=0.12)
    f.add(Box(pc + nq * 0.42 * s + np.array([0, 0, 0.45 * s]), (0.88 * s, 0.55 * s, config.fdm_min(0.14, 0.5)), 0.18, M), k=0.05)
    f.add(Sphere(pc + nq * 0.62 * s + np.array([0, 0, 0.05]), rf(0.2)), k=0.03)
    return pc


def hang_scabbard(f, hero, q, length=9.0, d_local=(0.15, 0.55, -1.0)):
    s = hero.s
    rf = config.r_feature
    nq = grad(f, q)
    dd = _n(hero.Rp @ np.asarray(d_local, float))
    top = q + nq * 0.65 * s
    bot = top + dd * length * s
    if bot[2] < hero.H + 2.0:
        bot = top + dd * ((top[2] - hero.H - 2.0) / -dd[2])
    tube(f, [top, lerp(top, bot, 0.5), bot], [0.62, 0.56, 0.48], k=0.06)
    f.add(Cone(top - dd * 0.15, top + dd * 0.85, 0.72, 0.68), k=0.04)  # locket
    f.add(Cone(bot - dd * 0.9, bot + dd * 0.1, 0.56, 0.4), k=0.04)  # chape
    f.add(Sphere(bot + dd * 0.15, 0.42), k=0.04)
    tube(f, [q + nq * 0.2, top + dd * 0.4], rf(0.28), k=0.06)  # hanger


def sword_belt(f, hero, scabbard=True, pouch_on=True, width=0.72):
    """Belt round the waist with a front buckle, a pouch on the right hip and (optionally) an empty
    scabbard hanging on the left."""
    s = hero.s
    wc, pts = belt_points(f, hero)
    add_strap(f, pts, wc, config.fdm_min(width * s, 1.3), config.fdm_min(0.42, 1.0), k=0.1)
    if not pts:
        return None
    front = min(pts, key=lambda q: q @ (hero.Rp @ np.array([0, 1.0, 0])))
    buckle(f, front, s)
    if pouch_on:
        pouch(f, side_point(f, hero, pts, (-1.0, 0.5, 0)), s)
    if scabbard:
        hang_scabbard(f, hero, side_point(f, hero, pts, (1.0, 0.1, 0)))
    return pts


# ------------------------------------------------------------------ cloak
def cloak_yoke(f, hero, cloak, z_sh, collar=True, folds=True, hem=True):
    """Apply a hanging cloak (a `Skirt`), with a yoke draping over the shoulders up to the neck, a rolled
    collar that thins out under the shoulders, folds fanning from it and a heavy hem."""
    J, s, gi = hero.J, hero.s, hero.girth
    up_c, fwd_c = hero.up_c, hero.fwd_c
    pel = J["pelvis"]
    f.apply(cloak, "add", 0.3)
    yc = np.array([pel[0] - 0.2 * s, pel[1] + 1.2 * s, z_sh - 1.0 * s])
    nk = J["neck"]
    yoke = Union([Ellipsoid(yc, np.array([4.0 * s * gi + 0.8, 2.9 * s * gi + 0.8, 1.9 * s]), _basis((0, 0, 1.0), (0, -1.0, 0))),
                  Ellipsoid(nk - up_c * 0.9 * s - fwd_c * 0.25 * s, np.array([3.3 * gi, 2.75 * gi, 2.2]) * s, hero.Rc)], k=1.2 * s)
    behind = Plane(nk + fwd_c * 0.35 * s, fwd_c)
    f.add(Inter(Inter(yoke, behind, 0.4), Plane(np.array([0, 0, z_sh - 1.3 * s]), (0, 0, -1.0)), 0.3), k=1.1)
    if collar:
        col = []
        for a in np.linspace(-1.5, 1.5, 13):
            d = _n(np.cos(a) * -fwd_c + np.sin(a) * hero.side_c)
            q = f.surface_point(nk + up_c * (0.35 * s - 0.3 * abs(a)), d, t_max=6.0 * s)
            if q is not None:
                col.append(q)
        cr = config.fdm_pick(0.48, 0.6) * s
        for i, (a_, b_) in enumerate(zip(col[:-1], col[1:])):
            if np.linalg.norm(b_ - a_) < 2.0:
                ra = cr * min(1.0, 0.45 + 0.55 * min(i, len(col) - 1 - i) / 2.0)
                rb = cr * min(1.0, 0.45 + 0.55 * min(i + 1, len(col) - 2 - i) / 2.0)
                f.add(Cone(a_, b_, ra, rb), k=0.3)
    if folds and not config.FDM:
        for a in np.linspace(-1.5, 1.5, 7):
            d = _n(np.cos(a) * -fwd_c + np.sin(a) * hero.side_c)
            pts = [f.surface_point(nk - up_c * (0.6 + 0.8 * j) * s + d * (0.4 * j) * s, d - up_c * 0.2, t_max=7.0 * s) for j in range(4)]
            pts = [q for q in pts if q is not None]
            if len(pts) > 2:
                tube(f, pts, [0.12, 0.2, 0.24, 0.24][:len(pts)], k=0.15, op="sub")
    if hem:
        yaw = cloak.yaw
        out = []
        for a in np.radians(np.arange(-180, 181, 10)):
            if abs(a - yaw) < cloak.o1 + 0.03 and abs(a) < math.pi - 0.2:
                continue
            d = np.array([math.sin(a), -math.cos(a), 0.0])
            q = f.surface_point(np.array([pel[0] - 0.2 * s, pel[1] + 1.1 * s, cloak.zb + 0.35 + 0.3 * math.sin(6 * (a - yaw) + 1.3)]),
                                d, t_max=10.0 * s * gi)
            if q is not None:
                out.append(q)
        for a_, b_ in zip(out[:-1], out[1:]):
            if np.linalg.norm(b_ - a_) < 2.5:
                f.add(Cone(a_, b_, config.fdm_pick(0.55, 0.8)), k=0.25)


def keep_on_base(hero, c, radius, margin=0.35):
    """Shift a held disc-like item (shield) of the given radius inward so it stays over the base."""
    c = np.array(c, float)
    r = float(np.hypot(c[0], c[1]))
    over = r + radius - (hero.R_top - margin)
    if over > 0 and r > 1e-6:
        c[:2] -= c[:2] / r * over
    return c


# ------------------------------------------------------------------ plate pieces
def pauldrons(f, hero, lames=4, cap_r=(2.1, 2.15, 1.12)):
    """A domed cap cut square at its lower edge and overlapping riveted lames over the top and outside of
    each upper arm."""
    J, s = hero.J, hero.s
    b = hero.body["bulk"]
    rf = config.r_feature
    pt = config.fdm_pick(0.02, 0.06)
    up_c, fwd_c = hero.up_c, hero.fwd_c
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        out = _n(hero.Rc @ np.array([sx * 1.0, 0, 0.45]))
        outp = _n(out - ax * (out @ ax))
        dc = sh + out * 0.3 * s + up_c * 0.25 * s
        cap = Ellipsoid(dc, np.array(cap_r) * s * b, _basis(out, fwd_c))
        f.add(Inter(cap, Plane(sh + ax * 1.05 * s, ax), 0.05), k=0.12)
        if not config.FDM:
            rim = []
            for a_ in np.linspace(-1.35, 1.35, 11):
                d = _n(outp * math.cos(a_) + np.cross(ax, outp) * math.sin(a_))
                q = f.surface_point(sh + ax * 0.92 * s, d, t_max=4.0 * b)
                if q is not None:
                    rim.append(q)
            rim = [q for q in rim if abs((q - sh) @ ax - 0.92 * s) < 0.5]
            for q0, q1 in zip(rim[:-1], rim[1:]):
                if np.linalg.norm(q1 - q0) < 1.2:
                    f.add(Cone(q0, q1, 0.13), k=0.04)
        for k_ in range(lames):
            t0 = (0.95 + 0.56 * k_) * s
            c0, c1 = sh + ax * t0 + outp * 0.12 * s, sh + ax * (t0 + 0.72 * s) + outp * 0.12 * s
            r0, r1 = (1.5 - 0.09 * k_) * s * b, (1.7 - 0.09 * k_) * s * b
            f.add(Inter(Cone(c0, c1, r0, r1), Plane(sh - outp * 0.55 * s, -outp), 0.04), k=pt)
            for a_ in (-1.15, 1.15):
                d = _n(outp * math.cos(a_) + np.cross(ax, outp) * math.sin(a_))
                q = f.surface_point(lerp(c0, c1, 0.5), d, t_max=3.0 * b)
                if q is not None:
                    f.add(Sphere(q, rf(0.12)), k=0.02)


def poleyns(f, hero):
    """Knee cops with a rolled rim and a side wing."""
    J, s = hero.J, hero.s
    b = hero.body["bulk"]
    rf = config.r_feature
    for sx in (-1, 1):
        kn = J[("knee", sx)]
        kfw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        f.add(Ellipsoid(kn + kfw * 0.62 * s * b, np.array([1.15, 0.65, 1.15]) * s * b, _basis(kfw, (0, 0, 1.0))[:, [0, 2, 1]]), k=0.15)
        f.add(Torus(kn + kfw * 0.75 * s * b, kfw, 0.95 * s * b, rf(0.16)), k=0.04)
        side_k = np.cross(kfw, (0, 0, 1.0))
        f.add(Ellipsoid(kn + kfw * 0.2 * s - side_k * sx * 0.85 * s * b, np.array([0.45, 0.8, 0.8]) * s * b), k=0.2)


def gauntlet_lames(f, hero, hands):
    """Three lames over the back of each gripping hand. hands: [(centre, back dir, side)]."""
    J, s = hero.J, hero.s
    for hand, bk, sx in hands:
        bkn = _n(np.asarray(bk, float))
        ax2 = _n(J[("wrist", sx)] - hand)
        for j in range(3):  # each lame laid on the surface found under it (no lame left hanging off the hand)
            q = f.surface_point(hand + ax2 * (0.35 + 0.42 * j) * s - bkn * 0.3, bkn, t_max=3.0)
            if q is None:
                continue
            f.add(Ellipsoid(q + bkn * 0.05, np.array([0.75, 0.3, 0.3]) * s, _basis(bkn, ax2)[:, [0, 2, 1]]), k=0.06)
