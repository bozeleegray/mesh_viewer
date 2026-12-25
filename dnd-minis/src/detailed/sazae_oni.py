"""Sazae-oni, Medium, 25 mm base: the turban-shell demon of Japanese folklore, a horned turban snail
(sazae) that has lived thirty years and become a monster; it washes up as a castaway woman to trick
sailors and then shows its true shape. Here it rears out of its spiked shell on a sea rock: a warty, fanged
head with bulging eyes on stalks and small horns, two clawed arms gripping the shell's lip, the shell's
operculum (its round stone door) lying cast aside on the rock with a tangle of seaweed.

Built directly as one signed-distance field in the 25 mm frame: a helicospiral turban shell (_TurbanShell:
whorls winding up a tilted axis, each bulging from a cut spiral suture to a shoulder and stepping in to the
next, with fine spiral cords) carrying two rows of flattened, curved horn spines per whorl, each with an open
channel along its upper side; a flared outer lip, a smooth pearly inner lip and a columella callus round the
aperture; the creature rearing from the aperture's right side with a foot spilling onto the rock, a large raised
head with a heavy knotted brow, a broad flat nose with nostrils, a wide fanged mouth, eye stalks and curved
horns; long arms whose three-clawed hands grip the lip with claws curling over it; the cast-off operculum with
its spiral; ruffled kelp ribbons, barnacles and two ribbed limpets on the rock.

FDM: every surface grows by 0.2 mm before the fine cuts (pupils, nostrils, barnacle openings); the spine
channels are left out in FDM.

Base (rocky): a sea rock.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Sazae-oni", "diam": 25.0, "size": "M", "height": 16.0, "color": (128, 116, 98)}
TAGS = {"category": "monster", "race": "sazae-oni", "creature_type": "monstrosity", "role": "deceiver",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["turban shell", "spines", "eye stalks", "fanged mouth", "clawed arms"],
        "pose": "rearing out of its shell on a sea rock"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


class _TurbanShell(Func):
    """Helicospiral turban shell round the axis w through c: whorls wind up the axis at `pitch` per turn,
    their shoulder radius shrinking to nothing at Tm turns. Each whorl bulges from a cut suture to a sharp
    shoulder keel at q = 0.68, then steps steeply in to the next whorl's suture, so the steps read clearly;
    fine spiral cords run round the whorls. Distance is the radial gap divided by the profile's slope."""

    def __init__(self, c, u, v, w, R0, pitch, Tm, h_top, nz):
        c, u, v, w = (np.asarray(q, float) for q in (c, u, v, w))
        self.c, self.u, self.v, self.w = c, u, v, w
        self.R0, self.pitch, self.Tm = R0, pitch, Tm

        def Rw(T):
            return R0 * np.clip(1 - T / Tm, 0.0, 2.0) ** 0.9 + 0.3

        def prof(q, T):
            """Whorl radius at fraction q of turn T: a straight run from this suture to the next, plus a bulge
            that peaks near the shoulder (q ~ 0.65) and falls steeply to the next suture."""
            rs = Rw(T)
            ra, rn = 0.84 * rs, 0.84 * Rw(T + 1)
            qq = np.clip(q, 0, 1) ** 1.45
            r = ra + (rn - ra) * q + 0.17 * rs * np.sin(math.pi * qq) ** 0.75
            r = r - 0.22 * np.exp(-(q / 0.06) ** 2) - 0.22 * np.exp(-((1 - q) / 0.06) ** 2)  # cut spiral suture
            return r

        def fn(X, Y, Z):
            px, py, pz = X - c[0], Y - c[1], Z - c[2]
            x = px * u[0] + py * u[1] + pz * u[2]
            y = px * v[0] + py * v[1] + pz * v[2]
            h = px * w[0] + py * w[1] + pz * w[2]
            rho = np.sqrt(x * x + y * y)
            ph = (np.arctan2(y, x) % (2 * math.pi)) / (2 * math.pi)
            sw = h / pitch - ph
            n = np.floor(sw)
            q = sw - n
            T = np.maximum(n + ph, -0.6)
            r = prof(q, T)
            e = 0.02
            g = (prof(q + e, T) - prof(q - e, T)) / (2 * e * pitch)
            r = r + 0.04 * np.cos(q * 2 * math.pi * 5) * np.clip(1 - T / Tm, 0, 1) + 0.02 * nz(X, Y, Z)  # spiral cords
            d = 0.9 * (rho - r) / np.sqrt(1 + g * g)
            return np.maximum(np.maximum(d, h - h_top), -1.4 - h)  # apex; the body whorl ends in a flat seat
        m = R0 * 1.3 + 0.6
        cs = [c + w * h_ + u * sx * m + v * sy * m for h_ in (-2.0, h_top + 0.5) for sx in (-1, 1) for sy in (-1, 1)]
        super().__init__(fn, np.min(cs, 0), np.max(cs, 0))

    def point(self, T, q, out=0.0):
        """Point on the shell surface at turn T, whorl fraction q, `out` mm outside it; returns (p, radial dir)."""
        ph = T % 1.0
        h = (T + q) * self.pitch
        Rw = lambda t: self.R0 * max(1 - t / self.Tm, 0.0) ** 0.9 + 0.3
        ra, rn = 0.84 * Rw(T), 0.84 * Rw(T + 1)
        r = ra + (rn - ra) * q + 0.17 * Rw(T) * math.sin(math.pi * q ** 1.45) ** 0.75
        a = 2 * math.pi * ph
        d = self.u * math.cos(a) + self.v * math.sin(a)
        return self.c + self.w * h + d * (r + out), d


def build(seed=7711):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.5), config.vox(0.09))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.25
    rock = lambda X, Y, Z: 0.3 * nz(X * 0.5, Y * 0.5, Z * 0.5) + 0.03 * nz(X * 3, Y * 3, Z * 3)
    flesh = lambda X, Y, Z: 0.06 * nz(X * 1.5, Y * 1.5, Z * 1.5)
    # ---- sea rock
    f.add(Displace(Ellipsoid(np.array([0.5, 1.0, G + 0.3]), (10.0, 8.5, 2.0)), rock, 0.4), k=0.8)
    RT = G + 1.6  # rock top
    # ---- the shell: a helicospiral turban, apex up and back
    base_c = np.array([0.6, 2.6, RT + 2.4])
    ax = _n(np.array([0.15, 0.55, 1.0]))
    u, v, _ = frame(ax)
    pitch, Tm = 2.3, 3.4
    h_top = pitch * 3.55
    shell = _TurbanShell(base_c, u, v, ax, 4.9, pitch, Tm, h_top, Noise3(0.35, seed + 3))
    f.add(shell, k=0.0)
    f.add(Ellipsoid(base_c - ax * 1.0, (4.6, 4.6, 1.6), np.column_stack([u, v, ax])), k=0.6)  # underside of the body whorl on the rock
    apex = base_c + ax * h_top
    f.add(Sphere(apex - ax * 0.25, 0.55), k=0.2)  # worn apex
    HEAD_TOP = float(apex[2] + 0.3 - H)
    # ---- the aperture facing the viewer: flared outer lip, pearly inner lip, columella callus
    ap = base_c + np.array([0, -4.3, 1.4])
    an = _n(np.array([0, -1.0, 0.15]))
    f.sub(Ellipsoid(ap + np.array([0, 1.0, 0.4]), (2.6, 2.6, 2.1)), k=0.3)
    f.add(Torus(ap + np.array([0, -0.4, 0.3]), an, 2.7, 0.5), k=0.25)  # flared outer lip
    f.add(Torus(ap + np.array([0, 0.15, 0.35]), an, 2.25, 0.32), k=0.2)  # smooth pearly inner lip
    f.add(Ellipsoid(ap + np.array([1.9, 0.6, -0.2]), (0.55, 0.7, 1.5), rot_matrix(0, 15, 0)), k=0.3)  # columella callus
    # ---- spines: hollow-looking, flattened, curved horns in two rows per whorl, channelled on the upper side
    spines, gutters = [], []
    for row, q0 in ((0, 0.66), (1, 0.32)):
        for T in np.arange(0.05 + 0.07 * row, 2.65, 1.0 / (7 - 2 * row)):
            if T > 2.6 - 0.5 * row:
                continue
            p, d = shell.point(T, q0, -0.25)
            facing = d @ np.array([0, -1.0, 0])
            if T < 1.0 and facing > 0.55:
                continue  # leave the aperture side clear on the body whorl
            sz = (1.0 - T / Tm) * (1.0 if row == 0 else 0.7)
            L = (1.0 + 1.5 * sz) * rng.uniform(0.85, 1.1)
            tang = _n(np.cross(ax, d))
            tip = p + d * L * 0.85 + ax * L * 0.5 - tang * L * 0.2
            mid = p + d * L * 0.6 + ax * L * 0.1
            Q = spline([p, mid, tip], 4)
            r0 = 0.36 + 0.34 * sz
            rs = [max(rf(0.34), r0 * (1 - 0.5 * i / (len(Q) - 1))) for i in range(len(Q))]
            spines.append((Q, rs, d))
    for Q, rs, d in spines:
        side = _n(np.cross(Q[-1] - Q[0], d))
        f.add(Tube(Q, rs), k=0.12)  # the horn, flattened by two offset tubes along its sides
        f.add(Tube([q + side * rr * 0.45 for q, rr in zip(Q, rs)], [rr * 0.8 for rr in rs]), k=0.08)
        f.add(Tube([q - side * rr * 0.45 for q, rr in zip(Q, rs)], [rr * 0.8 for rr in rs]), k=0.08)
    # ---- the creature rearing out of the aperture's right side: neck, foot, a large raised head
    nb = ap + np.array([-0.7, 0.5, -0.9])
    hc = ap + np.array([-0.4, -2.5, 5.9])
    f.add(Displace(Tube(spline([nb, ap + np.array([-0.8, -1.9, 1.2]), hc + np.array([0, 0.6, -2.0])], 4),
                        [1.6, 1.55, 1.5, 1.45, 1.45, 1.45, 1.5, 1.55, 1.6]), flesh, 0.1), k=0.6)
    f.add(Displace(Ellipsoid(ap + np.array([-0.6, -1.8, -2.0]), (2.6, 1.8, 0.8)), flesh, 0.1), k=0.6)  # foot spilling onto the rock
    f.add(Displace(Ellipsoid(hc, (2.6, 2.25, 2.15)), flesh, 0.1), k=0.5)
    fy = hc[1] - 2.25
    f.add(Ellipsoid(np.array([hc[0], fy + 0.35, hc[2] + 0.75]), (2.0, 0.55, 0.45), rot_matrix(-10, 0, 0)), k=0.3)  # heavy brow ridge
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([hc[0] + sx * 0.8, fy + 0.25, hc[2] + 0.95]), (0.75, 0.4, 0.35), rot_matrix(0, -sx * 18, 0)), k=0.15)  # knotted brow
    nc = np.array([hc[0], fy - 0.15, hc[2] + 0.05])
    f.add(Ellipsoid(nc, (0.75, 0.55, 0.55)), k=0.25)  # broad flat nose
    mc = np.array([hc[0], fy + 0.35, hc[2] - 0.9])
    f.sub(Ellipsoid(mc, (1.75, 0.95, 0.72)), k=0.12)  # wide mouth
    for row, dz in ((1, 0.5), (-1, -0.5)):
        for x in np.linspace(-1.3, 1.3, 6):
            f.add(Cone(mc + np.array([x, 0.25, dz]), mc + np.array([x, 0.15, dz - row * 0.6]), 0.28, rf(0.16)), k=0.03)  # fangs
    f.add(Ellipsoid(mc + np.array([0, -0.15, -0.9]), (1.7, 0.6, 0.42)), k=0.2)  # heavy lower lip
    eye_tops = []
    for sx in (-1, 1):
        st0 = hc + np.array([sx * 1.0, -0.9, 1.5])
        st1 = st0 + np.array([sx * 0.9, -0.5, 1.7])
        f.add(Tube(spline([st0, st0 + np.array([sx * 0.3, -0.3, 0.9]), st1], 3), [0.5, 0.46, 0.44, 0.42, 0.42, 0.44, 0.47]), k=0.2)  # eye stalk
        f.add(Sphere(st1, 0.7), k=0.1)  # bulging eye
        eye_tops.append(st1[2] + 0.7)
        f.add(Tube(spline([hc + np.array([sx * 1.6, 0.4, 1.3]), hc + np.array([sx * 2.0, 0.6, 2.1]), hc + np.array([sx * 2.0, 1.1, 2.8])], 3),
                   [0.5, 0.46, 0.42, 0.38, 0.35, rf(0.31), rf(0.3)]), k=0.12)  # small curved horn
    for j in range(12):  # warts
        a = rng.uniform(-2.6, 2.6)
        z = rng.uniform(-0.6, 1.4)
        p = hc + np.array([2.5 * math.sin(a) * 0.95, -2.2 * math.cos(a) * 0.95, z])
        if abs(p[0] - mc[0]) < 2.0 and p[1] < hc[1] - 1.0:
            continue
        f.add(Sphere(p, rng.uniform(0.22, 0.32)), k=0.08)
    HEAD_TOP = float(max(HEAD_TOP + H, max(eye_tops)) - H)
    # ---- long arms; three-clawed hands grip the shell's lip, claws curling over it into the aperture
    lc = ap + np.array([0, -0.4, 0.3])
    lu = _n(np.cross(an, np.array([0, 0, 1.0])))
    lv = _n(np.cross(lu, an))
    for sx, ang in ((-1, 200), (1, -20)):
        a = math.radians(ang)
        rim = lc + (lu * math.cos(a) + lv * math.sin(a)) * 2.7  # a point on the lip
        outv = _n(rim - lc)
        sh = hc + np.array([sx * 2.0, 0.5, -2.1])
        hd = rim + outv * 0.55 + an * 0.45
        el = (sh + hd) / 2 + np.array([sx * 1.9, -1.3, 0.9])
        f.add(Displace(Tube(spline([sh, el, hd], 4), [0.78, 0.74, 0.68, 0.62, 0.6, 0.56, 0.52, 0.5, 0.5]), flesh, 0.1), k=0.3)
        f.add(Ellipsoid(hd, (0.62, 0.58, 0.5)), k=0.15)
        tv = _n(np.cross(an, outv))
        for j in (-1, 0, 1):
            k0 = hd + tv * 0.38 * j
            Q = spline([k0, k0 - outv * 0.35 - an * 0.55, k0 - outv * 0.75 - an * 0.95 + np.array([0, 0, -0.1]), k0 - outv * 1.05 - an * 0.95 - np.array([0, 0, 0.35])], 3)
            f.add(Tube(Q, list(np.linspace(0.34, 0.3, len(Q)))), k=0.06)  # claw over the lip
    # ---- the cast-off operculum
    oc = np.array([-6.2, -4.4, RT - 0.1])
    on = _n(np.array([0.2, -0.3, 1.0]))
    ou, ov, _ = frame(on)
    f.add(_FlatEllipse(oc, ou, ov, on, 1.9, 1.9, 0.42), k=0.2)
    sp = [oc + on * 0.4 + (ou * math.cos(t) + ov * math.sin(t)) * (0.2 + 0.25 * t) for t in np.linspace(0, 4 * math.pi, 26)]
    f.add(Tube(sp, [0.3] * len(sp)), k=0.04)  # spiral on the operculum

    def ground(x, y):
        g = f.surface_point(np.array([x, y, H - 0.5]), np.array([0, 0, 1.0]), t_max=5.0)
        return g if g is not None and g[2] > H else np.array([x, y, H + 0.05])
    # ---- ruffled kelp ribbons
    for j in range(3):
        r0 = np.array([5.3 + 1.1 * j, -5.0 + 0.9 * j, 0])
        r0 = ground(r0[0], r0[1]) - np.array([0, 0, 0.15])
        d = _n(np.array([rng.uniform(-0.4, 0.4), -1.0, 0.0]))
        Q = spline([r0, r0 + d * 1.7 + np.array([0.6, 0, 0.45]), r0 + d * 3.3 + np.array([-0.3, 0, 0.05])], 4)
        for i in range(len(Q) - 1):
            dd = _n(Q[i + 1] - Q[i])
            side = _n(np.cross(dd, np.array([0, 0, 1.0])))
            tw = 0.35 * math.sin(i * 1.1 + j)  # ruffle: the blade twists back and forth along its length
            nrm = _n(np.cross(side, dd))
            side2 = side * math.cos(tw) + nrm * math.sin(tw)
            nrm2 = _n(np.cross(side2, dd))
            wdt = 0.55 + 0.2 * math.sin(i * 2.1 + j) * (i > 1)
            f.add(_FlatEllipse((Q[i] + Q[i + 1]) / 2, side2, dd, nrm2, wdt, np.linalg.norm(Q[i + 1] - Q[i]) * 0.9 + 0.25, fp(0.32, 0.34)), k=0.2)
    # ---- barnacles and limpets on the rock
    barn = []
    for (bx_, by_) in ((-3.2, -6.6), (-2.4, -7.2), (-3.0, -7.6), (-1.9, -6.3), (7.6, 2.6), (8.2, 3.4), (7.3, 3.6)):
        g = ground(bx_ + rng.uniform(-0.1, 0.1), by_)
        s_ = rng.uniform(0.45, 0.6)
        f.add(Cone(g - np.array([0, 0, 0.2]), g + np.array([0, 0, 0.55 * s_ + 0.25]), s_ * 1.05, s_ * 0.8), k=0.08)  # barnacle
        barn.append((g + np.array([0, 0, 0.55 * s_ + 0.38]), s_ * 0.38))
    for (lx, ly, ls) in ((-7.8, 2.2, 1.0), (3.6, -8.4, 0.85)):
        g = ground(lx, ly)
        f.add(Cone(g - np.array([0, 0, 0.2]), g + np.array([0.15, 0, 0.75 * ls]), 1.05 * ls, 0.25), k=0.12)  # limpet
        for a in np.linspace(0, 2 * math.pi, 7, endpoint=False):
            dv = np.array([math.cos(a), math.sin(a), 0])
            f.add(Tube([g + dv * ls * 1.0 + np.array([0, 0, 0.05]), g + dv * 0.25 + np.array([0.15, 0, 0.75 * ls - 0.05])], [0.3, 0.26]), k=0.1)  # radial ribs
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- fine cuts after the FDM growth: spine channels, pupils, nostrils, barnacle openings
    gr = fp(0.12, 0.0)
    if gr > 0:
        for Q, rs, d in spines:
            n_ = len(Q)
            cut = [Q[i] + ax * rs[i] * 0.88 for i in range(2, n_ - 3)]
            f.sub(Tube(cut, [min(gr, rs[i] * 0.35) for i in range(2, n_ - 3)]), k=0.04)  # open channel along the horn
    for sx in (-1, 1):
        st1 = hc + np.array([sx * 1.0, -0.9, 1.5]) + np.array([sx * 0.9, -0.5, 1.7])
        f.sub(Sphere(st1 + _n(np.array([sx * 0.2, -1.0, 0.1])) * 0.7, fp(0.3, 0.38)), k=0.04)  # pupil pit
        f.sub(Sphere(nc + np.array([sx * 0.32, -0.45, -0.2]), fp(0.18, 0.3)), k=0.04)  # nostril
    for c_, r_ in barn:
        f.sub(Sphere(c_ + np.array([0, 0, r_ * 0.6 + (0.2 if config.FDM else 0.0)]), r_), k=0.03)  # barnacle opening (a shallow cup)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 0.05]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the shell's apex or the eye stalks, whichever is higher, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sazae_oni.py",
#  "items": [
#   {"id": "detail:sazae_oni", "name": "Sazae-oni", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/sazae_oni.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["clawed arms", "eye stalks", "fanged mouth", "spines", "turban shell"],
#     "origin": ["japanese"],
#     "pose": ["rearing out of its shell on a sea rock"],
#     "race": ["sazae-oni"],
#     "role": ["deceiver"]}}
#  ]}
# ///
