"""Terrain base-plate kit for the village sets (#12): water, snow, sand, moss, raked gravel and rock faces.

terrain_plate(kind, nx, ny, rng, key) makes a plate for nx x ny grid squares (G = 25.4 mm) and engraves the
model key underneath. The builders it calls can also be used directly, with their own sizes and keep-outs:

water_plate      ripple rings and ridges; deep: outlines where the water lies 1 mm lower (channel_outline)
snow_plate       low drifts, wind-carved sastrugi, snow-capped boulders
sand_plate       wind ripples in chosen boxes; ripple_plate: slanting broken ripples and pebbles
moss_plate       moss tufts and (resin) fallen leaves
gravel_plate     raked gravel, with rings raked round the features (rake_cuts for other plate shapes)
rock_face        vertical rock face for cliff-cut buildings (crag, rock_face_ops for use in a larger SDF)
engrave_key      the model key, cut 0.4 mm into the underside, reading correctly from below
engraved         wraps a BUILDINGS table so that every ground piece without a key gets one where it fits

Every plate has a flat underside at z = 0 and a 45-degree top bevel. Units mm, Z up, front = -Y."""
import functools
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Displace, Ellipsoid, Noise3, field_from_ops, rot_matrix
from village.vkit import G, D, U, bevel_plate, box, cyl

WATER = 2.4        # water surface height
SNOW = 2.0         # plate tops
SAND = 2.0
MOSS = 2.0
GRAVEL = 3.2
STEP = 1.0         # depth step of deep water
ENGRAVED = set()   # keys cut by engrave_key; build_village.py measures those pieces above the engraving
MIN_EM = 1.8       # smallest letters (font em, mm) for an engraved key
PLAIN = {}         # (key, piece): the piece before engraved() cut its key, for the wall-thickness check
INSET = 0.2        # plates stop this far inside the grid line on each side
TOP = {"water": WATER, "snow": SNOW, "sand": SAND, "moss": MOSS, "gravel": GRAVEL}


# ------------------------------------------------------------------ water
def channel_outline(xc, width, y0, y1, bend=2.0, n=24):
    """Plan outline of a winding channel running along Y from y0 to y1, centred on xc."""
    ys = np.linspace(y0, y1, n)
    mid = [xc + bend * math.sin(1.5 * math.pi * (y - y0) / (y1 - y0)) for y in ys]
    half = [width / 2 * (1.0 + 0.12 * math.sin(2.6 * math.pi * (y - y0) / (y1 - y0) + 0.8)) for y in ys]
    return [(m + h, float(y)) for m, h, y in zip(mid, half, ys)] + \
        [(m - h, float(y)) for m, h, y in zip(mid[::-1], half[::-1], ys[::-1])]


def _deep_water(deep, hx, hy, rng, rw, rh):
    """(cut, ripples) for deep-water outlines: a cut STEP deep whose side falls in three shelves (about 45
    degrees), and current lines on its floor."""
    cs = CrossSection([list(map(tuple, o)) for o in deep])
    k = 3
    cut = U([Manifold.extrude(cs.offset(-STEP * i / k, JoinType.Round), 5.0).translate((0, 0, WATER - STEP * (i + 1) / k))
             for i in range(k)])
    floor = cs.offset(-STEP - rw, JoinType.Round)
    x0, y0, x1, y1 = cs.bounds()
    x0, x1, y0, y1 = max(x0, -hx), min(x1, hx), max(y0, -hy), min(y1, hy)
    lines = []
    n = max(3, int((x1 - x0) * (y1 - y0) / 25.0))
    for i in range(n):
        ln = rng.uniform(4, 8)
        x, y = rng.uniform(x0, x1), y0 + (i + rng.uniform(0.2, 0.8)) / n * (y1 - y0)
        lines.append(Manifold.cylinder(ln, rw / 2, rw / 2, 12).translate((0, 0, -ln / 2)).rotate((90, 0, 0))
                     .scale((1, 1, rh / (rw / 2))).rotate((0, 0, float(rng.uniform(-15, 15))))
                     .translate((x, y, WATER - STEP - 0.05)))
    inside = Manifold.extrude(floor, 10.0) ^ box(-hx + 0.8, hx - 0.8, -hy + 0.8, hy - 0.8, 0, 10)
    return cut, U([m for m in lines if (m - inside).is_empty()])       # whole lines only


def water_plate(nx, ny, rng, piles=(), bank=None, deep=()):
    """Water base plate of nx x ny grid squares, surface at WATER: bevelled plate, ripple rings
    round each pile (plan points, radius r) and drifting ripple ridges. bank: (x, y, rx, ry) mud bank
    raised above the water. deep: plan outlines [(x, y), ...] inside which the water lies STEP (1 mm)
    lower; keep pads, reeds and piles off them."""
    hx, hy = nx * G / 2 - INSET, ny * G / 2 - INSET
    plate = bevel_plate(-hx, hx, -hy, hy, WATER)
    rh = fdm_min(0.25, 0.45)
    rw = fdm_min(0.7, 1.1)
    adds = []
    for (px, py, pr) in piles:
        for k, dr in enumerate((1.6, 3.4)):
            r0 = pr + dr + rng.uniform(-0.2, 0.2)
            adds.append(cyl(px, py, WATER - 0.1, r0 + rw / 2, rh + 0.1, config.seg(48))
                        - cyl(px, py, WATER - 1, r0 - rw / 2, 3, config.seg(48)))
    for _ in range(int(nx * ny * 3)):
        ln = rng.uniform(5, 11)
        x, y = rng.uniform(-hx + 6, hx - 6), rng.uniform(-hy + 6, hy - 6)
        adds.append(Manifold.cylinder(ln, rw / 2, rw / 2, 12).rotate((0, 90, 0)).scale((1, 1, rh / (rw / 2)))
                    .translate((-ln / 2, 0, 0)).rotate((0, 0, float(rng.uniform(-25, 25))))
                    .translate((x, y, WATER - 0.05)))
    if deep:       # a ripple cut by the edge of the deep water would leave slivers: leave it out whole
        over = Manifold.extrude(CrossSection([list(map(tuple, o)) for o in deep]).offset(0.5, JoinType.Round), 10.0)
        adds = [m for m in adds if (m ^ over).is_empty()]
    ripples = U(adds) ^ box(-hx + 0.8, hx - 0.8, -hy + 0.8, hy - 0.8, 0, 10)
    parts = [plate, ripples]
    if bank is not None:
        bx, by, rx, ry = bank
        lumps = [Manifold.sphere(1.0, config.seg(48)).scale((rx, ry, 2.6)).translate((bx, by, WATER - 0.4))]
        for _ in range(7):
            a = rng.uniform(0, 2 * math.pi)
            lumps.append(Manifold.sphere(1.0, config.seg(32)).scale((rx * 0.45, ry * 0.45, rng.uniform(1.4, 2.2)))
                         .translate((bx + rx * 0.6 * math.cos(a), by + ry * 0.6 * math.sin(a), WATER - 0.3)))
        mud = U(lumps) ^ box(-hx, hx, -hy, hy, 0.5, 20)
        if not config.FDM:  # footprints / pocks in the mud
            pocks = [Manifold.sphere(0.6, 12).scale((1.4, 1, 0.6)).translate((bx + rng.uniform(-rx, rx) * 0.6,
                     by + rng.uniform(-ry, ry) * 0.6, WATER + 1.6)) for _ in range(8)]
            mud = D(mud, pocks)
        parts.append(mud)
    if not deep:
        return U(parts)
    cut, lines = _deep_water(deep, hx, hy, rng.spawn(1)[0], rw, rh)
    return U([D(U(parts), [cut]), lines])


# ------------------------------------------------------------------ snow
def _plate_boulder(x, y, r, zg, rng):
    """Low lumpy boulder bedded in the plate: a hull of jittered flattened spheres."""
    pts = [Manifold.sphere(r * rng.uniform(0.55, 0.8), config.seg(20)).scale((1, 1, 0.6)).translate(
        (x + o[0], y + o[1], zg + 0.2 + o[2] * 0.5)) for o in rng.normal(0, r * 0.3, (5, 3))]
    return Manifold.batch_hull(pts) ^ box(x - 3 * r, x + 3 * r, y - 3 * r, y + 3 * r, zg - 0.5, 100)


def snow_plate(hp, rng, keep_out, drifts=4, rocks=3, hy=None):
    """Snow plate of half-size hp (z 0..SNOW; hy: half-size along Y if not square) with low drifts,
    wind-carved sastrugi and snow-capped boulders, all kept off keep_out (a Manifold)."""
    hx, hy = hp, hy or hp
    parts = [bevel_plate(-hx, hx, -hy, hy, SNOW, 0.6)]
    placed = 0
    for _ in range(drifts):
        a, b, c = rng.uniform(4, 7), rng.uniform(2.5, 4), rng.uniform(0.8, 1.4)
        for _t in range(100):
            x = rng.uniform(-hx + 0.8 + a, hx - 0.8 - a)
            y = rng.uniform(-hy + 0.8 + a, hy - 0.8 - a)
            m = Manifold.sphere(1, config.seg(32)).scale((a, b, c)).rotate((0, 0, rng.uniform(0, 180))).translate((x, y, SNOW - 0.2))
            if (m ^ keep_out).is_empty():
                parts.append(m)
                break
    wind = rng.uniform(0, 180)
    w = fdm_min(0.8, 1.0)
    sph = Manifold.sphere(1.0, config.seg(12))
    n_s = int(rng.integers(6, 11))
    for _ in range(n_s * 6):
        if n_s <= 0:
            break
        L = rng.uniform(3, 6)
        x, y = rng.uniform(-hx + 3, hx - 3), rng.uniform(-hy + 3, hy - 3)
        ang = math.radians(wind + rng.uniform(-15, 15))
        dx, dy = math.cos(ang) * (L / 2 - w / 2), math.sin(ang) * (L / 2 - w / 2)
        e = sph.scale((w / 2, w / 2, fdm_pick(0.4, 0.9)))
        r = Manifold.batch_hull([e.translate((x - dx, y - dy, SNOW - 0.1)), e.translate((x + dx, y + dy, SNOW - 0.1))])
        if (r ^ keep_out).is_empty():
            parts.append(r)
            n_s -= 1
    placed = 0
    for _ in range(rocks * 60):
        if placed >= rocks:
            break
        rr = rng.uniform(1.6, 2.4)
        x, y = rng.uniform(-hx + 4, hx - 4), rng.uniform(-hy + 4, hy - 4)
        rock = _plate_boulder(x, y, rr, SNOW, rng)
        if rock.is_empty() or not (rock ^ keep_out).is_empty():
            continue
        parts.append(rock)
        cap = Manifold.sphere(1.0, config.seg(20)).scale((rr * 0.7, rr * 0.7, rr * 0.4 * 0.7)).translate((x, y, SNOW + rr * 0.35))
        parts.append(cap)
        placed += 1
    return U(parts)


# ------------------------------------------------------------------ sand
def sand_plate(x0, x1, y0, y1, rng, keep=(), rip_boxes=(), pitch=2.4):
    """Sand plate (45-degree top bevel) with wind ripples inside rip_boxes [(x0, x1, y0, y1)], kept clear
    of keep discs [(x, y, r)]."""
    plate = bevel_plate(x0, x1, y0, y1, SAND, 0.6)
    s = config.seg(12)
    nub = Manifold.sphere(0.9, s).scale((1.0, 1.0, 0.45))
    rid = []
    for bx0, bx1, by0, by1 in rip_boxes:
        horiz = (bx1 - bx0) >= (by1 - by0)
        a0, a1, b0, b1 = (bx0, bx1, by0, by1) if horiz else (by0, by1, bx0, bx1)
        for b in np.arange(b0 + 1.0, b1 - 0.7, pitch):
            ph, amp = rng.uniform(0, 2 * math.pi), rng.uniform(0.3, 0.6)
            us = np.arange(a0 - 1.0, a1 + 1.01, 2.0)
            pts = []
            for u in us:
                v = b + amp * math.sin(u * 0.35 + ph)
                pts.append((u, v, SAND - 0.05) if horiz else (v, u, SAND - 0.05))
            seg_ = [Manifold.batch_hull([nub.translate(p), nub.translate(q)]) for p, q in zip(pts[:-1], pts[1:])
                    if all(math.hypot((p[0] + q[0]) / 2 - kx, (p[1] + q[1]) / 2 - ky) > kr + 1.2 for kx, ky, kr in keep)]
            rid.append(U(seg_) ^ box(bx0, bx1, by0, by1, 0, SAND + 2))
    return U([plate, U(rid)])


def _dash_ripples(hp, rng, keep_out):
    """Wind ripples: wavy two-tier dashes (1.6 mm wide x 0.3 mm, then 0.8 x 0.25 on top) running across
    the plate at a slant, broken into short runs; a run that would cross keep_out (a Manifold) or the
    plate edge is left out whole, so no run is trimmed to a sliver."""
    runs = []
    pitch = 4.6
    xs = np.linspace(-hp * 1.5, hp * 1.5, 121)
    inner = box(-hp + 0.9, hp - 0.9, -hp + 0.9, hp - 0.9, -1, 10)
    for y0 in np.arange(-hp * 1.5, hp * 1.5, pitch):
        a, lam, ph = rng.uniform(0.6, 1.2), rng.uniform(14, 22), rng.uniform(0, 2 * math.pi)
        yc = y0 + a * np.sin(2 * math.pi * xs / lam + ph)
        i = int(rng.integers(0, 4))
        while i < len(xs) - 3:
            n = int(rng.integers(6, 12))
            sx, sy = xs[i:i + n], yc[i:i + n]
            i += n + int(rng.integers(1, 3))
            tiers = []
            for w, z0, h in ((fdm_min(1.6, 2.0), SAND - 0.05, 0.3), (fdm_min(0.8, 1.1), SAND + 0.25, 0.25)):
                poly = [(x, y - w / 2) for x, y in zip(sx, sy)] + [(x, y + w / 2) for x, y in zip(sx[::-1], sy[::-1])]
                tiers.append(Manifold.extrude(CrossSection([poly]), h).translate((0, 0, z0)))
            run = U(tiers).rotate((0, 0, 18.0))
            if (run - inner).is_empty() and (run ^ keep_out).is_empty():
                runs.append(run)
    return U(runs)


def ripple_plate(hp, rng, keep_out, pebbles=12):
    """Square sand plate (half-size hp, 45-degree top bevel) with slanting two-tier wind-ripple dashes and
    scattered pebbles, all kept off keep_out (a Manifold, e.g. the building footprints)."""
    plate = bevel_plate(-hp, hp, -hp, hp, SAND, 0.6)
    parts = [plate, _dash_ripples(hp, rng, keep_out)]
    peb = []
    for _ in range(200):
        x, y = rng.uniform(-hp + 2, hp - 2, 2)
        p = Manifold.sphere(1.0, config.seg(12)).scale((rng.uniform(0.8, 1.4), rng.uniform(0.7, 1.1), 0.5)).translate((x, y, SAND))
        if (p ^ keep_out).is_empty():
            peb.append(p)
        if len(peb) >= pebbles:
            break
    return U(parts + peb)


# ------------------------------------------------------------------ moss
def moss_plate(hx, hy, rng, keep_out=(), keep_box=(), n_tuft=40, n_leaf=26, tries=600, r_tuft=2.2,
               leaf_clear=1.8, leaf_size=(1.7, 0.85)):
    """Plate (half-sizes hx, hy; top at MOSS) with moss tufts and (resin) fallen leaves, kept off the discs
    keep_out [(x, y, r)] and boxes keep_box [(x0, x1, y0, y1)]. n_tuft, n_leaf: how many to place, in at most
    `tries` attempts each (or a pair, for tufts and for leaves); r_tuft: largest tuft radius; leaf_clear: clearance radius of a leaf;
    leaf_size: its half length and half width."""
    plate = bevel_plate(-hx, hx, -hy, hy, MOSS, 0.6)

    def free(x, y, r):
        return all(math.hypot(x - a, y - b) > c + r for a, b, c in keep_out) and \
            all(not (x0 - r < x < x1 + r and y0 - r < y < y1 + r) for x0, x1, y0, y1 in keep_box) and \
            abs(x) < hx - r - 0.8 and abs(y) < hy - r - 0.8

    try_tuft, try_leaf = (tries, tries) if np.isscalar(tries) else tries
    tufts, leaves = [], []
    for _ in range(try_tuft):
        x, y = rng.uniform(-hx, hx), rng.uniform(-hy, hy)
        r = float(rng.uniform(1.0, r_tuft))
        if free(x, y, r):
            tufts.append(Manifold.sphere(r, config.seg(16)).scale((1.0, 1.0, 0.45)).translate((x, y, MOSS - 0.1)))
        if len(tufts) >= n_tuft:
            break
    if not config.FDM:
        for _ in range(try_leaf):
            x, y = rng.uniform(-hx, hx), rng.uniform(-hy, hy)
            if free(x, y, leaf_clear):
                a = float(rng.uniform(0, 180))
                leaves.append(Manifold.sphere(1.0, config.seg(16)).scale((*leaf_size, 0.35)).rotate((0, 0, a))
                              .translate((x, y, MOSS - 0.05)))
            if len(leaves) >= n_leaf:
                break
    return U([plate] + tufts + leaves)


# ------------------------------------------------------------------ raked gravel
def rake_spec():
    """(groove width, pitch, depth) of rake lines for the current print target."""
    return fdm_pick((0.4, 1.1, 0.3), (0.8, 2.6, 0.3))


def rake_cuts(x0, x1, ys, z, keep=(), clear=(), rings=2):
    """Grooves of raked gravel in a surface at height z: straight lines along X from x0 to x1 at the heights
    ys, broken round the keep discs [(x, y, r)], with `rings` rings raked round each disc. clear: solids the
    straight lines also stop at. Returns solids to subtract."""
    gw, pitch, dep = rake_spec()
    lines = [box(x0, x1, y - gw / 2, y + gw / 2, z - dep, z + 0.1) for y in ys]
    stops = [cyl(x, y, z - 1, r + pitch * (rings - 0.4), 2, 40) for x, y, r in keep] + list(clear)
    cuts = [D(U(lines), stops)]
    for x, y, r in keep:
        for k in range(rings):
            rr = r + 0.6 + k * pitch
            cuts.append(cyl(x, y, z - dep, rr + gw / 2, dep + 0.2, 40) - cyl(x, y, z - dep - 0.1, rr - gw / 2, dep + 0.4, 40))
    return cuts


def gravel_plate(hx, hy, keep=(), clear=()):
    """Raked-gravel plate (half-sizes hx, hy; top at GRAVEL): lines along X, rings round the keep discs."""
    e = fdm_pick(1.6, 2.4)               # flat border inside the bevel
    ys = np.arange(-hy + e + 0.4, hy - e, rake_spec()[1])
    return D(bevel_plate(-hx, hx, -hy, hy, GRAVEL, 0.6), rake_cuts(-hx + e, hx - e, ys, GRAVEL, keep, clear))


# ------------------------------------------------------------------ rock faces
def crag(seed):
    """Stratified rock displacement for `Displace` (use amplitude 2.1), biased outward so the rock only bulges
    past its core and walls behind it keep their thickness: long horizontal beds, broad bulges, ridged cracks
    and fine grain."""
    n1, n2, n3, n4 = Noise3(3.2, seed), Noise3(4.5, seed + 1), Noise3(0.9, seed + 2), Noise3(9.0, seed + 3)

    def f(X, Y, Z):
        beds = -0.95 * (n1(X * 0.3, Y * 0.3, Z * 1.2) + 1.0) / 2
        bulge = -0.95 * (n4(X, Y, Z * 0.7) + 1.0) / 2
        cracks = 0.5 * np.abs(n2(X, Y * 0.6, Z * 0.5))
        grain = 0.14 * n3(X, Y, Z)
        return beds + bulge + cracks + grain
    return f


def rock_face_ops(hx, y_face, y_back, h, noise, rng, crests=5, crest_y=None):
    """SDF operations for a vertical rock face: a displaced block |x| <= hx from y_face (looking to -Y) to
    y_back, h tall, with `crests` crags breaking the skyline, set back so they never overhang the face.
    noise: crag(seed). crest_y: (min, max) of the crag centres. Clip the result to the footprint."""
    A = 2.1
    crest_y = crest_y or (y_back - 4.5, y_back - 3.0)
    ops = [("add", Displace(Box((0, (y_face + y_back) / 2, h / 2), (hx, (y_back - y_face) / 2, h / 2), r=2.0), noise, A), 1.5)]
    for k in range(crests):
        x = 10.0 * (k - (crests - 1) / 2) + rng.uniform(-2.0, 2.0)
        ops.append(("add", Displace(Ellipsoid((x, rng.uniform(*crest_y), h - 1.0),
                                              (rng.uniform(5.0, 6.5), 4.0, rng.uniform(4.5, 7.5)),
                                              rot_matrix(rng.uniform(-12, 12), rng.uniform(-10, 10), 0)), noise, A), 2.0))
    return ops


def rock_face(nx, h, seed, depth=9.0, key=None):
    """Free-standing rock-face backing piece nx squares wide and h mm tall (plus the skyline crags), `depth`
    mm deep, rough to the front (-Y) with flat ends and a flat back at y = 0, so pieces butt together and
    stand against a building. key: model key engraved underneath."""
    rng = np.random.default_rng(seed)
    hx = nx * G / 2 - INSET
    ops = rock_face_ops(hx + 1.0, -depth + 3.0, 1.0, h, crag(seed), rng, crests=max(1, round(nx * G / 10.0)),
                        crest_y=(-depth * 0.45, -depth * 0.3))
    m = field_from_ops(ops, config.vox(0.3), pad=0.8).to_manifold()
    m = max((m ^ box(-hx, hx, -depth, 0.0, 0.0, h + 20.0)).decompose(), key=lambda p: p.volume())
    return engrave_key(m, key, nx * G, depth, at=(0.0, -depth / 2)) if key else m


# ------------------------------------------------------------------ engraving and entry point
def _key_layouts(key, em):
    """Ways to set the key: on one line, or split in two at an underscore."""
    from detailkit import engrave
    words = key.split("_")
    options = [[key]] + [["_".join(words[:i]) + "_", "_".join(words[i:])] for i in range(1, len(words))]
    return [engrave._layout(lines, em) for lines in options]


def _cut_key(m, key, cs, k, at, turn=0.0):
    """Cut the layout cs, scaled by k, turned by `turn` degrees and centred on `at`, into the underside."""
    from detailkit import engrave
    cs = cs.scale((k, k)).offset(0.15 if config.FDM else 0.08, JoinType.Round).simplify(0.005).mirror((1.0, 0.0))
    ENGRAVED.add(key)
    return m - Manifold.extrude(cs.rotate(turn), engrave.DEPTH + 0.1).translate((at[0], at[1], -0.1))


def engrave_key(m, key, sx, sy, at=(0.0, 0.0), em=4.4):
    """Cut the model key 0.4 mm into the underside (z = 0) of m, centred on `at`, sized to fit sx x sy mm less
    a 2 mm margin all round. The key is split at an underscore when that allows larger letters. Reads
    correctly from below."""
    best = None
    for cs in _key_layouts(key, em):
        x0, y0, x1, y1 = cs.bounds()
        k = min(1.0, (sx - 4.0) / (x1 - x0), (sy - 4.0) / (y1 - y0))
        if best is None or k > best[0] + 1e-6:
            best = (k, cs)
    k, cs = best
    if k * em < MIN_EM:
        raise ValueError(f"key {key!r} does not fit a {sx:.1f} x {sy:.1f} mm underside")
    return _cut_key(m, key, cs, k, at)


def _solid_underside(m, margin=1.0, step=0.25):
    """Raster of the underside (z = 0) that can take an engraving: solid from the bottom up to one minimum
    feature above the engraving, and `margin` mm clear of every edge. Returns (mask[iy, ix], x0, y0, step)."""
    from PIL import Image, ImageDraw
    from detailkit import engrave
    cs = m.slice(0.02) ^ m.slice(engrave.DEPTH) ^ m.slice(engrave.DEPTH + config.min_feature())
    cs = cs.offset(-margin, JoinType.Round)
    if cs.is_empty():
        return None
    x0, y0, x1, y1 = cs.bounds()
    img = Image.new("1", (int((x1 - x0) / step) + 3, int((y1 - y0) / step) + 3), 0)
    draw = ImageDraw.Draw(img)

    def area(p):
        return 0.5 * float(np.sum(p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1]))
    # largest outline first, so that a hole is cleared after its surround and an island filled after its hole
    for p in sorted((np.asarray(q) for q in cs.to_polygons()), key=lambda q: -abs(area(q))):
        draw.polygon([(float(x), float(y)) for x, y in (p - (x0, y0)) / step], fill=1 if area(p) > 0 else 0)
    return np.asarray(img), x0, y0, step


def engrave_where_fits(m, key, em=4.4):
    """Cut the model key into the underside (z = 0) of m where it fits with the largest letters, as near to the
    middle of the piece as possible; on a long narrow piece it may run along Y. m is returned unchanged if
    letters of MIN_EM do not fit anywhere."""
    raster = _solid_underside(m)
    if raster is None:
        return m
    mask, x0, y0, step = raster
    bx0, by0, _, bx1, by1, _ = m.bounding_box()
    ys, xs = np.mgrid[:mask.shape[0], :mask.shape[1]]
    dist = np.hypot(x0 + xs * step - (bx0 + bx1) / 2, y0 + ys * step - (by0 + by1) / 2)

    def place(w, h):
        """Raster cell nearest to the middle where a w x h mm rectangle is solid all over, or None."""
        nx, ny = 2 * int(math.ceil(w / 2 / step)) + 1, 2 * int(math.ceil(h / 2 / step)) + 1
        if ny > mask.shape[0] or nx > mask.shape[1]:
            return None
        c = np.pad(mask.astype(np.int64), ((1, 0), (1, 0))).cumsum(0).cumsum(1)
        full = c[ny:, nx:] - c[:-ny, nx:] - c[ny:, :-nx] + c[:-ny, :-nx] == nx * ny
        if not full.any():
            return None
        d = np.where(full, dist[ny // 2:ny // 2 + full.shape[0], nx // 2:nx // 2 + full.shape[1]], np.inf)
        iy, ix = np.unravel_index(int(d.argmin()), d.shape)
        return x0 + (ix + nx // 2) * step, y0 + (iy + ny // 2) * step

    layouts = _key_layouts(key, em)
    for k in np.linspace(1.0, MIN_EM / em, 14):
        for turn in (0.0, 90.0):
            for cs in layouts:
                a0, b0, a1, b1 = cs.bounds()
                # the layout is centred across but not exactly up and down: allow for its larger half
                w, h = (a1 - a0) * k, 2 * max(-b0, b1) * k
                at = place(w, h) if turn == 0.0 else place(h, w)
                if at is not None:
                    return _cut_key(m, key, cs, k, at, turn)
    return m


def engraved(table):
    """Wrap every builder of a BUILDINGS table so that each of its pieces that stands on z = 0 carries the
    model key underneath. Builders that engrave their own key (engrave_key, terrain_plate) are left alone."""
    def wrap(key, f):
        @functools.wraps(f)
        def g(*a, **k):
            ENGRAVED.discard(key)
            pieces = f(*a, **k)
            if key in ENGRAVED:
                return pieces
            out = {}
            for n, m in pieces.items():
                out[n] = engrave_where_fits(m, key) if abs(m.bounding_box()[2]) < 0.005 else m
                if out[n] is not m:
                    PLAIN[key, n] = m
            return out
        return g
    return {key: (title, size, wrap(key, f)) for key, (title, size, f) in table.items()}


def terrain_plate(kind, nx, ny, rng, key=None, keep=(), **kw):
    """Base plate for nx x ny grid squares. kind: "water", "snow", "sand", "moss" or "gravel" (for "rock", a
    vertical face, use rock_face). keep: discs [(x, y, r)] left clear of texture for the building; on water
    they get ripple rings instead. key: model key engraved underneath. Other arguments go to the builder of
    that kind. The top surface is at TOP[kind]."""
    hx, hy = nx * G / 2 - INSET, ny * G / 2 - INSET
    solid = U([cyl(x, y, 0, r, 50.0, config.seg(48)) for x, y, r in keep]) if keep else Manifold()
    if kind == "water":
        m = water_plate(nx, ny, rng, piles=keep, **kw)
    elif kind == "snow":
        m = snow_plate(hx, rng, solid, hy=hy, **kw)
    elif kind == "sand":
        kw.setdefault("rip_boxes", [(-hx + 1.4, hx - 1.4, -hy + 1.4, hy - 1.4)])
        m = sand_plate(-hx, hx, -hy, hy, rng, keep=keep, **kw)
    elif kind == "moss":
        m = moss_plate(hx, hy, rng, keep_out=keep, **kw)
    elif kind == "gravel":
        m = gravel_plate(hx, hy, keep=keep, **kw)
    else:
        raise ValueError(f"unknown terrain {kind!r}")
    return engrave_key(m, key, nx * G, ny * G) if key else m
