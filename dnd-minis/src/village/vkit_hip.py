"""Curved hip and hip-and-gable roofs for the village kit (#136).

The roof surface is a height field over the plan, z = H(u), where u is the distance in from the
eave outline. The eave outline is a rectangle with half-extents A x B (A >= B, ridge along X):
    hip roof:            u = min(A - |x|, B - |y|)
    hip-and-gable roof:  the same up to u = u_g; above that the end slopes stop and the
                         roof continues as a gable whose vertical triangle stands at |x| = A - u_g.
H(u) is concave: the slope rises from s0 at the eave to s1 at the ridge, so the eaves sweep
outward and up. Optional corner lift raises the four eave corners. Thatch courses (a sawtooth on
H) and round-tile columns (warped onto H) follow the same curve, round the hips as well.

Printing: the underside is not the curved surface. It is a 45 degree hip cavity (plus a 45 degree
gable cavity under the gable part), starting from a short flat soffit at the eave. The fascia
is made deep enough that the roof is at least `t` thick everywhere between the curved top and the
45 degree underside. The roof therefore prints upright with no supports, whatever the eave curve.

Units mm, Z up, front = -Y. Functions return pieces in assembled position.
"""
import math

import numpy as np
from manifold3d import CrossSection, Manifold, Mesh

from detailkit import config
from village.vkit import CLEAR, DRESS, T, U, box, cyl_y, prism, rod


class RoofProfile:
    """Concave roof profile over the run from eave (u = 0) to ridge (u = run).
    Slope s(u) = s0 + (s1 - s0) * (u / run) ** p, so F(u) = integral of s."""

    def __init__(self, run, s0=0.45, s1=1.6, p=1.6):
        self.run, self.s0, self.s1, self.p = float(run), float(s0), float(s1), float(p)

    def F(self, u):
        u = np.clip(np.asarray(u, float), 0.0, self.run)
        r, p = self.run, self.p
        return self.s0 * u + (self.s1 - self.s0) * r * (u / r) ** (p + 1) / (p + 1)

    def dF(self, u):
        u = np.clip(np.asarray(u, float), 0.0, self.run)
        return self.s0 + (self.s1 - self.s0) * (u / self.run) ** self.p


def _loft(rings, z_bottom):
    """Closed mesh from nested rings. rings: list of (N, 3) arrays, outermost first, each CCW seen
    from above, all with the same vertex count. The first ring is dropped vertically to z_bottom
    (the fascia) and capped; the last ring is capped flat (its vertices share one z)."""
    n = len(rings[0])
    bottom = rings[0].copy()
    bottom[:, 2] = z_bottom
    allr = [bottom] + list(rings)
    verts = np.vstack(allr + [np.array([[0.0, 0.0, z_bottom]]), np.array([[0.0, 0.0, rings[-1][0, 2]]])])
    cb, ct = len(verts) - 2, len(verts) - 1
    tris = []
    for k in range(len(allr) - 1):
        a, b = k * n, (k + 1) * n
        for i in range(n):
            j = (i + 1) % n
            tris.append((a + i, a + j, b + j))
            tris.append((a + i, b + j, b + i))
    for i in range(n):
        j = (i + 1) % n
        tris.append((cb, j, i))                                        # bottom cap, facing down
        top = (len(allr) - 1) * n
        tris.append((ct, top + i, top + j))                            # top cap, facing up
    mesh = Mesh(vert_properties=np.ascontiguousarray(verts, np.float32),
                tri_verts=np.ascontiguousarray(np.array(tris), np.uint32))
    return Manifold(mesh)


def _plan_prism(poly, z0=-500.0, z1=500.0):
    """Vertical prism over a plan polygon (x, y)."""
    pts, out = [], []
    for p in poly:
        if not out or np.hypot(p[0] - out[-1][0], p[1] - out[-1][1]) > 1e-6:
            out.append((float(p[0]), float(p[1])))
    if np.hypot(out[0][0] - out[-1][0], out[0][1] - out[-1][1]) < 1e-6:
        out.pop()
    area = sum(out[i][0] * out[(i + 1) % len(out)][1] - out[(i + 1) % len(out)][0] * out[i][1] for i in range(len(out)))
    pts = out if area > 0 else out[::-1]
    return Manifold.extrude(CrossSection([pts]), z1 - z0).translate((0, 0, z0))


def hip_roof(w, d, hw, rng=None, kind="tile", gable=None, oe=4.0, s0=0.45, s1=1.6, p=1.6, lift=0.0,
             row=None, t=T, lip_depth=3.0, ridge_rise=None, ridge_width=None, tile_pitch=None,
             dress=DRESS):
    """Removable curved hip roof (gable=None) or hip-and-gable roof (gable = u_g, the distance in from
    the eave at which the gable triangle stands) over a w x d wall shell of height hw, ridge along X.

    kind:   'tile' (round-tile columns from eave to ridge, hip ridges), 'thatch' (sawtooth thatch
            courses of pitch `row`), or 'plain'.
    oe:     eave overhang (all round). The underside meets the wall tops at the outer wall face,
            with a step `dress` wide round it for the wall dressing (0 = none).
    s0, s1, p: eave slope, ridge slope and curve exponent of the concave profile (RoofProfile).
    lift:   corner lift (mm) of the four eave corners (upturned hip corners; 0 = straight eave).
    ridge_rise: height the ridge cap ends rise above its middle (raised ridge ends).
    The piece has a locating lip that drops inside the wall shell.
    Returns (roof, info). info holds the eave and ridge heights, the gable plane |x| = gable_x, the
    profile function H(u) for decorating the gable, and the half-extents A, B of the eave outline."""
    if w < d:
        raise ValueError("hip_roof: ridge runs along X, so w must be >= d")
    A, B = w / 2 + oe, d / 2 + oe
    re = 0.35                                            # ridge half-width left for the cap
    ug = B if gable is None else float(np.clip(gable, oe + t + 1.0, B - 3.0))
    Xg = A - min(ug, B)
    prof = RoofProfile(B, s0, s1, p)
    sf = config.fdm_pick(0.9, 1.4)                       # flat soffit land at the eave (no knife edge)
    zE = hw - oe + sf                                    # underside: zE + max(0, u - sf); = hw at u = oe
    thatch = kind == "thatch"
    amp = config.fdm_pick(0.9, 1.2) if thatch else 0.0
    row = (row or 3.0) if thatch else None

    # thatch courses are spaced by slope length, not plan distance: s(u) is the arc length up the curve
    _ug = np.linspace(0.0, B, 801)
    _s = np.concatenate([[0.0], np.cumsum(np.sqrt(1 + prof.dF(0.5 * (_ug[1:] + _ug[:-1])) ** 2) * np.diff(_ug))])

    def ts(u):
        if not thatch:
            return np.zeros_like(np.asarray(u, float))
        sl = np.interp(np.asarray(u, float), _ug, _s)
        return amp * (1.0 - (sl + 1e-9) % row / row)

    course_u = [float(np.interp(k * row, _s, _ug)) for k in range(1, int(_s[-1] // row) + 1)] if thatch else []

    ug_grid = np.linspace(0, B, 400)
    gap = prof.F(ug_grid) - np.maximum(0.0, ug_grid - sf)
    fascia = max(config.fdm_pick(1.6, 2.0), t - float(gap.min()))
    z0 = zE + fascia

    def H0(u):
        return z0 + prof.F(u) + ts(u)

    ul, dl = 2.0 * oe, 3.0 * oe

    def L(x, y, u):
        if lift <= 0:
            return np.zeros_like(np.asarray(u, float))
        delta = np.abs((A - np.abs(x)) - (B - np.abs(y)))
        return lift * np.maximum(0.0, 1 - u / ul) ** 2 * np.maximum(0.0, 1 - delta / dl) ** 2

    # ring u values
    u_end = B - re
    step = 0.8 if config.QUALITY == "print" else 1.6
    us = list(np.arange(0.0, u_end, step)) + [u_end, min(ug, u_end)]
    if thatch:
        for uk in course_u:
            us += [uk - 0.1, uk + 1e-3]
    if lift > 0:
        us += list(np.linspace(0, ul, 12))
    us = sorted(set(round(float(u), 4) for u in us if 0 <= u <= u_end))
    # perimeter parametrisation: corners plus edge subdivisions (dense for the reed ripple of thatch,
    # clustered at the corners for the corner lift)
    lam = config.fdm_pick(1.6, 2.6)                      # reed ripple wavelength along the eave
    rip = config.fdm_pick(0.25, 0.4) if thatch else 0.0
    if thatch:
        nx, ny = int(math.ceil(2 * A / (lam / 4))), int(math.ceil(2 * B / (lam / 4)))
        frx = [i / nx for i in range(nx)]
        fry = [i / ny for i in range(ny)]
    else:
        ne = 16 if lift > 0 else 1
        frx = fry = [0.5 - 0.5 * math.cos(math.pi * i / ne) for i in range(ne)]
    rings = []
    for u in us:
        ax, by = A - min(u, ug), B - u
        cs = [(ax, -by), (ax, by), (-ax, by), (-ax, -by)]
        pts, end = [], []
        for c in range(4):
            (xa, ya), (xb, yb) = cs[c], cs[(c + 1) % 4]
            for f in (fry if c % 2 == 0 else frx):
                pts.append((xa + (xb - xa) * f, ya + (yb - ya) * f))
                end.append(c % 2 == 0)
        pts, end = np.array(pts), np.array(end)
        z = H0(u) + L(pts[:, 0], pts[:, 1], np.full(len(pts), u))
        if rip > 0:
            delta = np.abs((A - np.abs(pts[:, 0])) - (B - np.abs(pts[:, 1])))
            wgt = (ts(u) / amp) * np.clip(delta / 1.5, 0, 1)
            wgt = np.where(end & (u > ug - 1e-6), 0.0, wgt)
            ph = np.where(end, pts[:, 1], pts[:, 0])
            z = z + rip * wgt * np.sin(2 * math.pi * ph / lam)
        if u == us[-1]:
            z = np.full(len(pts), float(H0(u)))
        rings.append(np.column_stack([pts, z]))
    z_bot = min(zE - 1.0, hw - lip_depth - 1.0)
    solid = _loft(rings, z_bot)

    # 45-degree underside cavity: hip frustum, plus a gable cavity inside gable walls t thick
    a0, b0 = A - sf, B - sf
    hh = b0 - 0.05
    cav = [box(-A - 2, A + 2, -B - 2, B + 2, z_bot - 5, zE),
           Manifold.extrude(CrossSection.square((2 * a0, 2 * b0), True), hh, 0, 0.0,
                            ((a0 - hh) / a0, (b0 - hh) / b0)).translate((0, 0, zE))]
    if ug < B and Xg - t > 1.0:
        cav.append(prism([(-b0, zE - 0.5), (b0, zE - 0.5), (0.05, zE + b0 - 0.05), (-0.05, zE + b0 - 0.05)],
                         -(Xg - t), Xg - t))
    # room for wall dressing that stands proud of the shell under the falling underside (#1649)
    wx, wy = w / 2 + dress, d / 2 + dress
    if dress > 0:
        cav.append(box(-wx, wx, -wy, wy, z_bot - 5, hw) - box(-w / 2, w / 2, -d / 2, d / 2, z_bot - 6, hw + 1))
    parts = [solid - U(cav)]

    # locating lip
    ix, iy = w / 2 - t - CLEAR, d / 2 - t - CLEAR
    lw = 1.6
    rails = U([box(-ix, ix, -iy, -iy + lw, hw - lip_depth, hw + 12), box(-ix, ix, iy - lw, iy, hw - lip_depth, hw + 12),
               box(-ix, -ix + lw, -iy, iy, hw - lip_depth, hw + 12), box(ix - lw, ix, -iy, iy, hw - lip_depth, hw + 12)])
    parts.append(rails ^ solid)

    # ridge cap with raised ends
    zr = float(H0(u_end))
    xr = A - min(u_end, ug)
    wr = ridge_width or (config.fdm_pick(2.2, 2.4) if thatch else config.fdm_pick(1.2, 1.4))
    hc = 2.0 if thatch else 1.2
    rise = ridge_rise if ridge_rise is not None else (2.5 if thatch else 2.0)
    zs = float(H0(B - wr)) - 0.5 - amp
    ch = 0.6
    parts.append(prism([(-wr, zs), (wr, zs), (wr, zr + hc - ch), (wr - ch, zr + hc), (-wr + ch, zr + hc),
                        (-wr, zr + hc - ch)], -xr, xr))
    fl = min(6.0, 0.4 * xr)
    if rise > 0 and fl > 1.0:
        XZ = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)      # (a, b, e) -> (x = a, y = e, z = b)
        for s in (-1, 1):
            prof_e = [(xr - fl, zr - 0.5)]
            for f in np.linspace(0, 1, 9):
                prof_e.append((xr - fl + f * fl, zr + hc + rise * f ** 2))
            prof_e.append((xr, zr - 0.5))
            poly = [(s * a, b) for a, b in prof_e]
            we = wr * 0.85
            parts.append(prism(poly, -we, we, A=XZ))

    # hip ridges (tile / plain): rods along the hip lines, following the curve and the corner lift
    if not thatch:
        rh = config.fdm_pick(0.9, 1.1)
        u_hip = min(ug, u_end)
        uu = np.linspace(rh, u_hip, 14)
        for sx in (-1, 1):
            for sy in (-1, 1):
                pts = [(sx * (A - u), sy * (B - u), float(H0(u) + (lift * max(0.0, 1 - u / ul) ** 2 if lift > 0 else 0.0)))
                       for u in uu]
                segs = [rod(pts[i], pts[i + 1], rh, config.seg(16)) for i in range(len(pts) - 1)]
                joints = [Manifold.sphere(rh, config.seg(16)).translate(q) for q in pts]
                parts.append(U(segs + joints))

    # round-tile columns warped onto the curve, clipped to each roof face
    if kind == "tile":
        pc = tile_pitch or config.fdm_pick(2.2, 2.6)
        rt = config.fdm_pick(0.6, 0.75)
        yg = B - min(ug, B)
        faces = [  # (eave origin, along-eave unit, inward unit, eave half-length, plan region, run)
            ((0, -B), (1, 0), (0, 1), A, [(-A, -B), (A, -B), (Xg, -yg), (Xg, 0), (-Xg, 0), (-Xg, -yg)], u_end),
            ((0, B), (-1, 0), (0, -1), A, [(A, B), (-A, B), (-Xg, yg), (-Xg, 0), (Xg, 0), (Xg, yg)], u_end),
            ((A, 0), (0, 1), (-1, 0), B, [(A, -B), (A, B), (Xg, yg), (Xg, -yg)], min(ug, u_end)),
            ((-A, 0), (0, -1), (1, 0), B, [(-A, B), (-A, -B), (-Xg, -yg), (-Xg, yg)], min(ug, u_end)),
        ]
        cols = []
        for e0, tv, iv, half, region, run in faces:
            e0, tv, iv = np.array(e0, float), np.array(tv, float), np.array(iv, float)
            reg = _plan_prism(region)
            fc = []
            for c in np.arange(-half + pc / 2, half - pc / 4, pc):
                Lc = run + rt
                cyl = Manifold.cylinder(Lc, rt, rt, config.seg(12)).rotate((-90, 0, 0))
                cyl = cyl.refine_to_length(step)

                def warp(v, c=c, e0=e0, tv=tv, iv=iv):
                    s, vv, h = v[:, 0], np.clip(v[:, 1], 0.0, None), v[:, 2]
                    g = prof.dF(vv)
                    nrm = np.sqrt(1 + g * g)
                    xy = e0[None, :] + (c + s)[:, None] * tv[None, :] + (vv - h * g / nrm)[:, None] * iv[None, :]
                    z = H0(vv) + L(xy[:, 0], xy[:, 1], vv) + h / nrm
                    return np.column_stack([xy, z])
                fc.append(cyl.warp_batch(warp))
            if fc:
                cols.append(U(fc) ^ reg)
        parts.append(U(cols))

    roof = U(parts) ^ box(-A, A, -B, B, z_bot - 10, zr + 50)
    info = {"ridge_top": zr + hc, "ridge_under": zr, "eave_z": zE, "fascia": fascia, "A": A, "B": B,
            "gable_x": Xg if ug < B else None, "u_g": ug, "H": H0, "profile": prof}
    return roof, info


def gable_outline(info, n=32):
    """The gable triangle of a hip-and-gable roof as a (y, z) polygon in the plane |x| = info['gable_x']:
    from the hip-slope line at u_g up the curved roof line to the ridge (without the thatch courses)."""
    B, ug, prof = info["B"], info["u_g"], info["profile"]
    z0 = info["H"](0.0) - prof.F(0.0)
    if info.get("fascia") is not None:
        z0 = info["eave_z"] + info["fascia"]
    vs = np.linspace(ug, B, n)
    right = [(B - v, float(z0 + prof.F(v))) for v in vs]
    left = [(-(B - v), float(z0 + prof.F(v))) for v in vs[::-1]]
    return right + left[1:]
