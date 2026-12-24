"""Organic-structure kit for the village sets (#11): bark trunks, buttress roots, branches that cradle a
platform, woven living-wood walls, leaves and overlapping leaf-shingle roofs.

All parts are CSG solids meant to be unioned into one body with the trunk, wall or roof they grow from.
Nothing hangs lower than 45 degrees without support, and every strand, leaf and ridge is at least the print
minimum in resin and FDM mode.

Trunks and roots   chain, bark_trunk, buttress_roots, cradle
Walls              woven_wall (reed or withy weave), living_wall (crossing living branches)
Leaves and roofs   leaf, leaf_plate, leaf_spray, leaf_shingle, leaf_shingle_cone

Units mm, Z up."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import U, box, cyl, rod


# ------------------------------------------------------------------ trunks, roots, branches
def chain(pts, r, seg=None):
    """Rods through a polyline with spheres at the joints. r: one radius or one per point."""
    rs = [r] * len(pts) if np.isscalar(r) else list(r)
    s = seg or config.seg(20)
    parts = []
    for (p, q, ra, rb) in zip(pts[:-1], pts[1:], rs[:-1], rs[1:]):
        parts.append(Manifold.batch_hull([Manifold.sphere(ra, s).translate(tuple(p)),
                                          Manifold.sphere(rb, s).translate(tuple(q))]))
    return U(parts)


def bark_trunk(x, y, z0, z1, r_of_z, rng, n_ridge=12, z_ridge=None):
    """Revolved trunk at (x, y) from z0 to z1 with radius r_of_z(z) and (resin and FDM) lengthwise bark
    ridges standing 0.4 mm proud. z_ridge: height range of the ridges, if not the whole trunk."""
    zs = np.linspace(z0, z1, 24)
    prof = [(0.0, z0)] + [(float(r_of_z(z)), float(z)) for z in zs] + [(0.0, z1)]
    body = Manifold.revolve(CrossSection([prof]), config.seg(48)).translate((x, y, 0))
    rr = config.r_haft(0.55)
    zr0, zr1 = z_ridge if z_ridge else (z0 + 0.5, z1 - 1.0)
    ridges = []
    for k in range(n_ridge):
        a = 2 * math.pi * (k + rng.uniform(-0.25, 0.25)) / n_ridge
        za = zr0 + rng.uniform(0.0, 2.0)
        zb = zr1 - rng.uniform(0.0, 4.0)
        if zb - za < 4.0:
            continue
        pts = []
        for z in np.linspace(za, zb, 10):
            r = r_of_z(z) + 0.4 - rr
            aa = a + 0.05 * math.sin(z * 0.2 + k)
            pts.append((x + r * math.cos(aa), y + r * math.sin(aa), z))
        ridges.append(chain(pts, rr, config.seg(12)))
    return U([body] + ridges)


def buttress_roots(x, y, r0, angles, rng, z_top=7.0, reach=6.0, z_plate=2.0):
    """Buttress roots of a trunk of radius r0 at (x, y), one per angle (degrees): each a hull from a bulge on
    the trunk foot at z_top down to a flattened tip `reach` mm out on the plate, whose top is z_plate."""
    out = []
    for a in angles:
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        L = r0 + reach * rng.uniform(0.85, 1.1)
        inner = Manifold.sphere(1.7, config.seg(16)).translate((x + (r0 - 0.6) * c, y + (r0 - 0.6) * s, z_top))
        mid = Manifold.sphere(1.0, config.seg(16)).scale((1.9, 1.9, 1.3)).translate(
            (x + (r0 + 0.45 * (L - r0)) * c, y + (r0 + 0.45 * (L - r0)) * s, z_plate + 1.0))
        tip = Manifold.sphere(1.0, config.seg(16)).scale((1.3, 1.3, 0.8)).translate((x + L * c, y + L * s, z_plate - 0.1))
        out += [Manifold.batch_hull([inner, mid]), Manifold.batch_hull([mid, tip])]
    return U(out)


def cradle(x, y, r_of_z, z_top, angles, reach, rng, r=1.9, fork=26.0, gap=0.1):
    """Branches that cradle a platform whose flat underside is at z_top. Each limb leaves the trunk at (x, y)
    (radius r_of_z(z)), sweeps up and out no flatter than 45 degrees, and forks into two arms, spread `fork`
    degrees either side, that end in flat pads `reach` mm from the trunk axis. The pads stop `gap` below
    z_top, so piles or a joint carry the platform and set its height. angles in degrees; r: limb radius."""
    out = []
    for a in angles:
        def at(rad, ang, z):
            t = math.radians(ang)
            return np.array([x + rad * math.cos(t), y + rad * math.sin(t), z])
        z_pad = z_top - gap
        rt = float(r_of_z(z_pad))
        rf = rt + 0.45 * (reach - rt)                     # fork radius
        tip = [at(reach, a + s * fork * rng.uniform(0.9, 1.1), z_pad) for s in (-1, 1)]
        arm = max(math.hypot(*(p - at(rf, a, z_pad))[:2]) for p in tip)
        zf = z_pad - 1.08 * arm                           # arms rise just over 45 degrees
        z0 = zf - 1.15 * (rf - rt) - 1.0
        root = at(float(r_of_z(z0)) - 0.8, a, z0)
        out.append(chain([root, at((rt + rf) / 2, a, (z0 + zf) / 2 - 0.3), at(rf, a, zf)], [r * 1.25, r, r * 0.9]))
        for p in tip:
            pad = cyl(p[0], p[1], z_pad - 1.2, 0.7 * r, 1.2, config.seg(20), r2=r)
            out += [chain([at(rf, a, zf), p - (0, 0, 1.2)], [r * 0.9, r * 0.68]), pad]
    m = U(out)
    b = m.bounding_box()
    return m ^ box(b[0] - 1, b[3] + 1, b[1] - 1, b[4] + 1, b[2] - 1, z_top - gap)


# ------------------------------------------------------------------ woven walls
def _sector(r, a0, a1, z0, z1):
    """Wedge (pie slice) of radius r between angles a0 and a1 (radians), centred on the wall axis."""
    n = max(2, int(math.ceil((a1 - a0) / 0.2)))
    pts = [(0.0, 0.0)] + [(r * math.cos(a), r * math.sin(a)) for a in np.linspace(a0, a1, n + 1)]
    return Manifold.extrude(CrossSection([pts]), z1 - z0).translate((0, 0, z0))


def woven_wall(R, z0, z1, n_stakes):
    """Woven-reed texture round a round wall of outer radius R: vertical stakes, and horizontal withies
    passing alternately in front of and behind them, rows offset by one stake."""
    seg = config.seg(128)
    h = fdm_pick(1.0, 1.2)
    pitch = h + 0.14
    rows = list(np.arange(z0 + 0.1, z1 - h, pitch))
    ann = lambda ro, za, zb: cyl(0, 0, za, ro, zb - za, seg) - cyl(0, 0, za - 1, R - 0.6, zb - za + 2, seg)
    lo = U([ann(R + 0.15, z, z + h) for z in rows])
    hi = [U([ann(R + 0.45, z, z + h) for z in rows[p::2]]) for p in (0, 1)]
    da = 2 * math.pi / n_stakes
    wedges = [U([_sector(R + 2, j * da, (j + 1) * da, z0 - 1, z1 + 1) for j in range(p, n_stakes, 2)]) for p in (0, 1)]
    weave = U([lo, hi[0] ^ wedges[0], hi[1] ^ wedges[1]])
    sr = fdm_pick(0.55, 0.65)
    stakes = [cyl((R + 0.2) * math.cos(j * da), (R + 0.2) * math.sin(j * da), z0, sr, z1 - z0, config.seg(12))
              for j in range(n_stakes)]
    return U([weave] + stakes)


def living_wall(c, R, z0, z1, n=16, lean=32.0, r=1.0, amp=0.4, skip=None):
    """Living branches woven over a round wall of outer radius R centred on c, from z0 to z1: n shoots lean
    left and n lean right (`lean` degrees off vertical), and at each crossing one passes over the other,
    alternating along every shoot (a plain weave). They stand on root knuckles at the wall foot. Union the
    result with the wall before its openings are cut. skip(a_deg, z) -> True leaves a stretch out, for
    example round a window."""
    k = math.tan(math.radians(lean)) / R                  # radians of turn per mm of height
    hc = math.pi / (n * k)                                # height between crossings along a shoot
    nz = max(8, int(math.ceil((z1 - z0) / (hc / 8.0))) + 1)
    zs = np.linspace(z0, z1, nz)
    out = []
    for i in range(n):
        for s in (-1, 1):
            run = []
            for z in zs:
                a = 2 * math.pi * i / n + s * k * (z - z0)
                rr = R + 0.15 + s * amp * math.cos(math.pi * (z - z0) / hc)
                if skip is not None and skip(math.degrees(a), float(z)):
                    if len(run) > 1:
                        out.append(chain(run, r, config.seg(16)))
                    run = []
                    continue
                run.append((c[0] + rr * math.cos(a), c[1] + rr * math.sin(a), float(z)))
            if len(run) > 1:
                out.append(chain(run, r, config.seg(16)))
        a = 2 * math.pi * i / n
        if skip is None or not skip(math.degrees(a), z0):
            out.append(Manifold.sphere(1.0, config.seg(16)).scale((2.0, 2.0, 1.2)).translate(
                (c[0] + (R + 0.6) * math.cos(a), c[1] + (R + 0.6) * math.sin(a), z0 - 0.2)))
    return U(out)


# ------------------------------------------------------------------ leaves and leaf roofs
def leaf(p, yaw, tilt, size, t=None):
    """One leaf: an elliptic plate t thick (1.0 mm resin, 1.3 mm FDM) with square edges (a lens-shaped
    leaf thins to nothing at its rim) and a low dome on top, pitched up by tilt degrees towards its tip
    so no face looks straight down."""
    t = t or fdm_pick(1.0, 1.3)
    sg = config.seg(20)
    plate = cyl(0, 0, -t / 2, 1.0, t, sg).scale((size, size * 0.48, 1.0))
    dome = Manifold.sphere(1.0, config.seg(16)).scale((size * 0.8, size * 0.32, 0.35)).translate((0, 0, t / 2 - 0.1))
    lf = U([plate, dome]).translate((size * 0.85, 0, 0))
    return lf.rotate((0, -tilt, yaw)).translate(tuple(p))


def leaf_plate(R, p, L, W, t):
    """Flat elliptic leaf plate L x W (half-axes) and t thick, with square edges, laid in the frame whose
    columns R are (length, width, normal), centred on point p (half sunk when p is on a surface)."""
    lf = Manifold.cylinder(t, 1.0, 1.0, config.seg(16)).scale((L, W, 1.0)).translate((0, 0, -t / 2))
    return lf.transform(np.hstack([R, np.asarray(p, float).reshape(3, 1)]))


def leaf_spray(p, d, rng, n=5, size=1.9):
    """Leaves round a branch point p, fanned about azimuth d: flattened ellipsoids 1.0 mm (resin) / 1.2 mm
    (FDM) thick, tilted so no face looks straight down."""
    t = fdm_pick(1.0, 1.2)
    out = []
    for k in range(n):
        a = float(d + rng.uniform(-70, 70))
        tilt = float(rng.uniform(25, 40))
        off = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0]) * size * 0.9
        lf = Manifold.sphere(1.0, config.seg(16)).scale((size, size * 0.5, t / 2))
        out.append(lf.rotate((0, -tilt, a)).translate(tuple(np.asarray(p, float) + off + (0, 0, rng.uniform(-0.5, 0.8)))))
    return U(out)


def leaf_shingle(p, d, n, L, W, t, lift=8.0):
    """Pointed leaf shingle lying on a surface: base at p, tip pointing along unit d (down-slope), face
    normal n. Tip lifted by `lift` degrees off the surface; a raised midrib on top."""
    sg = config.seg(16)
    blade = Manifold.batch_hull([cyl(0, 0, -t / 2, 1.0, t, sg).scale((L * 0.42, W / 2, 1.0)).translate((L * 0.45, 0, 0)),
                                 Manifold.sphere(t / 2, config.seg(12)).translate((L, 0, 0))])
    rib = rod((0.6, 0, t / 2 - 0.15), (L * 0.85, 0, t / 2 - 0.15), fdm_pick(0.35, 0.5), config.seg(8))
    lf = U([blade, rib]).rotate((0, -lift, 0))
    d = np.asarray(d, float)
    n = np.asarray(n, float)
    y = np.cross(n, d)
    M = np.hstack([np.stack([d, y, n], 1), np.asarray(p, float).reshape(3, 1)])
    return lf.transform(M)


def leaf_shingle_cone(r_e, z_of_r, rng, pitch=45.0, L=6.2, W=3.8, t=None, row=3.3, r_min=5.0):
    """Overlapping rows of leaf shingles for a conical roof on the Z axis, from the eave (radius r_e) up to
    radius r_min. z_of_r(r): height of the cone's outer face; pitch: its slope in degrees; row: spacing of
    the rows down the slope. Alternate rows are offset by half a leaf. Returns a list of solids, sunk 0.25 mm
    into the face; union them with the cone."""
    P = math.radians(pitch)
    t = t or fdm_pick(0.9, 1.3)
    s_len = r_e / math.cos(P)
    leaves, k, s = [], 0, 2.2
    while s < s_len - 4.0:
        r = r_e - (s + L * 0.8) * math.cos(P)
        if r < r_min:
            break
        n = max(5, int(2 * math.pi * r / (W * 0.82)))
        off = 0.5 * (k % 2)
        for j in range(n):
            phi = 2 * math.pi * (j + off + rng.uniform(-0.08, 0.08)) / n
            u = np.array([math.cos(phi), math.sin(phi), 0.0])
            dvec = u * math.cos(P) + np.array([0, 0, -math.sin(P)])
            nvec = u * math.sin(P) + np.array([0, 0, math.cos(P)])
            p = np.array([r * math.cos(phi), r * math.sin(phi), z_of_r(r)]) - 0.25 * nvec
            Lk = L * float(rng.uniform(0.92, 1.08))
            leaves.append(leaf_shingle(p, dvec, nvec, Lk, W * float(rng.uniform(0.92, 1.08)), t))
        s += row
        k += 1
    return leaves
