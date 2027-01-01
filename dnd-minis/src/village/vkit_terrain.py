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
from detailkit.config import fdm_min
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
