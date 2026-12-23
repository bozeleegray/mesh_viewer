"""Fallen City and Sewers (#2619): shared set kit for the ruined civic buildings and the sewer tiles.

  wall, round_wall      straight / round stone wall with coursed ashlar on BOTH faces, openings, and a
                        broken top: a height profile is quantized to whole blocks (block-step pattern),
                        with some steps losing only their outer or inner half, so the core shows.
  step_cuts             the broken-edge cutter on its own (face-local), for any other wall.
  flags                 cracked paving: joints, sunken slabs and zig-zag cracks on a slab top;
                        paving_plate is the bevelled ground plate made of it.
  hfield, rubble        heightfield solid; rubble spill over a height function, studded with angular
                        blocks and with level round standing spots.
  column_stump, drum    broken fluted column and its fallen drums.
  beam                  squared timber between two points, with splintered ends and (resin) char checks.
  creeper, tuft         ivy along a path on a flat or round face; weed tuft.
  crack                 zig-zag crack cutter on a face.
  sewer_tile            brick sewer tile: channel, paved walkways, dog-bone joints on every open end.

Face-local frame as in vkit: x along the face, y = depth into the wall (0 = outer face), z up. Common
heights: ground plate top PH; a storey is STOREY high in whole courses for both print targets.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold, Mesh

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_ruin import halfspace_cut
from village.vkit import G, T, D, U, bevel_plate, box, cyl, cyl_y
from village.vkit_join import dogbone_socket, grid_ends
from village.vkit_masonry import ashlar_texture

PH = 2.0               # ground plate top
STOREY = 36.0          # ground-storey wall height (10 courses resin, 8 courses FDM)


def course():
    """Course height: 3.6 mm resin, 4.5 mm FDM (both divide STOREY)."""
    return fdm_pick(3.6, 4.5)


def courses(h):
    """Number of whole courses nearest to a height h."""
    return max(1, int(round(h / course())))


def gap():
    return fdm_pick(0.35, 0.55)


# ------------------------------------------------------------------ openings
def _arch_shape(u, z0, w, h, y0, y1, grow=0.0):
    zs = z0 + h - w / 2
    return U([box(u - w / 2 - grow, u + w / 2 + grow, y0, y1, z0, zs), cyl_y(u, zs, w / 2 + grow, y0, y1, config.seg(48))])


def op_cut(o, t=T):
    u, z0, w, h = o["u"], o["z0"], o["w"], o["h"]
    if o.get("arch"):
        return _arch_shape(u, z0, w, h, -3, t + 3)
    return box(u - w / 2, u + w / 2, -3, t + 3, z0, z0 + h)


def op_dress(o, t=T):
    """Unglazed opening in dressed stone on both faces: jambs, arch ring or cracked lintel, and a sill
    (windows, i.e. unless o['door'])."""
    u, z0, w, h = o["u"], o["z0"], o["w"], o["h"]
    out = []
    for ya, yb in ((-0.6, 0.3), (t - 0.3, t + 0.5)):
        if o.get("arch"):
            out.append(D(_arch_shape(u, z0, w, h, ya, yb, 1.8), [_arch_shape(u, z0 - 1, w, h + 1, ya - 1, yb + 1)]))
        else:
            fr = box(u - w / 2 - 1.8, u + w / 2 + 1.8, ya, yb, z0, z0 + h + 2.6) - box(u - w / 2, u + w / 2, ya - 1, yb + 1, z0 - 1, z0 + h)
            g = fdm_pick(0.2, 0.3)
            fr = D(fr, [box(-g, g, ya - 1, yb + 1, -4, 4).rotate((0, 24, 0)).translate((u + w * 0.17, 0, z0 + h + 1.3))])
            out.append(fr)
        if not o.get("door"):
            ys = (ya - 0.6, yb) if ya < 0 else (ya, yb + 0.4)
            out.append(box(u - w / 2 - 2.2, u + w / 2 + 2.2, ys[0], ys[1], z0 - 1.4, z0))
    return U(out)


def _op_clear(o):
    x0, _, z0, x1, _, z1 = op_cut(o).bounding_box()
    return box(x0 - 1.6, x1 + 1.6, -5, 9, z0 - 1.2, z1 + (1.6 if o.get("arch") else 2.4))


# ------------------------------------------------------------------ broken tops
def _steps(a0, a1, prof, z0, z1, rng, width, c):
    """(a, b, top) steps following the profile [(a, z), ...], tops on whole courses."""
    ps = sorted(prof)
    xs, zs = [p[0] for p in ps], [p[1] for p in ps]
    out, a = [], a0
    while a < a1 - 1e-6:
        b = min(a + rng.uniform(*width), a1)
        if a1 - b < width[0]:
            b = a1
        z = float(np.interp((a + b) / 2, xs, zs))
        out.append((a, b, z0 + c * int(np.clip(round((z - z0) / c), 0, round((z1 - z0) / c)))))
        a = b
    return out


def step_cuts(u0, u1, prof, z0, z1, rng, t=T, width=None, half=None):
    """Broken-wall edge cutter: boxes that take a face-local wall u0..u1 down to the profile in whole
    blocks. half: chance that a step also loses the outer or inner half of its top block."""
    c = course()
    half = fdm_pick(0.35, 0.0) if half is None else half      # FDM: no half-thickness fins
    cuts = []
    for a, b, top in _steps(u0, u1, prof, z0, z1, rng, width or fdm_pick((3.0, 5.6), (3.6, 6.2)), c):
        if top < z1 - 0.01:
            a_, b_ = (a - 2 if a <= u0 else a), (b + 2 if b >= u1 else b)
            cuts.append(box(a_, b_, -4, t + 4, top, z1 + 20))
            if top > z0 + c * 1.5 and rng.uniform() < half:
                ya, yb = (-4, t / 2) if rng.uniform() < 0.5 else (t / 2, t + 4)
                cuts.append(box(a_, b_, ya, yb, top - c, z1 + 20))
    return cuts


def wall(L, z0, n, rng, prof=None, ops=(), parity=0, t=T, inset=T, cracks=(), quoins=True):
    """Straight ruined wall, length L centred on x = 0, n courses from z0. prof: [(u, z), ...] broken top
    (None = whole). ops: openings (op_cut). cracks: point lists [(u, z), ...] cut into both faces.
    inset: how much shorter the inner face is at each end (the abutting wall)."""
    c = course()
    z1 = z0 + n * c
    body = box(-L / 2, L / 2, 0, t, z0, z1)
    clear = [_op_clear(o) for o in ops]
    outer = ashlar_texture(L, z0, z1, rng, parity=parity, quoins=quoins, course=(c, c), length=fdm_pick((6.0, 8.5), (8.5, 12.0)))
    inner = ashlar_texture(L - 2 * inset, z0, z1, rng, parity=parity, quoins=False, drafted=False, course=(c, c), length=fdm_pick((5.0, 9.0), (8.5, 13.0)))
    m = U([D(body, [op_cut(o, t) for o in ops]), D(outer, clear), D(inner.rotate((0, 0, 180)).translate((0, t, 0)), clear)]
          + [op_dress(o, t) for o in ops])
    cuts = step_cuts(-L / 2, L / 2, prof, z0, z1, rng, t) if prof else []
    for pts in cracks:
        cuts += [crack(pts), crack(pts, y=t)]
    return D(m, cuts)


def crack(pts, y=0.0, dep=0.7):
    """Zig-zag crack cutter through face-local points (u, z) on the face plane y."""
    w = fdm_pick(0.45, 0.6)
    out = []
    for (xa, za), (xb, zb) in zip(pts[:-1], pts[1:]):
        L = math.hypot(xb - xa, zb - za)
        out.append(box(-w / 2, L + w / 2, y - dep, y + dep, -w / 2, w / 2).rotate((0, -math.degrees(math.atan2(zb - za, xb - xa)), 0))
                   .translate((xa, 0, za)))
    return U(out)


# ------------------------------------------------------------------ round walls
def sector(r0, r1, a0, a1, z0, z1):
    """Ring sector between radii r0 and r1, angles a0..a1 (degrees), about the z axis."""
    n = max(2, int(math.ceil((a1 - a0) / fdm_pick(2.5, 3.0))) + 1)
    an = np.radians(np.linspace(a0, a1, n))
    poly = [(r1 * math.cos(a), r1 * math.sin(a)) for a in an] + [(r0 * math.cos(a), r0 * math.sin(a)) for a in an[::-1]]
    return Manifold.extrude(CrossSection([poly]), z1 - z0).translate((0, 0, z0))


def round_wall(R, z0, n, rng, prof=None, a0=0.0, a1=360.0, t=T, block=None, clear=(), cuts=()):
    """Round ruined wall about the z axis, angles a0..a1: ashlar blocks proud on both faces, broken top
    from prof [(angle, z), ...]. clear: solids kept free of blocks; cuts: openings."""
    c = course()
    z1 = z0 + n * c
    r = R - t
    g = gap()
    block = block or fdm_pick(7.4, 11.0)
    stones = []
    for k in range(n):
        za, zb = z0 + k * c + g / 2, z0 + (k + 1) * c - g / 2
        for rr, lo, hi in ((R, -0.3, 0.2), (r, -0.2, 0.3)):
            m = max(1, int(round(math.radians(a1 - a0) * rr / block)))
            st = (a1 - a0) / m
            off = (0.5 if k % 2 else 0.0) * st + rng.uniform(-0.1, 0.1) * st
            ga = math.degrees(g / rr) / 2
            for j in range(-1, m + 1):
                b0, b1 = a0 + off + j * st + ga, a0 + off + (j + 1) * st - ga
                if a1 - a0 < 359.9:
                    b0, b1 = max(b0, a0), min(b1, a1)
                elif j < 0:
                    continue
                if math.radians(b1 - b0) * rr > 1.8:
                    stones.append(sector(rr + lo, rr + hi, b0, b1, za, zb))
    ring = sector(r, R, a0, a1, z0, z1) if a1 - a0 < 359.9 else \
        cyl(0, 0, z0, R, z1 - z0, config.seg(128)) - cyl(0, 0, z0 - 1, r, z1 - z0 + 2, config.seg(128))
    brk = []
    if prof:
        w = tuple(math.degrees(x / R) for x in fdm_pick((3.4, 5.8), (4.0, 6.4)))
        for a, b, top in _steps(a0, a1, prof, z0, z1, rng, w, c):
            if top < z1 - 0.01:
                brk.append(sector(r - 3, R + 3, a, b + 0.01, top, z1 + 20))
                if top > z0 + 1.5 * c and rng.uniform() < fdm_pick(0.35, 0.0):
                    ra, rb = (r - 3, R - t / 2) if rng.uniform() < 0.5 else (R - t / 2, R + 3)
                    brk.append(sector(ra, rb, a, b + 0.01, top - c, z1 + 20))
    return D(U([D(ring, list(cuts)), D(U(stones), list(clear) + list(cuts))]), brk)


# ------------------------------------------------------------------ paving
def flags(x0, x1, y0, y1, z0, z1, rng, size=6.4, sunk=0.12, cracks=0.25, dep=None):
    """Slab x0..x1, y0..y1 with its top at z1 paved in irregular flags: joints `dep` deep, a share of the
    flags sunk 0.4 mm and a share cracked across."""
    dep = dep or fdm_pick(0.4, 0.45)
    g = gap()
    size, cracks = size * fdm_pick(1.0, 1.35), cracks * fdm_pick(1.0, 0.5)
    cuts = []
    ys = np.linspace(y0, y1, max(2, int(round((y1 - y0) / size)) + 1))
    for j, (ya, yb) in enumerate(zip(ys[:-1], ys[1:])):
        if j:
            cuts.append(box(x0 - 1, x1 + 1, ya - g / 2, ya + g / 2, z1 - dep, z1 + 1))
        x = x0 + rng.uniform(0.35, 1.0) * size
        prev = x0
        while True:
            last = x > x1 - 0.35 * size
            xb = x1 if last else x
            if not last:
                cuts.append(box(xb - g / 2, xb + g / 2, ya, yb, z1 - dep, z1 + 1))
            q = rng.uniform()
            if q < sunk:
                cuts.append(box(prev, xb, ya, yb, z1 - dep, z1 + 1))
            elif q < sunk + cracks and xb - prev > 3.5:
                pts = [(prev, rng.uniform(ya + 1, yb - 1)), ((prev + xb) / 2 + rng.uniform(-1, 1), rng.uniform(ya + 1, yb - 1)),
                       (xb, rng.uniform(ya + 1, yb - 1))]
                for p, q_ in zip(pts[:-1], pts[1:]):
                    L = math.hypot(q_[0] - p[0], q_[1] - p[1])
                    cuts.append(box(0, L, -g / 2, g / 2, z1 - dep, z1 + 1)
                                .rotate((0, 0, math.degrees(math.atan2(q_[1] - p[1], q_[0] - p[0])))).translate((p[0], p[1], 0)))
            if last:
                break
            prev, x = xb, x + rng.uniform(0.75, 1.3) * size
    return D(box(x0, x1, y0, y1, z0, z1), cuts)


def paving_plate(hx, hy, rng, size=6.4):
    """Bevelled ground plate (half sizes hx, hy, top at PH) of cracked street paving."""
    m = 1.0
    return U([bevel_plate(-hx, hx, -hy, hy, PH, 0.6) - box(-hx + m, hx - m, -hy + m, hy - m, PH - 0.6, PH + 1),
              flags(-hx + m, hx - m, -hy + m, hy - m, PH - 0.7, PH, rng, size)])


# ------------------------------------------------------------------ rubble
def hfield(xs, ys, Z, zb):
    """Closed solid under the height grid Z[i, j] over xs, ys, with a flat bottom at zb (< Z)."""
    nx, ny = Z.shape
    X, Y = np.meshgrid(xs, ys, indexing="ij")
    top = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
    bot = np.stack([X.ravel(), Y.ravel(), np.full(nx * ny, zb)], 1)
    idx = np.arange(nx * ny).reshape(nx, ny)
    a, b, c, d = idx[:-1, :-1].ravel(), idx[1:, :-1].ravel(), idx[1:, 1:].ravel(), idx[:-1, 1:].ravel()
    o = nx * ny
    tris = [np.stack(t, 1) for t in ((a, b, c), (a, c, d), (a + o, c + o, b + o), (a + o, d + o, c + o))]
    ring = np.array(list(idx[:, 0]) + list(idx[-1, 1:]) + list(idx[::-1, -1][1:]) + list(idx[0, ::-1][1:-1]))
    nxt = np.roll(ring, -1)
    tris += [np.stack([ring, nxt + o, nxt], 1), np.stack([ring, ring + o, nxt + o], 1)]
    return Manifold(Mesh(vert_properties=np.ascontiguousarray(np.vstack([top, bot]), np.float32),
                         tri_verts=np.ascontiguousarray(np.vstack(tris), np.uint32)))


def block(x, y, z, s, rng, tilt=25.0):
    """Tumbled building stone of size about s: a squared block with one knocked-off corner."""
    s = max(s, fdm_pick(0.0, 2.3))
    a, b, c = s * rng.uniform(0.9, 1.3), s * rng.uniform(0.65, 0.95), s * rng.uniform(0.5, 0.75)
    m = box(-a / 2, a / 2, -b / 2, b / 2, -c / 2, c / 2)
    k = rng.uniform(0.55, 0.8)
    m = D(m, [halfspace_cut((a / 2 * k, b / 2 * k, c / 2 * k), (b * c, a * c, a * b), size=20.0)])
    return m.rotate((rng.uniform(-tilt, tilt), rng.uniform(-tilt, tilt), rng.uniform(0, 360))).translate((x, y, z))


def rubble(zf, bounds, rng, n=30, size=(1.8, 3.6), z=PH, spots=(), rough=0.35, keep=()):
    """Rubble spill over a height function zf(x, y) above z (<= 0 = none) inside bounds (x0, x1, y0, y1):
    a rough heightfield core studded with n tumbled blocks. spots: (x, y, r, h) level standing pads of
    radius r at height h above z. keep: solids that stay clear. Blocks stay inside the bounds."""
    x0, x1, y0, y1 = bounds
    st = 1.2 if config.QUALITY == "draft" else fdm_pick(0.7, 1.1)
    rough *= fdm_pick(0.7, 0.6)
    xs, ys = np.linspace(x0, x1, int((x1 - x0) / st) + 2), np.linspace(y0, y1, int((y1 - y0) / st) + 2)

    def h_at(x, y):
        h = zf(x, y)
        for sx, sy, r, sh in spots:
            f = np.clip((math.hypot(x - sx, y - sy) - r) / 2.5, 0, 1)
            h = sh * (1 - f) + h * f
        return h
    Z = np.array([[h_at(x, y) for y in ys] for x in xs])
    level = np.array([[any(math.hypot(x - s[0], y - s[1]) < s[2] for s in spots) for y in ys] for x in xs], bool)
    Z = np.where((Z > 0.3) & ~level, Z + rng.uniform(-rough, rough, Z.shape), Z)
    core = hfield(xs, ys, z + np.where(Z > 0.05, Z, -0.4), z - 0.8)
    blocks, tries = [], 0
    while len(blocks) < n and tries < n * 40:
        tries += 1
        s = min(rng.uniform(*size), (x1 - x0) / 1.7, (y1 - y0) / 1.7)
        x, y = rng.uniform(x0 + s * 0.8, x1 - s * 0.8), rng.uniform(y0 + s * 0.8, y1 - s * 0.8)
        h = h_at(x, y)
        if h > 0.1 and all(math.hypot(x - p[0], y - p[1]) > p[2] + s * 0.8 for p in spots):
            blocks.append(block(x, y, z + h, s, rng))
    return D(U([core] + blocks), list(keep))


def mound(cx, cy, rx, ry, h):
    """Height function of an elliptical heap, for rubble()."""
    return lambda x, y: h * (1.0 - ((x - cx) / rx) ** 2 - ((y - cy) / ry) ** 2)


# ------------------------------------------------------------------ columns, timbers
def _flutes(r, L):
    if config.FDM:                                       # plain shafts: the lands would be under one line wide
        return []
    n, d = 7, 0.35
    return [cyl((r + d * 0.5) * math.cos(a), (r + d * 0.5) * math.sin(a), -1, d * 1.6, L + 2, 12)
            for a in np.linspace(0, 2 * math.pi, n, endpoint=False)]


def column_stump(x, y, z, h, r, rng):
    """Fluted column on a moulded base, broken off at about height h in sloping facets."""
    s = config.seg(48)
    shaft = D(cyl(0, 0, 0, r, h, s), _flutes(r, h))
    a = rng.uniform(0, 2 * math.pi)
    cuts = [halfspace_cut((0, 0, h - rng.uniform(0.3, 1.2)), (math.cos(a + k * 2.1) * 0.5, math.sin(a + k * 2.1) * 0.5, 1.0)) for k in range(3)]
    base = U([box(-r - 0.7, r + 0.7, -r - 0.7, r + 0.7, -0.4, 0.9), cyl(0, 0, 0.8, r + 0.6, 0.8, s, r2=r + 0.1)])
    return U([D(shaft, cuts), base]).rotate((0, 0, rng.uniform(-6, 6))).translate((x, y, z))


def drum(x, y, z, r, L, yaw, rng):
    """Fallen fluted column drum lying on z, sunk a little."""
    d = D(cyl(0, 0, 0, r, L, config.seg(48)), _flutes(r, L) + [halfspace_cut((0, 0, L - 0.5), (0.35, 0.2, 1.0), 20.0)])
    return d.rotate((0, 90, 0)).rotate((0, 0, yaw)).translate((x, y, z + r - 0.5))


def beam(a, b, w, rng, broken=(False, True), char=False, h=None, roll=0.0):
    """Squared timber w x h from a to b. broken: which ends are splintered (two crossing sloping cuts).
    char: burned, with shallow scallops bitten out of the arrises (resin only)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    h = h or w
    v = b - a
    L = float(np.linalg.norm(v))
    m = box(0, L, -w / 2, w / 2, -h / 2, h / 2)
    cuts = []
    for end, sg in ((0, -1), (1, 1)):
        if broken[end]:
            q = L if end else 0.0
            for sy in (-1, 1):
                cuts.append(halfspace_cut((q - sg * 0.6, 0, 0), (sg * 1.0, sy * rng.uniform(0.6, 1.1) * fdm_pick(1.0, 0.45), rng.uniform(-0.6, 0.6)), 20.0))
    if char and not config.FDM:
        for x in np.arange(1.2, L - 1.0, 1.5):
            sy, sz = rng.choice((-1, 1)), rng.choice((-1, 1))
            cuts.append(Manifold.sphere(1.0, 14).scale((rng.uniform(0.7, 1.2), 0.8, 0.8)).translate((x, sy * (w / 2 + 0.25), sz * (h / 2 + 0.25))))
    m = D(m, cuts).rotate((roll, 0, 0))
    pitch = -math.degrees(math.asin(v[2] / L))
    return m.rotate((0, pitch, 0)).rotate((0, 0, math.degrees(math.atan2(v[1], v[0])))).translate(tuple(a))


# ------------------------------------------------------------------ growth
def creeper(path, rng, R=None, leaf=None, pitch=1.7):
    """Ivy on a face along face-local points (u, z): a stem sunk in the face and leaves to either side.
    R: radius of a round wall; the path is then (arc length, z) and the result stands at angle 0 = -Y."""
    r = fdm_pick(0.45, 0.6)
    leaf = leaf or fdm_pick(1.05, 1.6)
    sp = Manifold.sphere(1.0, 12)

    def put(m, u):
        if R is None:
            return m.translate((u, 0, 0))
        return m.translate((0, -R, 0)).rotate((0, 0, math.degrees(u / R)))
    out = []
    for (ua, za), (ub, zb) in zip(path[:-1], path[1:]):
        L = math.hypot(ub - ua, zb - za)
        k = max(1, int(round(L / 1.6)))
        q = [(ua + (ub - ua) * i / k, za + (zb - za) * i / k) for i in range(k + 1)]
        nodes = [put(sp.scale((r, r, r)).translate((0, 0, z)), u) for u, z in q]
        out += [Manifold.batch_hull([m, o]) for m, o in zip(nodes[:-1], nodes[1:])]
        for i in range(max(1, int(L / pitch * 1.6))):
            f = rng.uniform()
            s = leaf * rng.uniform(0.8, 1.2)
            u, z = ua + (ub - ua) * f + rng.uniform(-1.5, 1.5), za + (zb - za) * f + rng.uniform(-1.0, 1.0)
            lf = Manifold.batch_hull([sp.scale((s * 0.75, 0.75, s * 0.7)), sp.scale((0.35, 0.55, 0.35)).translate((0, 0, -s * 1.15))])
            out.append(put(lf.rotate((0, rng.uniform(-50, 50), 0)).translate((0, -0.15, z)), u))
    return U(out)


def tuft(x, y, z, rng, h=2.8, n=None):
    """Weed tuft: blunt leaning blades from one root."""
    r0, r1 = fdm_pick((0.55, 0.32), (0.95, 0.7))
    n = n or fdm_pick(5, 4)
    out = [Manifold.sphere(1.0, 12).scale((1.1, 1.1, 0.6)).translate((x, y, z))]
    for k in range(n):
        out.append(Manifold.cylinder(h * rng.uniform(0.7, 1.1), r0, r1, 8).rotate((0, rng.uniform(12, 32), 360.0 * k / n + rng.uniform(-20, 20)))
                   .translate((x, y, z - 0.2)))
    return U(out)


# ------------------------------------------------------------------ sewer tiles
SEWER_WALK = 8.0       # walkway top
SEWER_BED = 3.0        # channel bed
SEWER_W = 10.0         # channel width
SEWER_CLIP = dict(bar=2.0, r=1.7, reach=3.6)      # vkit_join.dogbone_clip(**SEWER_CLIP) joins two tiles


def sewer_tile(kind, rng, L=G, water=True):
    """Brick sewer tile on an L x L square. kind as in vkit_join.grid_ends ('straight', 'end', 'corner',
    'tee', 'cross'): an open channel runs from the centre to every end, brick-lined, between flagged
    walkways at SEWER_WALK. Each end has two dog-bone sockets in the walkways (vkit_join.dogbone_clip
    joins the tiles). water: rippled water 1.8 mm deep in the bed. One printed piece."""
    ends = grid_ends(kind, L)
    h, w = L / 2, SEWER_W / 2
    ch = [cyl(0, 0, SEWER_BED, w, 20, config.seg(64))]
    ch += [box(0, h + 1, -w, w, SEWER_BED, 20).rotate((0, 0, e[2])) for e in ends]
    ch = U(ch)
    # joints keep 1.3 mm clear of the channel edges, so no sliver is left along the walkways
    ok = lambda u: abs(abs(u) - w) > 1.4 and abs(u) < h - 1.5
    g, c = gap(), fdm_pick(2.0, 4.0)
    pave = []
    for k, u in enumerate(np.arange(-h + 2.6, h - 1.5, fdm_pick(3.8, 5.0))):
        if ok(u) and not (config.FDM and len(ends) > 1 and k % 2):
            j = u + rng.uniform(-0.1, 0.1)
            pave += [box(j - g / 2, j + g / 2, -h - 1, h + 1, SEWER_WALK - 0.35, 20)] if k % 2 else []
            pave.append(box(-h - 1, h + 1, j - g / 2, j + g / 2, SEWER_WALK - 0.35, 20))
    m = D(box(-h, h, -h, h, 0, SEWER_WALK), pave + [ch])
    # brick joints on the channel sides and the outer faces: grooves of a grown channel / the tile rim
    gr = 0.3
    grown = [cyl(0, 0, SEWER_BED, w + gr, 20, config.seg(64))]
    grown += [box(0, h + 1, -w - gr, w + gr, SEWER_BED, 20).rotate((0, 0, e[2])) for e in ends]
    rim = box(-h - 1, h + 1, -h - 1, h + 1, 0, 20) - box(-h + gr, h - gr, -h + gr, h - gr, -1, 21)
    # an end face butts against the next tile and holds the clip sockets: it stays plain
    rim = D(rim, [box(h - gr - 0.01, h + 2, -h + gr, h - gr, -1, 21).rotate((0, 0, e[2])) for e in ends])
    joints = []
    for i, z in enumerate(np.arange(c, SEWER_WALK - 1.0, c)):
        joints.append(box(-h - 2, h + 2, -h - 2, h + 2, z - g / 2, z + g / 2))
        if i % 2 and len(ends) > 2 and config.FDM:
            continue
        for u in filter(ok, np.arange(-h + (2.4 if i % 2 else 4.6), h - 1.2, fdm_pick(4.8, 7.6))):
            joints += [box(u - g / 2, u + g / 2, -h - 2, h + 2, z, z + c), box(-h - 2, h + 2, u - g / 2, u + g / 2, z, z + c)]
    above = box(-h, h, -h, h, SEWER_BED + 2.3, 20)              # channel joints (resin) only above the water line
    m = D(m, [U(joints) ^ U(([] if config.FDM else [U(grown) ^ above]) + [rim])])
    if water:
        st = 1.2 if config.QUALITY == "draft" else 0.5
        xs = np.linspace(-h, h, int(L / st) + 1)
        X, Y = np.meshgrid(xs, xs, indexing="ij")
        a = fdm_pick(0.18, 0.28)
        Z = SEWER_BED + 1.8 + a * np.sin(X * 1.9 + np.sin(Y * 0.8)) * np.cos(Y * 1.3 + 0.6 * np.sin(X * 0.7))
        m = U([m, hfield(xs, xs, Z, SEWER_BED - 0.5) ^ U(grown).translate((0, 0, -0.5))])
    socks = []
    for x, y, ang in ends:
        t = math.radians(ang)
        for s in (-1, 1):
            o = s * (w + (h - w) / 2)
            socks.append(dogbone_socket((x - o * math.sin(t), y + o * math.cos(t), ang), SEWER_WALK, **SEWER_CLIP))
    return D(m, socks)
