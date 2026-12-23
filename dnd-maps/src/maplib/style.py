"""Hand-inked watercolour look, all in vector: wobbly ink lines, soft
shadows built from stacked translucent buffers, edge-darkening washes,
tufted grass edges, lobed crowns, faceted rock faces, light pools and a
vignette. Geometry is in grid units (y south); `ctx.P` maps to points."""
import math

from reportlab.lib.colors import Color
from reportlab.pdfgen.canvas import FILL_EVEN_ODD
from shapely.affinity import translate
from shapely.geometry import MultiPoint, Point, Polygon, box
from shapely.ops import unary_union

from . import organic as O
from .palette import C

INK = C["ink"]
SHADOW = Color(0.10, 0.12, 0.10)
WARM = Color(1.0, 0.93, 0.62)
LIGHT_DIR = (-1 / math.sqrt(2), -1 / math.sqrt(2))   # light from the north-west


# ------------------------------------------------------------ path helpers
def gpath(cv, ctx, geom):
    p = cv.beginPath()
    for poly in O.polygons(geom):
        for ring in [poly.exterior] + list(poly.interiors):
            pts = list(ring.coords)
            if len(pts) < 3:
                continue
            p.moveTo(*ctx.P(*pts[0]))
            for xy in pts[1:]:
                p.lineTo(*ctx.P(*xy))
            p.close()
    return p


def fill(cv, ctx, geom, color, alpha=1.0):
    if geom is None or geom.is_empty:
        return
    cv.saveState()
    cv.setFillColor(color)
    if alpha < 1:
        cv.setFillAlpha(alpha)
    cv.drawPath(gpath(cv, ctx, geom), fill=1, stroke=0, fillMode=FILL_EVEN_ODD)
    cv.restoreState()


def wobble(pts, rng, amp=0.025, closed=False):
    pts = O.densify(pts, 0.35, closed)
    return O.displace(pts, rng, amp, 1.2, closed)


def ink_line(cv, ctx, pts, lw=1.2, color=None, alpha=1.0):
    if len(pts) < 2:
        return
    cv.saveState()
    cv.setStrokeColor(color or INK)
    cv.setLineWidth(lw)
    cv.setLineCap(1)
    cv.setLineJoin(1)
    if alpha < 1:
        cv.setStrokeAlpha(alpha)
    p = cv.beginPath()
    p.moveTo(*ctx.P(*pts[0]))
    for xy in pts[1:]:
        p.lineTo(*ctx.P(*xy))
    cv.drawPath(p, stroke=1, fill=0)
    cv.restoreState()


def ink_outline(cv, ctx, geom, rng, lw=1.3, color=None, alpha=1.0, amp=0.02):
    for poly in O.polygons(geom):
        for ring in [poly.exterior] + list(poly.interiors):
            pts = list(ring.coords)[:-1]
            if len(pts) < 3:
                continue
            w = wobble(pts, rng, amp, True)
            ink_line(cv, ctx, w + [w[0]], lw, color, alpha)


# ------------------------------------------------------------ soft light and shade
def soft_shadow(cv, ctx, geom, dx=0.22, dy=0.28, spread=0.35, alpha=0.38, steps=6, color=None):
    """Blurred cast shadow: stacked buffers of the translated shape."""
    if geom is None or geom.is_empty:
        return
    g = translate(geom, dx, dy)
    a = 1 - (1 - alpha) ** (1.0 / steps)
    cv.saveState()
    cv.setFillColor(color or SHADOW)
    cv.setFillAlpha(a)
    for i in range(steps):
        r = spread * ((i + 0.5) / steps - 0.35)
        gi = g.buffer(r, resolution=6) if r else g
        if not gi.is_empty:
            cv.drawPath(gpath(cv, ctx, gi), fill=1, stroke=0, fillMode=FILL_EVEN_ODD)
    cv.restoreState()


def edge_wash(cv, ctx, geom, color, width=0.45, alpha=0.35, steps=5):
    """Watercolour pooling: colour darkens toward the inside of the edge."""
    if geom is None or geom.is_empty:
        return
    a = 1 - (1 - alpha) ** (1.0 / steps)
    cv.saveState()
    cv.clipPath(gpath(cv, ctx, geom), stroke=0, fill=0, fillMode=FILL_EVEN_ODD)
    cv.setStrokeColor(color)
    cv.setStrokeAlpha(a)
    cv.setLineJoin(1)
    path = gpath(cv, ctx, geom)
    for i in range(steps):
        cv.setLineWidth(2 * width * ctx.s * (i + 1) / steps)
        cv.drawPath(path, stroke=1, fill=0)
    cv.restoreState()


def glow(cv, ctx, cx, cy, radius, color=None, alpha=0.3, steps=7, squash=1.0):
    """Soft round pool of light (or colour) centred at grid (cx, cy)."""
    a = 1 - (1 - alpha) ** (1.0 / steps)
    cv.saveState()
    cv.setFillColor(color or WARM)
    cv.setFillAlpha(a)
    x, y = ctx.P(cx, cy)
    for i in range(steps):
        r = radius * ctx.s * (i + 1) / steps
        cv.ellipse(x - r, y - r * squash, x + r, y + r * squash, fill=1, stroke=0)
    cv.restoreState()


def vignette(cv, ctx, depth=4.0, alpha=0.45, steps=10, color=None):
    """Darkening toward the edges of the playable area."""
    a = 1 - (1 - alpha) ** (1.0 / steps)
    cols, rows = ctx.sheet.cols, ctx.sheet.rows
    outer = box(-1, -1, cols + 1, rows + 1)
    cv.saveState()
    cv.setFillColor(color or Color(0.16, 0.14, 0.10))
    cv.setFillAlpha(a)
    for i in range(steps):
        d = depth * (i + 1) / steps
        inner = box(d, d, cols - d, rows - d).buffer(d * 0.8, resolution=8).intersection(
            box(0.15 * d, 0.15 * d, cols - 0.15 * d, rows - 0.15 * d))
        ring = outer.difference(inner)
        cv.drawPath(gpath(cv, ctx, ring), fill=1, stroke=0, fillMode=FILL_EVEN_ODD)
    cv.restoreState()


def light_shafts(cv, ctx, rng, n=4, alpha=0.16, angle=-35):
    """Diagonal soft bands of sunlight from the north-west."""
    cols, rows = ctx.sheet.cols, ctx.sheet.rows
    t = math.radians(angle)
    ux, uy = math.cos(t), -math.sin(t)
    for _ in range(n):
        cx, cy = rng.uniform(4, cols - 4), rng.uniform(3, rows - 3)
        w = rng.uniform(1.5, 3.5)
        L = 60
        steps = 5
        a = 1 - (1 - alpha) ** (1.0 / steps)
        cv.saveState()
        cv.setFillColor(C["sun"])
        cv.setFillAlpha(a)
        for i in range(steps):
            ww = w * (i + 1) / steps
            nx, ny = -uy * ww, ux * ww
            poly = Polygon([(cx - ux * L + nx, cy - uy * L + ny), (cx + ux * L + nx, cy + uy * L + ny),
                            (cx + ux * L - nx, cy + uy * L - ny), (cx - ux * L - nx, cy - uy * L - ny)])
            cv.drawPath(gpath(cv, ctx, poly), fill=1, stroke=0)
        cv.restoreState()


# ------------------------------------------------------------ grass edge
def scallop(geom, rng, size=0.16):
    """Bumpy, tufted outline: the shape plus small circles along its edge."""
    pts = []
    for poly in O.polygons(geom):
        ring = poly.exterior
        L = ring.length
        k = 0.0
        while k < L:
            p = ring.interpolate(k)
            pts.append((p.x, p.y, size * rng.uniform(0.7, 1.15)))
            k += size * rng.uniform(1.2, 1.8)
    bumps = unary_union([Point(x, y).buffer(r, resolution=4) for x, y, r in pts]) if pts else Polygon()
    return O.fix(geom.union(bumps))


def grass_blades(cv, ctx, geom, rng, outward=True, every=0.22, color=None, lw=0.8, alpha=0.85):
    """Short ink strokes fanning across an edge (grass meeting dirt or water)."""
    col = color or C["grass_dark"]
    cv.saveState()
    cv.setStrokeColor(col)
    cv.setLineWidth(lw)
    cv.setLineCap(1)
    if alpha < 1:
        cv.setStrokeAlpha(alpha)
    for poly in O.polygons(geom):
        ring = poly.exterior
        L = ring.length
        k = rng.uniform(0, every)
        while k < L:
            p = ring.interpolate(k)
            q = ring.interpolate(min(L, k + 0.05))
            tx, ty = q.x - p.x, q.y - p.y
            d = math.hypot(tx, ty) or 1
            nx, ny = ty / d, -tx / d                     # right-hand normal
            test = Point(p.x + nx * 0.05, p.y + ny * 0.05)
            if poly.contains(test) == outward:
                nx, ny = -nx, -ny
            for j in range(rng.randint(2, 3)):
                a = rng.uniform(-0.6, 0.6)
                ca, sa = math.cos(a), math.sin(a)
                bx, by = nx * ca - ny * sa, nx * sa + ny * ca
                ln = rng.uniform(0.07, 0.16)
                ox = p.x + tx / d * rng.uniform(-0.05, 0.05)
                oy = p.y + ty / d * rng.uniform(-0.05, 0.05)
                cv.line(*ctx.P(ox, oy), *ctx.P(ox + bx * ln, oy + by * ln))
            k += every * rng.uniform(0.6, 1.4)
    cv.restoreState()


def dashes(cv, ctx, geom, rng, density=1.2, color=None, alpha=0.55, lw=0.8, length=0.14):
    """Short horizontal-ish ink dashes as dirt texture inside `geom`."""
    if geom is None or geom.is_empty:
        return
    minx, miny, maxx, maxy = geom.bounds
    n = int(geom.area * density)
    cv.saveState()
    cv.setStrokeColor(color or C["dirt_dark"])
    cv.setLineWidth(lw)
    cv.setLineCap(1)
    cv.setStrokeAlpha(alpha)
    from shapely.prepared import prep
    pg = prep(geom)
    for _ in range(n):
        x, y = rng.uniform(minx, maxx), rng.uniform(miny, maxy)
        if not pg.contains(Point(x, y)):
            continue
        L = length * rng.uniform(0.6, 1.4)
        a = rng.uniform(-0.25, 0.25)
        cv.line(*ctx.P(x, y), *ctx.P(x + L * math.cos(a), y + L * math.sin(a)))
    cv.restoreState()


# ------------------------------------------------------------ crowns and bushes
def lobed(cx, cy, R, rng, lobes=None):
    """Cauliflower outline: a core circle with lobes around it."""
    lobes = lobes or rng.randint(6, 9)
    parts = [Point(cx, cy).buffer(R * 0.62, resolution=8)]
    a0 = rng.uniform(0, 2 * math.pi)
    for k in range(lobes):
        a = a0 + 2 * math.pi * k / lobes + rng.uniform(-0.2, 0.2)
        d = R * rng.uniform(0.5, 0.62)
        parts.append(Point(cx + d * math.cos(a), cy + d * math.sin(a)).buffer(R * rng.uniform(0.36, 0.46),
                                                                                resolution=6))
    return unary_union(parts), a0, lobes


def crown(cv, ctx, cx, cy, R, rng, base=None, dark=None, light=None, lowink=False, trunk=True):
    g, a0, lobes = lobed(cx, cy, R, rng)
    if lowink:
        fill(cv, ctx, g, C["paper"])
        ink_outline(cv, ctx, g, rng, 0.9, C["lowink_line"])
    else:
        fill(cv, ctx, g, base or C["canopy"])
        shade = O.fix(g.difference(translate(g, -0.28 * R, -0.28 * R)))
        fill(cv, ctx, shade, dark or C["canopy_dark"], 0.75)
        hi = O.fix(g.intersection(translate(g.buffer(-0.3 * R), -0.16 * R, -0.16 * R)))
        fill(cv, ctx, hi, light or C["canopy_light"], 0.55)
        # inner curls following the lobes
        for k in range(lobes):
            a = a0 + 2 * math.pi * k / lobes
            d = R * 0.42
            px, py = cx + d * math.cos(a), cy + d * math.sin(a)
            r = R * 0.22
            pts = [(px + r * math.cos(a + math.pi * 0.4 + t), py + r * math.sin(a + math.pi * 0.4 + t))
                   for t in [i * 0.35 for i in range(6)]]
            ink_line(cv, ctx, pts, 0.6, dark or C["canopy_dark"], 0.8)
        ink_outline(cv, ctx, g, rng, 1.25, INK, 0.9, 0.012)
    if trunk:
        x, y = ctx.P(cx, cy)
        cv.setFillColor(C["trunk"] if not lowink else C["lowink_line"])
        cv.circle(x, y, 0.055 * ctx.s, fill=1, stroke=0)
    return g


def pine(cv, ctx, cx, cy, R, rng, lowink=False):
    """Conifer from above: star-shaped tiers with radial ink needles."""
    tiers = ((1.0, C["canopy_dark"]), (0.72, C["canopy"]), (0.42, C["canopy_light"]))
    out = None
    for ti, (sc, col) in enumerate(tiers):
        n = 14
        rot = rng.uniform(0, 1)
        pts = []
        for i in range(n * 2):
            a = 2 * math.pi * (i / 2 + rot) / n
            rr = R * sc * (1.0 if i % 2 == 0 else 0.68) * rng.uniform(0.94, 1.05)
            pts.append((cx + rr * math.cos(a), cy + rr * math.sin(a)))
        g = O.fix(Polygon(pts))
        if ti == 0:
            out = g
        if lowink:
            if ti == 0:
                fill(cv, ctx, g, C["paper"])
                ink_outline(cv, ctx, g, rng, 0.8, C["lowink_line"], amp=0)
            continue
        fill(cv, ctx, g, col)
        if ti == 0:
            fill(cv, ctx, O.fix(g.difference(translate(g, -0.25 * R, -0.25 * R))), SHADOW, 0.25)
            ink_outline(cv, ctx, g, rng, 1.1, INK, 0.9, 0)
    if not lowink:
        for i in range(10):
            a = 2 * math.pi * i / 10 + rng.uniform(-0.1, 0.1)
            ink_line(cv, ctx, [(cx, cy), (cx + 0.8 * R * math.cos(a), cy + 0.8 * R * math.sin(a))], 0.5,
                     C["canopy_dark"], 0.7)
    x, y = ctx.P(cx, cy)
    cv.setFillColor(C["trunk"] if not lowink else C["lowink_line"])
    cv.circle(x, y, 0.05 * ctx.s, fill=1, stroke=0)
    return out


# ------------------------------------------------------------ rock face
def rock_face(cv, ctx, outer, inner, rng, base=None, lowink=False, step=0.42):
    """Cliff or steep bank seen from above: faceted slabs between the top
    edge (inner ring) and the foot (outer ring), shaded away from the light,
    with ink facet edges and cracks."""
    from shapely.ops import nearest_points
    rings = [p.exterior for p in O.polygons(inner)]
    out_b = unary_union([p.exterior for p in O.polygons(outer)])
    base = base or C["bank"]
    for ring in rings:
        L = ring.length
        ts = [0.0]
        while ts[-1] < L:
            ts.append(min(L, ts[-1] + step * rng.uniform(0.55, 1.6)))
        pts = []
        for t in ts:
            p = ring.interpolate(t)
            q = nearest_points(out_b, p)[0]
            # foot of each slab wanders sideways a little: jagged, not radial
            tx = (q.x - p.x)
            ty = (q.y - p.y)
            j = rng.uniform(-0.18, 0.18)
            q = Point(q.x - ty * j, q.y + tx * j)
            pts.append((p, q))
        for (p0, q0), (p1, q1) in zip(pts, pts[1:]):
            f0, f1 = rng.uniform(0.3, 0.65), rng.uniform(0.3, 0.65)
            m0 = (p0.x + (q0.x - p0.x) * f0, p0.y + (q0.y - p0.y) * f0)
            m1 = (p1.x + (q1.x - p1.x) * f1, p1.y + (q1.y - p1.y) * f1)
            dx, dy = (q0.x + q1.x - p0.x - p1.x) / 2, (q0.y + q1.y - p0.y - p1.y) / 2
            d = math.hypot(dx, dy) or 1
            face = -(dx / d * LIGHT_DIR[0] + dy / d * LIGHT_DIR[1])      # 1 = facing away from light
            top = O.fix(Polygon([(p0.x, p0.y), (p1.x, p1.y), m1, m0]))
            low = O.fix(Polygon([m0, m1, (q1.x, q1.y), (q0.x, q0.y)]))
            if lowink:
                ink_line(cv, ctx, [(p0.x, p0.y), m0, (q0.x, q0.y)], 0.6, C["lowink_line"])
                continue
            tone = rng.uniform(-0.06, 0.06)
            if not top.is_empty:
                fill(cv, ctx, top, C["rock_light"], 0.5)
                fill(cv, ctx, top, SHADOW, max(0.0, 0.18 * face + tone))
            if not low.is_empty:
                fill(cv, ctx, low, base)
                fill(cv, ctx, low, SHADOW, max(0.0, 0.18 + 0.35 * face + tone))
                for k in range(rng.randint(1, 3)):      # striations down the face
                    u = rng.uniform(0.2, 0.8)
                    a_ = (m0[0] + (m1[0] - m0[0]) * u, m0[1] + (m1[1] - m0[1]) * u)
                    ln = rng.uniform(0.3, 0.75)
                    ink_line(cv, ctx, [a_, (a_[0] + dx * ln, a_[1] + dy * ln)], 0.45, INK, 0.45)
            ink_line(cv, ctx, wobble([(p0.x, p0.y), m0, (q0.x, q0.y)], rng, 0.025), 0.85, INK, 0.8)
            ink_line(cv, ctx, wobble([m0, m1], rng, 0.02), 0.6, INK, 0.55)
            if rng.random() < 0.3:     # crack across the top facet
                cx_, cy_ = ((p0.x + p1.x) / 2 + m0[0] + m1[0]) / 3 * 1.0, ((p0.y + p1.y) / 2 + m0[1] + m1[1]) / 3
                ink_line(cv, ctx, wobble([(cx_ - dy / d * 0.12, cy_ + dx / d * 0.12),
                                          (cx_ + dy / d * 0.1, cy_ - dx / d * 0.1)], rng, 0.03), 0.5, INK, 0.6)
    ink_outline(cv, ctx, inner, rng, 1.6 if not lowink else 0.9, INK if not lowink else C["lowink_line"])
    ink_outline(cv, ctx, outer, rng, 1.0 if not lowink else 0.7, INK if not lowink else C["lowink_line"], 0.8)
