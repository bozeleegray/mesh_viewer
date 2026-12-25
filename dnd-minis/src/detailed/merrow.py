"""Merrow, Large, 50 mm base: a brutish sea-ogre heaved up out of the surf on a twisting surge of water, its
heavy scaled fish tail arching behind through a swell, a barbed harpoon raised behind the right shoulder to
throw, the left hand clawing forward, its fanged, finned head roaring.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`) scaled to Large, with one
sagging ogre gut over a lower roll, love handles and a smooth taper into the tail; webbed clawed hands
(`ghoul._hand`, scaled); a mottled, pitted hide. Tail: a tapering tube along a curve with overlapping scales
as a surface displacement (`_scales`, resin), one long rayed and scalloped dorsal fin, and a fluke of two
broad rayed lobes. Head: a heavy brow, a wide gaping maw with rows of fangs and jutting tusks, lidless
bulging fish eyes, rayed fin ears and crest fin, gill slits, barnacles on the shoulders. Harpoon: a long haft
with a binding and a barbed iron head, a rope coil trailing; kelp ribbons hang from the haft and forearm.

Base (rocky): a water sheet with breaking crests rolling outward (swells, curling lips, foam bands and
streaks), a surge column with flow lines, foam collars and spray, a swell under the tail, reef rocks with
barnacles and a starfish.

Engraved HP 45 (SRD 5.1 Merrow).

Conventions: millimetres, Z up, the merrow faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, fist_ops, head_ops, solve_pose, torso_ops
from detailed.membrane import membrane_ops, polyline

META = {"name": "Merrow", "diam": 50.0, "size": "L", "height": 50.0, "color": (80, 120, 110)}
TAGS = {"category": "monster", "race": "merrow", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["harpoon", "claws", "bite"], "gear": ["harpoon", "rope"], "armor": "none",
        "features": ["fish tail", "tusks", "fins", "barnacles", "gills", "webbed claws", "seaweed"],
        "pose": "surging from the surf, harpoon raised to throw"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _ss(x):
    x = np.clip(x, 0.0, 1.0)
    return x * x * (3.0 - 2.0 * x)


def _frame(x, up=(0.0, 0.0, 1.0)):
    """Rotation with local X along x and local Z as near `up` as possible."""
    x = _n(x)
    y = _n(np.cross(np.asarray(up, float), x))
    return np.stack([x, y, np.cross(x, y)], 1)


def _scales(f, pts, rads, amp, L0, ncol=16, sl=1.15):
    """Overlapping fish scales as a displacement of the surface band round the tail polyline: rows of
    `ncol` scales round the tail, alternate rows offset by half a scale, each scale rising from its
    overlapped root to a curved free edge facing the tip, then dropping to the next row."""
    pts = np.asarray(pts, float)
    idx = np.nonzero(np.abs(f.d) < 0.7)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    seg = np.diff(pts, axis=0)
    ln = np.linalg.norm(seg, axis=1)
    cum = np.r_[0.0, np.cumsum(ln)]
    best = np.full(len(P), np.inf)
    L = np.zeros(len(P))
    si = np.zeros(len(P), int)
    rad = np.zeros_like(P)
    for i in range(len(seg)):
        t = np.clip(((P - pts[i]) @ seg[i]) / (ln[i] ** 2), 0.0, 1.0)
        v = P - (pts[i] + t[:, None] * seg[i])
        d = np.linalg.norm(v, axis=1)
        m = d < best
        best[m], L[m], si[m], rad[m] = d[m], cum[i] + t[m] * ln[i], i, v[m]
    rr = np.interp(L, cum, rads)
    w = _ss((rr + 0.45 - best) / 0.35) * _ss((L - L0) / 1.5) * _ss((cum[-1] - 1.0 - L) / 1.0)
    T = seg[si] / ln[si][:, None]
    S = np.cross(T, np.array([0.0, 0.0, 1.0]))
    S /= np.maximum(np.linalg.norm(S, axis=1), 1e-9)[:, None]
    U = np.cross(S, T)
    th = np.arctan2(np.einsum("ij,ij->i", rad, U), np.einsum("ij,ij->i", rad, S))
    a = L / sl
    row = np.floor(a)
    b = th / (2 * math.pi) * ncol + 0.5 * row
    fb = b - np.floor(b) - 0.5
    saw = a + 1.1 * fb * fb
    saw = saw - np.floor(saw)
    f.d[idx] = (f.d[idx] + w * amp * (0.45 - saw ** 1.3)).astype(np.float32)


def _rays(f, root_pts, tip_pts, r0, r1, k=0.1):
    """Fin rays: ribs from root points to tip points, standing proud of a fin membrane."""
    for a, b in zip(root_pts, tip_pts):
        f.add(Cone(a, b, r0, r1), k=k)


def build(seed=4545):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    T = config.fdm_pick(0.9, 1.0)
    rray = config.fdm_pick(0.6, 0.7)
    pose = {"scale": 1.7, "pelvis": (0.0, 1.0, Z(9.5)), "pelvis_rot": (12, 0, 10), "chest_rot": (14, 0, 12),
            "head_rot": (-14, 0, -12), "span_mul": 1.15, "head_scale": 1.0,
            "ankle": {-1: (-2.0, 3.0, Z(2.0)), 1: (2.0, 3.0, Z(2.0))},
            "hand": {-1: (-9.0, 5.5, Z(28.0)), 1: (8.0, -11.0, Z(17.5))},
            "elbow_pole": {-1: (-0.9, 0.5, -0.5), 1: (0.8, 0.2, -0.8)}}
    J = solve_pose(pose)
    s = J["s"]
    Rp = J["Rp"]
    ops = torso_ops(J, belly=0.4, chest_mul=1.2)
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    # ---- an ogre's gut: one heavy belly sagging over a lower roll, love handles, a smooth hip-to-tail taper
    ops += [("add", Ellipsoid(Pp((0, -1.25, 2.35)), np.array([3.15, 2.55, 2.55]) * s, Rp), 2.0),
            ("add", Ellipsoid(Pp((0, -1.75, 1.05)), np.array([2.75, 2.0, 1.35]) * s, Rp @ rot_matrix(-10, 0, 0)), 0.7),
            ("add", Ellipsoid(Pp((0, 0.3, -1.4)), np.array([2.55, 2.2, 2.3]) * s, Rp), 2.2)]
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(Pp((sx * 2.55, 0.35, 1.5)), np.array([1.1, 1.7, 1.05]) * s, Rp @ rot_matrix(0, sx * 12, 0)), 1.0))
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.15)
    # ---- the fish tail: from the hips down into the water and curling round behind to a raised fluke
    tc = [Pp((0, 0.2, -0.6)), np.array([1.0, 4.0, Z(2.6)]), np.array([10.0, 12.0, Z(1.6)]), np.array([14.0, 4.0, Z(9.0)])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 34)]
    trad = [3.4 * s * 0.55 * (1 - t) + 0.9 * t for t in np.linspace(0, 1, 34)]
    for i in range(33):
        ops.append(("add", Cone(tpts[i], tpts[i + 1], trad[i], trad[i + 1]), 0.4 if i else 1.4))
    # ---- harpoon raised to throw: the right fist high behind the shoulder, the point aimed forward and up
    hR = J[("hand", -1)]
    hax = _n(np.array([0.1, -0.85, 0.45]))
    hb_, ht_ = hR - hax * 8.0, hR + hax * 12.0
    rh = config.r_haft(0.6)
    ops.append(("add", Cone(hb_, ht_, rh, rh * 0.95), 0.0))
    fb, fd = fist_ops(hR, hax, _n(np.array([-0.8, 0.3, 0.5])), s=1.7, rh=rh)
    ops += fb
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.25)
    ops += hb
    det = list(hd) + list(fd)
    hops = OpList()
    wl = J[("wrist", 1)]
    _hand(hops, wl, _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, -0.2, -1.0]), s=s * 1.2, spread=26.0, curl=34.0, talon=1.0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(46.0)), h)
    f.apply_ops(ops)
    # ---- skin: a mottled, pitted hide; scales down the tail (resin), replacing the rings
    idx = np.nonzero(np.abs(f.d) < 0.6)
    Pq = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nk, nk2 = Noise3(1.4, seed), Noise3(0.45, seed + 1)
    f.d[idx] = (f.d[idx] + 0.07 * nk(Pq[:, 0], Pq[:, 1], Pq[:, 2])
                + config.fdm_pick(0.035, 0.0) * nk2(Pq[:, 0], Pq[:, 1], Pq[:, 2])).astype(np.float32)
    _scales(f, tpts, trad, config.fdm_pick(0.16, 0.22), L0=3.5, ncol=16, sl=config.fdm_pick(1.15, 1.6))
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- head: heavy brow, a wide fanged maw, lidless bulging fish eyes, fin ears, crest fin, gills
    f.add(E((0, -1.95, 0.5), (1.5, 0.45, 0.4)), k=0.3)
    f.add(E((0, -1.55, -1.65), (1.45, 1.0, 0.75)), k=0.5)  # jowls widening the jaw
    f.sub(E((0, -2.15, -1.4), (1.3, 0.55, 0.42)), k=0.12)  # the gaping maw
    f.sub(E((0, -1.65, -1.4), (0.95, 0.6, 0.34)), k=0.15)  # its throat
    for sx in (-1, 1):
        ec = P((sx * 0.78, -1.72, 0.0))
        out = _n(Rh @ np.array([sx * 0.75, -0.65, 0.05]))
        f.sub(Sphere(ec, 0.48 * hs), k=0.12)  # socket
        f.add(Sphere(ec + out * 0.12 * hs, 0.4 * hs), k=0.06)  # bulging eyeball, set to the side
        if not config.FDM:
            f.add(Torus(ec + out * 0.42 * hs, out, 0.2 * hs, 0.06 * hs), k=0.03)  # iris rim
            f.sub(Sphere(ec + out * 0.56 * hs, 0.11 * hs), k=0.03)  # pupil
        f.add(Cone(P((sx * 0.8, -2.05, -1.8)), P((sx * 1.0, -2.35, -0.75)), rf(0.28 * hs), _tip(0.14)), k=0.05)  # tusks
    for j in range(7):  # rows of fangs round the maw
        x = -1.0 + j / 3.0
        y = -2.4 + 0.25 * x * x
        f.add(Cone(P((x, y, -1.02)), P((x * 0.96, y - 0.03, -1.38)), rf(0.12 * hs), _tip(0.06)), k=0.03)
        if abs(x) < 0.95:
            f.add(Cone(P((x * 0.92, y + 0.1, -1.8)), P((x * 0.9, y + 0.07, -1.5)), rf(0.11 * hs), _tip(0.06)), k=0.03)
    for sx in (-1, 1):
        a0, a1, b0 = P((sx * 1.8, 0.0, 0.3)), P((sx * 3.2, 1.2, 1.2)), P((sx * 1.8, 0.6, -0.8))
        A = polyline([a0, P((sx * 2.4, 0.4, 1.0)), a1])
        B = polyline([b0, P((sx * 2.6, 1.2, -0.6)), a1])
        f.apply_ops(membrane_ops(A, B, T, nu=5, nv=2, closed=True, hint=(sx, 0, 0)))  # fin ears
        _rays(f, [a0 + (b0 - a0) * t for t in (0.15, 0.5, 0.85)], [A(0.85), A(0.97) * 0.5 + B(0.97) * 0.5, B(0.8)], rf(rray), rf(0.45))
        for j in range(3):  # gill slits
            f.sub(Cone(J["neck"] + Rh @ (np.array([sx * 1.15, -0.6 + 0.35 * j, 0.4]) * s), J["neck"] + Rh @ (np.array([sx * 1.2, -0.3 + 0.35 * j, -0.4]) * s), 0.12), k=0.04)
    A = polyline([P((0, -1.4, 1.9)), P((0, 0.0, 2.6)), P((0, 1.6, 2.2))])
    B = polyline([P((0, -1.2, 3.0)), P((0, 0.3, 3.8)), P((0, 1.6, 2.2))])
    f.apply_ops(membrane_ops(A, B, T, nu=6, nv=2, closed=True, hint=(1, 0, 0)))  # crest fin
    _rays(f, [A(u) for u in (0.1, 0.3, 0.5, 0.7)], [B(u) for u in (0.15, 0.35, 0.55, 0.75)], rf(rray), rf(0.45))
    # ---- barnacles on the shoulders
    for sx in (-1, 1):
        for _ in range(6):
            d = _n(np.array([sx * 0.6, rng.uniform(-0.3, 0.6), 1.0]) + rng.normal(size=3) * 0.2)
            tp = f.surface_point(J[("sh", sx)], d, t_max=6.0)
            if tp is not None:
                f.add(Cone(tp - d * 0.2, tp + d * 0.5, rf(0.45), rf(0.32)), k=0.1)
                f.sub(Sphere(tp + d * 0.6, rf(0.2)), k=0.03)
    # ---- one long rayed dorsal fin down the tail, scalloped between the rays
    ia, ib = 8, 25
    ups, tops = [], []
    for i in range(ia, ib + 1):
        tg = _n(tpts[min(i + 1, 33)] - tpts[i - 1])
        sd = _n(np.cross(tg, (0, 0, 1)))
        up = _n(np.cross(sd, tg))
        hfin = 2.4 * math.sin(math.pi * (i - ia) / (ib - ia)) ** 0.7 + 0.2
        ups.append(tpts[i] + up * trad[i] * 0.8)
        tops.append(tpts[i] + up * (trad[i] + hfin) + tg * 0.6)
    A, B = polyline(ups), polyline(tops)
    f.apply_ops(membrane_ops(A, B, T, nu=18, nv=2, scallop=0.0, hint=(0, 0, 1)))
    for j in range(1, len(ups) - 1, 2):
        f.add(Cone(ups[j], tops[j] + (tops[j] - ups[j]) * 0.08, rf(rray), rf(0.45)), k=0.1)
        if j + 1 < len(ups) - 1:  # scallop between the rays
            f.sub(Sphere(tops[j + 1] + (tops[j + 1] - ups[j + 1]) * 0.22, 0.6), k=0.1)
    # ---- the fluke: two broad rayed lobes forked round a notch
    end = tpts[-1]
    te = _n(tpts[-1] - tpts[-3])
    sd = _n(np.cross(te, (0, 0, 1)))
    notch = end + te * 1.5 + np.array([0, 0, 0.2])
    for sg in (-1, 1):
        tip = end + te * 3.0 + sd * sg * 3.9 + np.array([0, 0, 1.8])
        A = polyline([end, end + te * 0.9 + sd * sg * 2.0 + np.array([0, 0, 0.7]), tip])
        B = polyline([notch, notch + (tip - notch) * 0.5 + te * 0.35, tip])
        f.apply_ops(membrane_ops(A, B, T, nu=5, nv=3, hint=(0, 0, 1)))
        _rays(f, [end] * 4, [end + (q - end) * 0.9 for q in (B(0.05), B(0.35), B(0.65), A(0.9))], rf(rray), rf(0.45))
    # ---- harpoon head: binding, barbed iron point; rope coil trailing from the butt
    for j in range(5):
        f.add(Torus(ht_ - hax * (0.4 + 0.35 * j), hax, rh + 0.08, rf(0.2)), k=0.03)
    f.add(Cone(ht_, ht_ + hax * 3.4, rh * 1.6, _tip(0.18)), k=0.1)
    hsd = _n(np.cross(hax, (0, 0, 1)))
    for sg in (-1, 1):
        f.add(Cone(ht_ + hax * 1.6, ht_ + hax * 0.2 + hsd * sg * 1.3, rf(0.4), _tip(0.16)), k=0.06)
    prev = hb_
    for j in range(14):  # rope hanging from the butt in a loose coil
        a = 2 * math.pi * j / 10
        q = hb_ + np.array([1.0 * math.cos(a) - 1.0, 1.0 * math.sin(a), -0.45 * j])
        f.add(Cone(prev, q, rf(0.42), rf(0.42)), k=0.15)
        prev = q
    # ---- kelp hanging from the haft and the reaching forearm, swaying, with flat blades
    hangs = [hR + hax * 4.0, hR - hax * 3.0]
    el, wr = J[("elbow", 1)], J[("wrist", 1)]
    for t in (0.45,):
        q0 = el + (wr - el) * t
        sp = f.surface_point(q0, (0, 0.2, -1.0), t_max=4.0)
        hangs.append(sp if sp is not None else q0)
    for n_, q in enumerate(hangs):  # each a flat ribbon twisting as it hangs, the tip fraying to a point
        ph = rng.uniform(0, 2 * math.pi)
        prev = q
        nseg = 6 if n_ < 2 else 4
        for j in range(nseg):
            nxt = prev + np.array([0.45 * math.sin(ph + j * 1.1), 0.35 * math.cos(ph + j * 0.9), -0.9])
            side = np.array([math.cos(ph + 0.7 * j), math.sin(ph + 0.7 * j), 0.0])
            w1 = 0.45 if j == nseg - 1 else 0.85
            f.add(FlatCone(prev, nxt, 0.85, w1, T, side=side, rr=0.3), k=0.15)
            prev = nxt
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)  # under the crest fin
    m_fig = f.to_manifold()
    # ---- the reef: a water sheet, breaking surf rolling out from the merrow with curling, foaming crests
    # and flung spray, foam collars where the body and tail cut the water, rocks with barnacles, a starfish
    gops = [("add", Ellipsoid((0.6, 2.5, Z(0.0)), (11.0, 10.0, 0.7)), 0.0)]
    c0 = np.array([0.6, 2.0])
    for j, (r, t0, span, hc0) in enumerate(((8.5, 0.5, 4.2, 2.5), (13.0, 1.4, 3.8, 2.1), (17.5, 2.3, 3.3, 1.7))):
        N = int(r * span / 0.75)
        L1s, L2s = [], []
        for kk in range(N):
            t = t0 + span * kk / (N - 1)
            p = np.r_[c0 + np.array([r * math.cos(t), 0.85 * r * math.sin(t)]), Z(0.0)]
            nrm = _n(np.array([math.cos(t), 0.85 * math.sin(t), 0.0]))
            tg = np.cross((0, 0, 1), nrm)
            fade = math.sin(math.pi * kk / (N - 1)) ** 0.6
            hc = (hc0 + 0.3 * math.sin(3 * t + j)) * fade + 0.25
            Rw = np.stack([tg, nrm, np.array([0, 0, 1.0])], 1)
            gops.append(("add", Ellipsoid(p - nrm * 0.8 + np.array([0, 0, 0.1]), (1.0, 2.3, hc), Rw), 0.8))  # wave body: a broad swell
            L1 = p + nrm * 0.45 + np.array([0, 0, hc * 0.92])
            L2 = p + nrm * (0.7 + 1.0 * fade) + np.array([0, 0, hc * (0.92 - 0.5 * fade)])
            L1s.append(L1)
            L2s.append(L2)
            gops.append(("add", Cone(L1, L2, rf(0.5), rf(0.42)), 0.2))  # the curl
            fr = rng.uniform(0.85, 1.15) * (0.55 + 0.45 * fade)  # a continuous lumpy band of foam along the crest
            gops.append(("add", Ellipsoid(L1 + rng.normal(size=3) * np.array([0.15, 0.15, 0.08]), (0.95 * fr, 0.6 * fr, 0.45 * fr), Rw), 0.3))
            if kk % 3 == 0:  # foam lace on the water behind the crest
                fl = p - nrm * rng.uniform(1.6, 2.8) + tg * rng.uniform(-0.6, 0.6)
                gops.append(("add", Ellipsoid(fl + np.array([0, 0, 0.55]), (rng.uniform(0.9, 1.6), 0.35, 0.25), Rw), 0.2))  # streak
        for a_, b_ in zip(L1s[:-1], L1s[1:]):
            gops.append(("add", Cone(a_, b_, rf(0.5)), 0.25))
        for a_, b_ in zip(L2s[:-1], L2s[1:]):
            gops.append(("add", Cone(a_, b_, rf(0.42)), 0.2))
    # the surge: a twisting column of water heaving the merrow up, foam and spray where it meets the body
    top = tpts[2]
    cb = np.array([0.6, 2.5, Z(0.0)])
    ct = np.array([top[0], top[1], top[2] - 0.6])
    nfl = Noise3(1.0, seed + 5)
    flow = lambda X, Y, Z_: 0.35 * nfl(X * 0.9, Y * 0.9, Z_ * 0.22)  # noqa: E731  water streaming down the heave
    gops.append(("add", Displace(Cone(cb, ct, 5.6, trad[2] * 1.05), flow, 0.4), 1.2))
    rings = [(ct + np.array([0, 0, -0.2]), trad[2] + 0.2, 1.0), (cb + np.array([0, 0, 0.7]), 5.8, 0.6)]
    ilo = min(range(34), key=lambda i: tpts[i][2] - trad[i])  # where the tail dips back into the sea
    bot = tpts[ilo][2] - trad[ilo]
    if bot > Z(0.3):
        sw = np.array([tpts[ilo][0], tpts[ilo][1], Z(0.0)])
        gops.append(("add", Ellipsoid(sw, (3.4, 3.4, bot - Z(0.0) + 0.7)), 0.8))  # the swell lifting under it
        rings.append((np.array([sw[0], sw[1], bot + 0.2]), trad[ilo] * 0.8 + 0.3, 0.8))
    for c_, rr, sp in rings:
        for kk in range(14):  # foam collar and spray
            a = 2 * math.pi * kk / 14 + rng.uniform(-0.1, 0.1)
            dv = np.array([math.cos(a), math.sin(a), 0.0])
            q = c_ + dv * rr
            gops.append(("add", Sphere(q, rng.uniform(0.5, 0.8)), 0.3))
            if kk % 2 == 0:
                tq = q + dv * 0.6 * sp + np.array([0, 0, rng.uniform(0.9, 1.7) * sp])
                gops += [("add", Cone(q, tq, rf(0.42), rf(0.33)), 0.1), ("add", Sphere(tq, rf(0.4)), 0.05)]
    for c, r in (((-14.0, -10.0), 2.6), ((-17.0, -4.0), 1.8), ((13.0, -13.0), 2.0)):
        rc = np.array([c[0], c[1], Z(0.6)])
        gops.append(("add", Ellipsoid(rc, (r * 1.2, r, r * 0.8)), 0.4))
        for _ in range(4):  # barnacles
            d = _n(np.array([rng.uniform(-1, 1), rng.uniform(-1, 1), 0.9]))
            bp = rc + d * np.array([r * 1.2, r, r * 0.8]) * 0.95
            gops += [("add", Cone(bp - d * 0.2, bp + d * 0.45, rf(0.45), rf(0.33)), 0.08), ("sub", Sphere(bp + d * 0.55, rf(0.2)), 0.03)]
    sc = np.array([-14.0, -10.2, Z(2.55)])
    for j in range(5):  # a starfish on a rock
        a = 2 * math.pi * j / 5
        gops.append(("add", Cone(sc, sc + np.array([1.4 * math.cos(a), 1.4 * math.sin(a), 0.1]), 0.45, 0.22), 0.1))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (crest fin and harpoon excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merrow.py",
#  "items": [
#   {"id": "detail:merrow", "name": "Merrow", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/merrow.jpg", "hp": 45, "armor_class": 13, "challenge": 2.0, "stat_block": "Merrow (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["coast", "desert", "swamp", "water"],
#     "features": ["barnacles", "fins", "fish tail", "gills", "seaweed", "tusks", "webbed claws"],
#     "gear": ["harpoon", "rope"],
#     "origin": ["irish"],
#     "pose": ["surging from the surf, harpoon raised to throw"],
#     "race": ["merrow"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws", "harpoon"]}}
#  ]}
# ///
