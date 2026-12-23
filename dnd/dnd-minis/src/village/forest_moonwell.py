"""Forest Treetop Village (#314): Moonwell Shrine (#320, `forest_moonwell`, 2x2).

A sacred pool in a forest glade. A moss plate carries a round pool ringed by fitted rim stones; its
water is a flat slab textured with ripple rings spreading from a drop and a faint wind chop, with the
moon's reflection as a shallow crescent and a few floating leaves. Two living boughs grow from
buttress-rooted feet in the four corners and arch diagonally over the pool, crossing in a lashed knot
from which a crescent-moon charm hangs on a cord; a vine winds round each bough and leaf sprays crowd
the upper curves. Five carved standing stones ring the pool (back, sides and two smaller ones
flanking the open front), each with a crescent and a ring of dots cut into its inward face. A
stepping-stone path runs in from the front edge to a kneeling stone; an offering bowl with fruit
stands by the back stone; toadstools, moss tufts and (resin) leaf litter dress the plate.

One printed piece (solid scenery: figures stand on the plate and the rim stones). Leaf thickness and
the moss and toadstool forms follow forest_small.py (#331, #317, #322). Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import G, D, U, bevel_plate, box, cyl, cyl_y, rod

PH = 2.0                 # moss plate height (top surface)
HP = G - 0.2             # plate half-width (2x2)
R_POOL = 11.5            # water radius
R_RIM = 13.4             # rim-stone ring radius
ZW = PH + 1.4            # water surface
H_ARCH = 46.0            # bough apex above the plate


# ------------------------------------------------------------------ helpers
def _chain(pts, r, seg=None):
    """Rods through a polyline with spheres at the joints. r: one radius or one per point."""
    rs = [r] * len(pts) if np.isscalar(r) else list(r)
    s = seg or config.seg(20)
    return U([Manifold.batch_hull([Manifold.sphere(ra, s).translate(tuple(p)), Manifold.sphere(rb, s).translate(tuple(q))])
              for p, q, ra, rb in zip(pts[:-1], pts[1:], rs[:-1], rs[1:])])


def _toadstool(x, y, z, h, rc, rs=None):
    """Small mushroom: the cap underside rises at 45 degrees from the stalk to the rim."""
    rs = rs if rs is not None else config.r_haft(max(0.5, rc * 0.35))
    rc = max(rc, rs + 0.6)
    rim = h + (rc - rs)
    prof = [(0.0, -0.3), (rs * 1.15, -0.3), (rs, h * 0.5), (rs, h), (rc, rim), (rc, rim + 0.5),
            (rc * 0.8, rim + rc * 0.45), (rc * 0.4, rim + rc * 0.68), (0.0, rim + rc * 0.72)]
    return Manifold.revolve(CrossSection([prof]), config.seg(24)).translate((x, y, z))


def _leaf(p, yaw, tilt, size, t=None):
    """One leaf: an elliptic plate t thick (1.0 mm resin, 1.3 mm FDM) with square edges (a lens-shaped
    leaf thins to nothing at its rim) and a low dome on top, pitched up by tilt degrees towards its tip
    so no face looks straight down."""
    t = t or fdm_pick(1.0, 1.3)
    sg = config.seg(20)
    plate = cyl(0, 0, -t / 2, 1.0, t, sg).scale((size, size * 0.48, 1.0))
    dome = Manifold.sphere(1.0, config.seg(16)).scale((size * 0.8, size * 0.32, 0.35)).translate((0, 0, t / 2 - 0.1))
    lf = U([plate, dome]).translate((size * 0.85, 0, 0))
    return lf.rotate((0, -tilt, yaw)).translate(tuple(p))


def _crescent_pts(r, w0, w1, n=9, a0=55.0, a1=305.0):
    """(x, z, half-width) along a C-shaped arc of radius r opening towards +X, the stroke swelling from
    w0 at the round-ended horns to w1 at the back: a crescent with no knife-edge horns."""
    out = []
    for k in range(n):
        f = k / (n - 1)
        a = math.radians(a0 + (a1 - a0) * f)
        out.append((r * math.cos(a), r * math.sin(a), w0 + (w1 - w0) * math.sin(math.pi * f)))
    return out


def _rock(x, y, z, rx, ry, h, rng, yaw=0.0):
    """Rounded field stone: hull of a few squashed spheres jittered about the box rx x ry x h."""
    s = config.seg(16)
    blobs = []
    for _ in range(5):
        cx, cy = rng.uniform(-0.35, 0.35) * rx, rng.uniform(-0.35, 0.35) * ry
        cz = rng.uniform(0.3, 0.6) * h
        blobs.append(Manifold.sphere(1.0, s).scale((rx * 0.65, ry * 0.65, h * 0.5)).translate((cx, cy, cz)))
    r = Manifold.batch_hull(blobs) ^ box(-2 * rx, 2 * rx, -2 * ry, 2 * ry, 0.0, 2 * h)
    return r.rotate((0, 0, yaw)).translate((x, y, z))


def _keep(x, y, r, keep_out):
    return all(math.hypot(x - a, y - b) > c + r for a, b, c in keep_out) and abs(x) < HP - r - 0.8 and abs(y) < HP - r - 0.8


def _moss_plate(rng, keep_out):
    """2x2 plate with a 45-degree top bevel, moss tufts and (resin) fallen leaves, keeping clear of keep_out
    discs [(x, y, r)]."""
    plate = bevel_plate(-HP, HP, -HP, HP, PH, 0.6)
    tufts, leaves = [], []
    for _ in range(300):
        x, y = rng.uniform(-HP, HP, 2)
        r = float(rng.uniform(1.0, 2.2))
        if _keep(x, y, r, keep_out):
            tufts.append(Manifold.sphere(r, config.seg(16)).scale((1.0, 1.0, 0.45)).translate((x, y, PH - 0.1)))
        if len(tufts) >= 34:
            break
    if not config.FDM:
        for _ in range(300):
            x, y = rng.uniform(-HP, HP, 2)
            if _keep(x, y, 1.8, keep_out):
                a = float(rng.uniform(0, 180))
                leaves.append(Manifold.sphere(1.0, config.seg(16)).scale((1.7, 0.85, 0.35)).rotate((0, 0, a))
                              .translate((x, y, PH - 0.05)))
            if len(leaves) >= 22:
                break
    return U([plate] + tufts + leaves)


# ------------------------------------------------------------------ pool
def _pool(rng):
    """Water slab (top at ZW) with ripple rings spreading from a drop, a light wind chop, a shallow
    crescent moon reflection and floating leaves; ringed by fitted rim stones standing 2-3 mm above it."""
    sg = config.seg(96)
    water = cyl(0, 0, PH - 0.3, R_RIM, ZW - PH + 0.3, sg)
    # ripple rings round the drop point: raised round-topped rings (resin 0.7 wide, FDM 1.2)
    dx, dy = 3.0, 2.0
    rw = fdm_pick(0.7, 1.2)
    rh = fdm_pick(0.25, 0.35)
    rings = []
    for k, rr in enumerate((1.6, 3.6, 5.8, 8.2)):
        ring = cyl(dx, dy, ZW - 0.1, rr + rw / 2, rh + 0.1 - 0.05 * k, sg) - cyl(dx, dy, ZW - 1, rr - rw / 2, 3, sg)
        rings.append(ring ^ cyl(0, 0, ZW - 1, R_POOL - 0.6, 3, sg))
    drop = Manifold.sphere(fdm_pick(0.55, 0.7), config.seg(16)).translate((dx, dy, ZW + 0.1))
    # wind chop: a few short low swells on the far side of the pool
    chop = []
    for _ in range(40):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(4.0, R_POOL - 1.5)
        x, y = r * math.cos(a), r * math.sin(a)
        if math.hypot(x - dx, y - dy) < 9.5:
            continue
        chop.append(Manifold.sphere(1.0, config.seg(12)).scale((1.8, fdm_pick(0.5, 0.7), 0.25)).rotate((0, 0, 25.0))
                    .translate((x, y, ZW - 0.05)))
        if len(chop) >= 12:
            break
    # the moon's reflection: a crescent sunk 0.3 mm (resin) / 0.5 mm (FDM)
    mx, my, mr = -5.0, -3.0, 3.2
    cd = fdm_pick(0.3, 0.5)
    crescent = cyl(mx, my, ZW - cd, mr, 2, config.seg(48)) - cyl(mx + 1.4, my + 0.9, ZW - 2, mr * 0.85, 4, config.seg(48))
    water = D(U([water] + rings + chop + [drop]), [crescent])
    floats = []
    for (x, y, a) in ((6.5, -6.5, 30.0), (-7.5, 5.0, 120.0), (-1.0, 8.2, 75.0)):
        floats.append(_leaf((x, y, ZW - 0.2), a, 0.0, 1.9))
    # rim stones: a ring of rounded stones, each wedge-shaped round the circle, touching its neighbours
    stones = []
    n = 18
    for k in range(n):
        a = 2 * math.pi * (k + rng.uniform(-0.12, 0.12)) / n
        r = R_RIM + rng.uniform(-0.2, 0.3)
        h = float(rng.uniform(2.4, 3.4))
        st = _rock(0, 0, 0, rng.uniform(2.6, 3.0), rng.uniform(1.9, 2.3), h + ZW - PH, rng)
        stones.append(st.rotate((0, 0, math.degrees(a) + 90.0)).translate((r * math.cos(a), r * math.sin(a), PH - 0.3)))
    # mossy cushions on a few rim stones
    for k in (2, 7, 12, 15):
        a = 2 * math.pi * k / n
        stones.append(Manifold.sphere(1.0, config.seg(16)).scale((1.6, 1.3, 0.6))
                      .translate((R_RIM * math.cos(a), R_RIM * math.sin(a), ZW + 2.2)))
    return U([water] + rings + floats + stones)


# ------------------------------------------------------------------ standing stones
def _glyphs(h, wide, depth):
    """Cuts for the carved face of a standing stone of height h, with the face plane at y = 0 and the
    stone behind it (+Y): a crescent moon high up and a ring of six dots under it, cut depth mm in."""
    cw = fdm_pick(0.8, 1.2)                  # crescent stroke width at its widest
    zc = h * 0.66
    r = min(2.2, wide * 0.36)
    cuts = []
    pts = _crescent_pts(r * 0.75, cw * 0.4, cw * 0.75)
    blobs = [[Manifold.sphere(w, config.seg(12)).translate((x, yy, zc + z)) for yy in (depth - w, -4.0)] for x, z, w in pts]
    for a, b in zip(blobs[:-1], blobs[1:]):
        cuts.append(Manifold.batch_hull(a + b))
    dr = fdm_pick(0.45, 0.6)
    for k in range(6):
        a = 2 * math.pi * k / 6
        cuts.append(Manifold.sphere(dr, config.seg(12)).translate((1.5 * math.cos(a), depth - dr, zc - 4.8 + 1.5 * math.sin(a))))
    return cuts


def _standing_stone(x, y, h, wide, deep, rng, face_deg):
    """Tapered menhir standing on the plate at (x, y), its carved face turned to face_deg (the direction
    its face looks, degrees from +X). Built from stacked jittered slices hulled pairwise, with a sloped,
    rounded top, a sunk base of packing stones and a moss cushion at the foot."""
    s = config.seg(16)
    slices = []
    for k, f in enumerate((0.0, 0.3, 0.62, 0.85, 1.0)):
        w = wide * (1.0 - 0.28 * f) * rng.uniform(0.95, 1.05)
        dd = deep * (1.0 - 0.2 * f)
        z = h * f
        ox = rng.uniform(-0.3, 0.3)
        if f == 1.0:      # tip: a rounded, sloped crown
            slices.append(Manifold.sphere(1.0, s).scale((w * 0.42, dd * 0.42, 1.2)).translate((ox + w * 0.15, 0, z - 1.2)))
        else:
            slices.append(Manifold.sphere(1.0, s).scale((w / 2, dd / 2, 0.8)).translate((ox, 0, max(z, 0.8))))
    body = U([Manifold.batch_hull([a, b]) for a, b in zip(slices[:-1], slices[1:])]) ^ box(-20, 20, -20, 20, 0, h + 5)
    # glyphs on the -Y face (the stone's front, before turning)
    body = D(body, [c.translate((0, -deep * 0.44, 0)) for c in _glyphs(h, wide, fdm_min(0.5, 0.7))])
    # lichen patches standing 0.3 mm proud on the back
    lich = [Manifold.sphere(1.0, config.seg(12)).scale((1.2, 0.5, 0.9)).translate((rng.uniform(-1, 1) * wide * 0.25, deep * 0.4, z))
            for z in rng.uniform(0.25, 0.75, 3) * h]
    foot = [_rock(sx * wide * 0.55, sy * deep * 0.5, PH - 0.4, 1.4, 1.1, 1.6, rng, yaw=float(rng.uniform(0, 180)))
            .translate((0, 0, -PH + 0.4)) for sx, sy in ((-1, -0.6), (1, 0.4), (0.2, 1.0))]
    moss = Manifold.sphere(1.0, s).scale((wide * 0.55, deep * 0.6, 0.7)).translate((0.0, deep * 0.35, 0.2))
    st = U([body] + lich + foot + [moss])
    return st.rotate((0, 0, face_deg + 90.0)).translate((x, y, PH - 0.3))


# ------------------------------------------------------------------ living boughs
def _bough_path(a, b, n=22):
    """Points of an arch from foot a = (x, y) to foot b, rising to H_ARCH at mid-span; the legs rise
    steeply (sin^0.7) so the crown stays broad over the pool."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    pts = []
    for t in np.linspace(0.0, 1.0, n):
        xy = a + (b - a) * t
        z = PH + H_ARCH * math.sin(math.pi * t) ** 0.7
        pts.append((xy[0], xy[1], z))
    return pts


def _bough(a, b, rng, phase=0.0):
    """Living bough arching from foot a to foot b: a tapered barked limb (radius 3.0 mm at the feet,
    1.7 mm at the crown) with knots, a winding vine, buttress roots at both feet and leaf sprays on the
    upper curve. Returns (bough, path)."""
    pts = _bough_path(a, b)
    n = len(pts)
    rs = [1.7 + 1.3 * abs(2 * k / (n - 1) - 1) ** 1.6 for k in range(n)]
    limb = _chain(pts, rs, config.seg(24))
    parts = [limb]
    # flared foot at each end
    for p, sgn in ((pts[0], 1), (pts[-1], -1)):
        parts.append(cyl(p[0], p[1], PH - 0.3, 4.6, 4.5, config.seg(32), r2=3.0))
    # bark ridges: thin chains offset round the limb
    rr = config.r_haft(0.5)
    P = np.asarray(pts)
    for j in range(6):
        ang = 2 * math.pi * j / 6 + rng.uniform(-0.2, 0.2)
        k0, k1 = int(rng.integers(0, 3)), n - 1 - int(rng.integers(0, 3))
        rp = []
        for k in range(k0, k1 + 1):
            tng = P[min(k + 1, n - 1)] - P[max(k - 1, 0)]
            tng /= np.linalg.norm(tng)
            side = np.cross(tng, (0, 0, 1.0))
            side = side / (np.linalg.norm(side) + 1e-9)
            up = np.cross(side, tng)
            off = (rs[k] + 0.35 - rr) * (math.cos(ang) * side + math.sin(ang) * up)
            rp.append(tuple(P[k] + off))
        # split into the two legs so no ridge runs over the crown knot
        mid = n // 2 - k0
        for seg_ in (rp[:mid - 1], rp[mid + 1:]):
            if len(seg_) > 3:
                parts.append(_chain(seg_, rr, config.seg(12)))
    # knots
    for k in (4, n - 6):
        parts.append(Manifold.sphere(rs[k] * 0.55, config.seg(16)).translate(tuple(P[k] + (0, 0, rs[k] * 0.7))))
    # vine: a helix round the limb, rising from one foot to the crown
    vr = config.r_haft(0.55)
    vine = []
    for k in range(1, n // 2 + 2):
        tng = P[min(k + 1, n - 1)] - P[k - 1]
        tng /= np.linalg.norm(tng)
        side = np.cross(tng, (0, 0, 1.0))
        side = side / (np.linalg.norm(side) + 1e-9)
        up = np.cross(side, tng)
        ang = phase + k * 1.1
        vine.append(tuple(P[k] + (rs[k] + vr * 0.6) * (math.cos(ang) * side + math.sin(ang) * up)))
    parts.append(_chain(vine, vr, config.seg(12)))
    # leaf canopy on the upper curve (above 55% of the apex): leafy twigs forking off both flanks of
    # the limb, and sprays of leaves pitched up 25-42 degrees round the limb itself
    leaves = []
    tr = config.r_haft(0.6)
    for k in range(2, n - 2):
        if P[k][2] < PH + 0.55 * H_ARCH:
            continue
        tng = P[k + 1] - P[k - 1]
        tng /= np.linalg.norm(tng)
        side = np.cross(tng, (0, 0, 1.0))
        side = side / (np.linalg.norm(side) + 1e-9)
        for _ in range(3):
            yaw = float(rng.uniform(0, 360))
            p = P[k] + np.array([0, 0, rs[k] * 0.5])
            leaves.append(_leaf(p, yaw, float(rng.uniform(25, 42)), float(rng.uniform(2.2, 3.0))))
        if k % 2 == 0:
            sgn = 1 if (k // 2) % 2 else -1
            tip = P[k] + sgn * side * rng.uniform(5.0, 6.5) + np.array([0, 0, rng.uniform(1.5, 3.0)])
            leaves.append(_chain([tuple(P[k]), tuple((P[k] + tip) / 2 + np.array([0, 0, 0.6])), tuple(tip)], tr, config.seg(12)))
            ya = math.degrees(math.atan2(side[1] * sgn, side[0] * sgn))
            for da in (-55.0, -15.0, 25.0, 65.0):
                leaves.append(_leaf(tip, ya + da + float(rng.uniform(-10, 10)), float(rng.uniform(25, 40)),
                                    float(rng.uniform(2.4, 3.2))))
    parts += leaves
    # buttress roots at both feet, spreading away from the arch
    for p, q in ((P[0], P[3]), (P[-1], P[-4])):
        away = math.degrees(math.atan2(p[1] - q[1], p[0] - q[0]))
        for da in (-75.0, -20.0, 35.0, 95.0):
            ang = math.radians(away + da + rng.uniform(-10, 10))
            c, s_ = math.cos(ang), math.sin(ang)
            L = rng.uniform(3.5, 5.0)
            inner = Manifold.sphere(1.8, config.seg(16)).translate((p[0] + 2.6 * c, p[1] + 2.6 * s_, PH + 3.6))
            mid = Manifold.sphere(1.0, config.seg(16)).scale((1.8, 1.8, 1.2)).translate((p[0] + (2.6 + 0.45 * L) * c, p[1] + (2.6 + 0.45 * L) * s_, PH + 1.0))
            tip = Manifold.sphere(1.0, config.seg(16)).scale((1.2, 1.2, 0.7)).translate((p[0] + (2.6 + L) * c, p[1] + (2.6 + L) * s_, PH - 0.1))
            parts += [Manifold.batch_hull([inner, mid]), Manifold.batch_hull([mid, tip])]
    return U(parts), pts


def _moon_charm(z_top):
    """Charm hung from the crown knot: a cord, a binding bead and a crescent moon disc 1.2 mm (resin) /
    1.6 mm (FDM) thick, standing on edge so it reads from the front."""
    t = fdm_pick(1.2, 1.6)
    L = 7.5
    cord = rod((0, 0, z_top + 0.5), (0, 0, z_top - L), config.r_haft(0.45))
    bead = Manifold.sphere(fdm_pick(0.8, 0.9), config.seg(16)).translate((0, 0, z_top - L))
    r = 3.2
    zc = z_top - L - r + 0.6
    discs = [cyl_y(x, zc + z, w, -t / 2, t / 2, config.seg(20)) for x, z, w in _crescent_pts(r - 1.0, fdm_pick(0.6, 0.75), fdm_pick(1.1, 1.3))]
    cres = U([Manifold.batch_hull([a, b]) for a, b in zip(discs[:-1], discs[1:])])
    # small star bead below the moon's lower horn
    star = Manifold.sphere(fdm_pick(0.7, 0.85), config.seg(16)).translate((-0.6, 0, zc - r - 0.2))
    tie = rod((-0.6, 0, zc - r + 0.6), (-0.6, 0, zc - r - 0.2), config.r_haft(0.4))
    return U([cord, bead, cres, star, tie])


# ------------------------------------------------------------------ dressing
def _offering_bowl(x, y, rng):
    """Low stone bowl on a stubby foot, heaped with fruit (three berries and an apple with a stalk)."""
    sg = config.seg(32)
    wt = fdm_pick(0.8, 1.2)
    foot = cyl(x, y, PH - 0.2, 1.8, 1.4, sg, r2=1.4)
    outer = Manifold.sphere(1.0, sg).scale((3.4, 3.4, 2.4)).translate((x, y, PH + 3.4))
    bowl = (outer ^ box(x - 4, x + 4, y - 4, y + 4, PH + 1.0, PH + 3.4)) - cyl(x, y, PH + 2.3, 3.4 - wt, 3, sg)
    rim = cyl(x, y, PH + 3.0, 3.45, 0.6, sg) - cyl(x, y, PH + 2.0, 3.4 - wt, 3, sg)
    fruit = [Manifold.sphere(1.3, config.seg(20)).translate((x + 0.4, y - 0.3, PH + 3.4))]
    fruit.append(rod((x + 0.4, y - 0.3, PH + 4.4), (x + 0.6, y - 0.2, PH + 5.4), config.r_haft(0.35)))
    for k in range(3):
        a = 2 * math.pi * k / 3 + 0.6
        fruit.append(Manifold.sphere(fdm_pick(0.75, 0.85), config.seg(16)).translate((x + 1.7 * math.cos(a), y + 1.7 * math.sin(a), PH + 3.0)))
    return U([foot, bowl, rim] + fruit)


def _stepping_path(rng):
    """Flat stepping stones from the front edge to a broad kneeling stone at the rim."""
    out = []
    for (x, y, rx, ry, yaw) in ((0.8, -23.0, 2.8, 2.0, 15.0), (-0.9, -19.6, 2.6, 2.0, -20.0), (0.5, -16.6, 3.4, 1.7, 5.0)):
        out.append(_rock(x, y, PH - 0.3, rx, ry, 1.1, rng, yaw=yaw))
    return U(out)


# ------------------------------------------------------------------ Moonwell Shrine (#320)
def forest_moonwell(seed=320):
    """Moonwell Shrine (2x2). Pieces: base (one print; solid scenery)."""
    rng = np.random.default_rng(seed)
    feet = [(-18.5, -18.5), (18.5, 18.5), (18.5, -18.5), (-18.5, 18.5)]
    b1, p1 = _bough(feet[0], feet[1], rng, phase=0.0)
    b2, p2 = _bough(feet[2], feet[3], rng, phase=2.0)
    z_apex = PH + H_ARCH
    knot = [Manifold.sphere(2.6, config.seg(24)).scale((1.0, 1.0, 0.8)).translate((0, 0, z_apex)),
            cyl(0, 0, z_apex - 1.0, 2.75, 2.0, config.seg(24))]                       # lashing band
    if not config.FDM:
        knot += [cyl(0, 0, z, 2.85, 0.45, config.seg(24)) for z in (z_apex - 0.7, z_apex + 0.25)]
    charm = _moon_charm(z_apex - 1.6)

    # standing stones: back, two sides, and two smaller ones flanking the open front
    stones_at = [(0.0, 20.5, 20.0, 6.2, 3.8), (20.8, 1.0, 17.0, 5.6, 3.6), (-20.8, -1.0, 18.5, 5.8, 3.6),
                 (-8.5, -20.6, 11.0, 4.4, 3.2), (8.5, -20.6, 12.5, 4.6, 3.2)]
    stones = []
    for x, y, h, w, dpt in stones_at:
        face = math.degrees(math.atan2(-y, -x))
        stones.append(_standing_stone(x, y, h, w, dpt, rng, face))

    pool = _pool(rng)
    path = _stepping_path(rng)
    bowl = _offering_bowl(-7.0, 18.0, rng)
    shrooms = [_toadstool(12.0, 21.0, PH - 0.2, 2.2, 1.6), _toadstool(14.3, 22.3, PH - 0.2, 1.5, 1.1),
               _toadstool(-21.5, 9.5, PH - 0.2, 2.0, 1.4), _toadstool(22.3, -9.5, PH - 0.2, 1.8, 1.3),
               _toadstool(-13.5, -22.5, PH - 0.2, 1.6, 1.2)]
    keep_out = [(0, 0, R_RIM + 3.0)] + [(x, y, 5.0) for x, y in feet] + [(x, y, w * 0.6 + 1.0) for x, y, _, w, _ in stones_at]
    keep_out += [(0.0, -20.0, 4.5), (-7.0, 18.0, 4.0)] + [(12.5, 21.5, 2.5), (-21.5, 9.5, 2.0), (22.3, -9.5, 2.0), (-13.5, -22.5, 2.0)]
    plate = _moss_plate(rng, keep_out)
    hx = G - 0.05
    base = U([plate, pool, path, bowl, b1, b2] + knot + [charm] + stones + shrooms) ^ box(-hx, hx, -hx, hx, -1, 100)
    return {"base": base}


FOREST_MOONWELL = {
    "forest_moonwell": ("Moonwell Shrine", (2, 2), forest_moonwell),
}
