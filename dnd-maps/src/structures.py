"""Hand-inked, painted finish (#471): warm ink outlines, soft south-east cast
shadows, lit north-west / shaded south-east faces, textured roofs (layer 05),
floor-plan interiors (layer 22), cobbles, palisade stakes, hedges, crop rows,
plank bridges, props, a watercolour wash and an edge vignette.

Geometry stays in grid units (x east, y south) until `ctx.P` converts it;
all randomness comes from `ctx.rng(salt)` so rebuilds are byte-stable."""
import math

from reportlab.lib.colors import Color, HexColor

from maplib.grid import rng_for
from mapdata import building_nw

INK = HexColor("#3b2a1e")
INK_SOFT = HexColor("#6b5440")
SHADOW = Color(0.10, 0.08, 0.06)

ROOF = {   # base, dark, light
    "thatch": (HexColor("#c8a35a"), HexColor("#8a672e"), HexColor("#e6cb88")),
    "shingle": (HexColor("#8b5b3e"), HexColor("#5a3823"), HexColor("#b07a55")),
    "stone": (HexColor("#8f8e93"), HexColor("#5e5d64"), HexColor("#b7b6ba")),
}
WOOD = HexColor("#a67c4e")
WOOD_DARK = HexColor("#6e4b2a")
WOOD_LIGHT = HexColor("#c79e6c")
PLANK_FLOOR = HexColor("#b48a5a")
FLAG = HexColor("#c6bba6")
FLAG_DARK = HexColor("#8f8573")
WALL_STONE = HexColor("#cfc4b0")
WALL_TIMBER = HexColor("#7a5434")
FIRE = HexColor("#f0a43a")
FIRE_CORE = HexColor("#fde58a")
CLOTH = [HexColor("#9c4a3c"), HexColor("#4f6d8c"), HexColor("#6b7f4a"), HexColor("#8a6a9a"), HexColor("#b08a3c")]
COBBLE = [HexColor("#b3aa99"), HexColor("#a39a89"), HexColor("#bfb6a5"), HexColor("#9a917f")]
CABBAGE = HexColor("#7fa357")
CABBAGE_LIGHT = HexColor("#b4d07c")
SOIL = HexColor("#8f6e48")

# cast-shadow length (squares) by building type: taller buildings throw longer shadows
HEIGHT = {"tower": 0.95, "windmill": 1.0, "temple": 0.6, "hall": 0.55, "mill": 0.5, "barn": 0.5,
          "home": 0.38, "shop": 0.38, "forge": 0.3, "stall": 0.2, "well": 0.15, "bridge": 0.2, "gate": 0.45}

STONE_KEYS = ("temple", "watchtower", "chapel", "forge", "well", "granary", "windmill", "mill", "tower",
              "guard", "keep", "shrine", "gate")
CHIMNEY_KEYS = ("cottage", "tavern", "bakery", "forge", "farmhouse", "apothecary", "brewhouse", "pottery",
                "village_hall", "weaver", "butcher", "cooper", "healer", "inn")


# ------------------------------------------------------------ primitives
def _path(cv, pts):
    p = cv.beginPath()
    p.moveTo(*pts[0])
    for q in pts[1:]:
        p.lineTo(*q)
    p.close()
    return p


def _poly(cv, pts, fill=None, stroke=None, lw=1.0, alpha=1.0):
    cv.saveState()
    if fill is not None:
        cv.setFillColor(fill)
        if alpha < 1:
            cv.setFillAlpha(alpha)
    if stroke is not None:
        cv.setStrokeColor(stroke)
        cv.setLineWidth(lw)
        cv.setLineJoin(1)
    cv.drawPath(_path(cv, pts), fill=1 if fill is not None else 0, stroke=1 if stroke is not None else 0)
    cv.restoreState()


def _circle(cv, x, y, r, fill=None, stroke=None, lw=1.0, alpha=1.0):
    cv.saveState()
    if fill is not None:
        cv.setFillColor(fill)
        if alpha < 1:
            cv.setFillAlpha(alpha)
    if stroke is not None:
        cv.setStrokeColor(stroke)
        cv.setLineWidth(lw)
    cv.circle(x, y, r, fill=1 if fill is not None else 0, stroke=1 if stroke is not None else 0)
    cv.restoreState()


def _wobble(pts, rng, amp):
    return [(x + rng.uniform(-amp, amp), y + rng.uniform(-amp, amp)) for x, y in pts]


def _blob_pts(x, y, r, rng, n=9, jit=0.18):
    out = []
    a0 = rng.uniform(0, 2 * math.pi)
    for i in range(n):
        a = a0 + 2 * math.pi * i / n
        rr = r * (1 + rng.uniform(-jit, jit))
        out.append((x + rr * math.cos(a), y + rr * math.sin(a)))
    return out


def _smooth_path(cv, pts):
    n = len(pts)
    mids = [((pts[i][0] + pts[(i + 1) % n][0]) / 2, (pts[i][1] + pts[(i + 1) % n][1]) / 2) for i in range(n)]
    p = cv.beginPath()
    p.moveTo(*mids[-1])
    for i in range(n):
        p0, c, p1 = mids[i - 1], pts[i], mids[i]
        p.curveTo(p0[0] + 2 / 3 * (c[0] - p0[0]), p0[1] + 2 / 3 * (c[1] - p0[1]),
                  p1[0] + 2 / 3 * (c[0] - p1[0]), p1[1] + 2 / 3 * (c[1] - p1[1]), p1[0], p1[1])
    p.close()
    return p


def _soft_shadow(cv, pts, s, off=0.2, alpha=0.11, steps=4):
    """Stacked translucent copies offset to the south-east (x+, y- in points)."""
    for i in range(1, steps + 1):
        d = off * s * i / steps
        _poly(cv, [(x + d, y - d) for x, y in pts], fill=SHADOW, alpha=alpha)


def _rect_pts(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def _clip(cv, pts):
    cv.clipPath(_path(cv, pts), stroke=0, fill=0)


# ------------------------------------------------------------ prop helpers (local squares -> points)
def xf(pts, x, y, rot, s):
    """Local points in squares (u east, v NORTH, origin at the prop centre)
    rotated `rot` degrees counter-clockwise, scaled by s and moved to (x, y)
    in PDF points."""
    a = math.radians(rot)
    ca, sa = math.cos(a), math.sin(a)
    return [(x + (u * ca - v * sa) * s, y + (u * sa + v * ca) * s) for u, v in pts]


def xc(u, v, x, y, rot, s):
    """One local point -> PDF point (see xf)."""
    return xf([(u, v)], x, y, rot, s)[0]


def lrect(u0, v0, u1, v1):
    """Local axis-aligned rectangle corners (squares)."""
    return [(u0, v0), (u1, v0), (u1, v1), (u0, v1)]


def shape(cv, pts, fill=None, stroke=INK, lw=0.8, alpha=1.0, shadow=0.0, s=72.0):
    """Filled, inked polygon in PDF points with an optional soft shadow
    (`shadow` = offset in squares; 0 for none)."""
    if shadow:
        _soft_shadow(cv, pts, s, off=shadow, alpha=0.13, steps=3)
    _poly(cv, pts, fill=fill, stroke=stroke, lw=lw, alpha=alpha)


def blob(cv, x, y, r, rng, fill, stroke=INK, lw=0.6, n=9, jit=0.18, alpha=1.0):
    """Smooth irregular blob of radius r (points) at (x, y) points."""
    cv.saveState()
    cv.setFillColor(fill)
    if alpha < 1:
        cv.setFillAlpha(alpha)
    if stroke is not None:
        cv.setStrokeColor(stroke)
        cv.setLineWidth(lw)
    cv.drawPath(_smooth_path(cv, _blob_pts(x, y, r, rng, n, jit)), fill=1, stroke=1 if stroke is not None else 0)
    cv.restoreState()


def line(cv, p0, p1, color=INK, lw=0.8, alpha=1.0):
    cv.saveState()
    cv.setStrokeColor(color)
    cv.setLineWidth(lw)
    cv.setLineCap(1)
    if alpha < 1:
        cv.setStrokeAlpha(alpha)
    cv.line(p0[0], p0[1], p1[0], p1[1])
    cv.restoreState()


def glow(cv, x, y, r, color=None, alpha=0.18, steps=5):
    """Warm light pool: concentric translucent circles, radius r points."""
    for i in range(steps):
        _circle(cv, x, y, r * (1 - i / (steps + 1.0)), fill=color or FIRE_CORE, alpha=alpha / steps * 1.6)


# ------------------------------------------------------------ buildings: shared
def _bldg(ctx, b):
    c0, r0 = building_nw(b)
    w, h = (b["h"], b["w"]) if b.get("rot", 0) == 90 else (b["w"], b["h"])
    return c0, r0, w, h


def _kind(key):
    k = key.lower()
    for name, words in (
            ("well", ("well",)), ("stall", ("stall",)), ("bridge", ("bridge",)), ("gate", ("gate",)),
            ("windmill", ("windmill",)), ("tower", ("watchtower", "tower", "lighthouse", "beacon")),
            ("temple", ("temple", "chapel", "shrine")), ("forge", ("forge", "smith")),
            ("hall", ("tavern", "inn", "hall", "mead")), ("barn", ("barn", "stable", "farmyard", "byre", "corral")),
            ("mill", ("watermill", "granary", "brewhouse", "mill")),
            ("shop", ("store", "bakery", "butcher", "cooper", "pottery", "carpenter", "tannery", "chandlery",
                      "market")),
    ):
        if any(wd in k for wd in words):
            return name
    return "home"


# ------------------------------------------------------------ layer 04 footprints
def footprints(cv, ctx):
    import modelplan
    from maplib import symbols as S
    s = ctx.s
    for b in ctx.m.buildings:
        c0, r0, w, h = _bldg(ctx, b)
        x0, y1 = ctx.P(c0, r0)
        x1, y0 = ctx.P(c0 + w, r0 + h)
        pts = _rect_pts(x0, y0, x1, y1)
        # outline only, so the interiors (layer 22) or the terrain show through; corner ticks
        # mark where a printed model's base edge lands
        _poly(cv, pts, stroke=INK, lw=1.2, alpha=1.0)
        q = 0.18 * s
        for cx, cy, dx, dy in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)):
            line(cv, (cx, cy), (cx + dx * q, cy), INK, lw=2.6)
            line(cv, (cx, cy), (cx, cy + dy * q), INK, lw=2.6)
        for d in b.get("doors", []):
            off = float(d.get("at", int(d.get("offset", 0)) + 0.5))      # `at`: exact place of the door along its side
            side = d["side"]
            gx, gy = {"n": (c0 + off, r0), "s": (c0 + off, r0 + h), "w": (c0, r0 + off), "e": (c0 + w, r0 + off)}[side]
            if d.get("open"):              # an opening without a door leaf or step
                continue
            # door step slab just outside the wall
            dx, dy = {"n": (0, -1), "s": (0, 1), "w": (-1, 0), "e": (1, 0)}[side]
            hw, dp = 0.3, 0.14
            if side in "ns":
                q = [ctx.P(gx - hw, gy), ctx.P(gx + hw, gy), ctx.P(gx + hw, gy + dy * dp), ctx.P(gx - hw, gy + dy * dp)]
            else:
                q = [ctx.P(gx, gy - hw), ctx.P(gx, gy + hw), ctx.P(gx + dx * dp, gy + hw), ctx.P(gx + dx * dp, gy - hw)]
            if modelplan.uses_plan(ctx.m, b):     # the plan shows the door itself, often behind a yard: mark the way in
                tip = [(gx - 0.17 * dy, gy + 0.17 * dx), (gx + 0.17 * dy, gy - 0.17 * dx), (gx - 0.2 * dx, gy - 0.2 * dy)]
                _poly(cv, [ctx.P(*xy) for xy in tip], fill=HexColor("#f2d36b"), stroke=INK, lw=1.0)
                continue
            _poly(cv, q, fill=FLAG, stroke=INK, lw=0.8)
            S.door(cv, *ctx.P(gx, gy), s, horizontal=side in "ns")


def _infernal(cv, ctx, b, i, top):
    """Draw building i with its Infernal Citadel plan (#1447) or model plan if it has one; True when drawn."""
    import infernal
    if b["key"] in infernal.PLANS:
        infernal.draw_plan(cv, ctx, b, i, top)
        return True
    import steppe
    if b["key"] in steppe.PLANS:                  # Steppe Nomad Camp (#2375)
        steppe.draw_plan(cv, ctx, b, i, top)
        return True
    import modelplan
    if modelplan.uses_plan(ctx.m, b):             # plans cut from the dnd-minis models (#31, #32, #35 to #38)
        modelplan.draw_plan(cv, ctx, b, i, top)
        return True
    return False


def _mine_entrance(cv, ctx, b, top):
    import under
    under.mine_entrance(cv, ctx, b, top)


# ------------------------------------------------------------ layer 05 roofs
def roofs(cv, ctx):
    rng = ctx.rng("roofs-style")
    s = ctx.s
    for i, b in enumerate(ctx.m.buildings):
        if _infernal(cv, ctx, b, i, True):
            continue
        if b["key"] == "mtn_mine_entrance":
            _mine_entrance(cv, ctx, b, top=True)
            continue
        c0, r0, w, h = _bldg(ctx, b)
        kind = _kind(b["key"])
        x0, y1 = ctx.P(c0 + 0.04, r0 + 0.04)
        x1, y0 = ctx.P(c0 + w - 0.04, r0 + h - 0.04)
        if kind == "well":
            _well(cv, ctx, c0, r0, rng)
        elif kind == "stall":
            _stall_canopy(cv, x0, y0, x1, y1, s, rng)
        elif kind in ("bridge", "gate"):
            _deck(cv, x0, y0, x1, y1, s, rng, rails=kind == "bridge")
        elif kind == "windmill":
            _windmill_top(cv, (x0 + x1) / 2, (y0 + y1) / 2, min(x1 - x0, y1 - y0) / 2, s, rng)
        elif kind == "tower":
            _tower_top(cv, x0, y0, x1, y1, s, rng)
        else:
            mat = b.get("roof", "thatch")
            _hip_roof(cv, x0, y0, x1, y1, s, rng, mat if mat in ROOF else "thatch",
                      chimney=any(k in b["key"] for k in CHIMNEY_KEYS), height=HEIGHT.get(kind, 0.4))


def _hip_roof(cv, x0, y0, x1, y1, s, rng, mat, chimney=False, height=0.4):
    base, dark, light = ROOF[mat]
    outer = _rect_pts(x0, y0, x1, y1)
    _soft_shadow(cv, outer, s, off=height, alpha=0.075, steps=7)
    W, H = x1 - x0, y1 - y0
    ym, xm = (y0 + y1) / 2, (x0 + x1) / 2
    if W >= H:
        hh = H / 2
        ra, rb = (x0 + hh, ym), (x1 - hh, ym)
        facets = {"n": [(x0, y1), (x1, y1), rb, ra], "s": [(x0, y0), ra, rb, (x1, y0)],
                  "w": [(x0, y0), (x0, y1), ra], "e": [(x1, y0), rb, (x1, y1)]}
    else:
        hw = W / 2
        ra, rb = (xm, y1 - hw), (xm, y0 + hw)
        facets = {"w": [(x0, y0), (x0, y1), ra, rb], "e": [(x1, y0), rb, ra, (x1, y1)],
                  "n": [(x0, y1), (x1, y1), ra], "s": [(x0, y0), rb, (x1, y0)]}
    tone = {"n": (light, 0.55), "w": (light, 0.3), "e": (dark, 0.25), "s": (dark, 0.42)}
    _poly(cv, outer, fill=base)
    for side, pts in facets.items():
        col, a = tone[side]
        _poly(cv, pts, fill=col, alpha=a)
        cv.saveState()
        _clip(cv, pts)
        bx = [q[0] for q in pts]
        by = [q[1] for q in pts]
        _roof_texture(cv, side, min(bx), min(by), max(bx), max(by), s, rng, mat, dark, light)
        cv.restoreState()
    # ridge and hips
    cv.saveState()
    cv.setStrokeColor(INK)
    cv.setLineWidth(1.3)
    cv.setLineCap(1)
    cv.line(*ra, *rb)
    if W >= H:
        for c, r in (((x0, y0), ra), ((x0, y1), ra), ((x1, y0), rb), ((x1, y1), rb)):
            cv.line(*c, *r)
    else:
        for c, r in (((x0, y1), ra), ((x1, y1), ra), ((x0, y0), rb), ((x1, y0), rb)):
            cv.line(*c, *r)
    cv.restoreState()
    _poly(cv, outer, stroke=INK, lw=1.9)
    if chimney:
        cx = ra[0] + (rb[0] - ra[0]) * 0.25 + (0.18 * s if W < H else 0)
        cy = ra[1] + (rb[1] - ra[1]) * 0.25 + (0.18 * s if W >= H else 0)
        q = 0.11 * s
        cp = _rect_pts(cx - q, cy - q, cx + q, cy + q)
        _soft_shadow(cv, cp, s, off=0.12, alpha=0.14, steps=3)
        _poly(cv, cp, fill=WALL_STONE, stroke=INK, lw=1.0)
        _poly(cv, _rect_pts(cx - q * 0.45, cy - q * 0.45, cx + q * 0.45, cy + q * 0.45), fill=HexColor("#2c241c"))


def _roof_texture(cv, side, x0, y0, x1, y1, s, rng, mat, dark, light):
    """Courses parallel to the facet's eave, with staggered joints (shingle,
    slate) or straw strokes (thatch)."""
    horiz = side in ("n", "s")
    lo, hi = (y0, y1) if horiz else (x0, x1)
    a0, a1 = (x0, x1) if horiz else (y0, y1)
    step = {"thatch": 0.075, "shingle": 0.11, "stone": 0.13}[mat] * s
    cv.setLineCap(1)
    k, row = lo + step * 0.5, 0
    while k < hi:
        cv.setStrokeColor(dark)
        cv.setStrokeAlpha(0.55)
        cv.setLineWidth(0.6)
        if mat == "thatch":
            cv.setStrokeColor(dark if row % 3 else light)
            cv.setStrokeAlpha(0.5 if row % 3 else 0.7)
            t = a0 + rng.uniform(0, 2)
            p = cv.beginPath()
            while t < a1:
                L = rng.uniform(0.5, 1.0) * step
                if horiz:
                    p.moveTo(t, k - L / 2)
                    p.lineTo(t + rng.uniform(-0.6, 0.6), k + L / 2)
                else:
                    p.moveTo(k - L / 2, t)
                    p.lineTo(k + L / 2, t + rng.uniform(-0.6, 0.6))
                t += rng.uniform(2.4, 4.0)
            cv.drawPath(p, fill=0, stroke=1)
        else:
            if horiz:
                cv.line(a0, k, a1, k)
            else:
                cv.line(k, a0, k, a1)
            joint = step * (1.4 if mat == "shingle" else 1.8)
            t = a0 + (joint / 2 if row % 2 else 0) + rng.uniform(0, 0.2 * joint)
            while t < a1:
                if horiz:
                    cv.line(t, k, t, k - step)
                else:
                    cv.line(k, t, k - step, t)
                t += joint * rng.uniform(0.85, 1.15)
        k += step
        row += 1
    cv.setStrokeAlpha(1)


def _well(cv, ctx, c0, r0, rng):
    s = ctx.s
    x, y = ctx.P(c0 + 0.5, r0 + 0.5)
    _soft_shadow(cv, _blob_pts(x, y, 0.42 * s, rng, 14, 0.02), s, off=0.18, alpha=0.12, steps=4)
    _circle(cv, x, y, 0.42 * s, fill=WALL_STONE, stroke=INK, lw=1.6)
    cv.saveState()
    cv.setStrokeColor(INK_SOFT)
    cv.setLineWidth(0.7)
    for i in range(12):
        a = 2 * math.pi * i / 12 + rng.uniform(-0.05, 0.05)
        cv.line(x + 0.27 * s * math.cos(a), y + 0.27 * s * math.sin(a), x + 0.42 * s * math.cos(a),
                y + 0.42 * s * math.sin(a))
    cv.restoreState()
    _circle(cv, x, y, 0.27 * s, fill=HexColor("#2f4f5f"), stroke=INK, lw=1.0)
    _circle(cv, x - 0.08 * s, y + 0.08 * s, 0.08 * s, fill=HexColor("#7fa9b8"), alpha=0.5)
    # crank beam
    cv.saveState()
    cv.setStrokeColor(WOOD_DARK)
    cv.setLineWidth(3)
    cv.line(x - 0.45 * s, y, x + 0.45 * s, y)
    cv.restoreState()


def _stall_canopy(cv, x0, y0, x1, y1, s, rng):
    pts = _rect_pts(x0, y0, x1, y1)
    _soft_shadow(cv, pts, s, off=0.25, alpha=0.1, steps=4)
    _poly(cv, pts, fill=HexColor("#efe2c4"))
    cv.saveState()
    _clip(cv, pts)
    long_y = (y1 - y0) > (x1 - x0)
    n = 6
    for i in range(n):
        if i % 2:
            continue
        if long_y:
            yy = y0 + (y1 - y0) * i / n
            _poly(cv, _rect_pts(x0, yy, x1, yy + (y1 - y0) / n), fill=CLOTH[0])
        else:
            xx = x0 + (x1 - x0) * i / n
            _poly(cv, _rect_pts(xx, y0, xx + (x1 - x0) / n, y1), fill=CLOTH[0])
    _poly(cv, _rect_pts((x0 + x1) / 2, y0, x1, y1) if long_y else _rect_pts(x0, y0, x1, (y0 + y1) / 2),
          fill=SHADOW, alpha=0.18)
    cv.restoreState()
    _poly(cv, pts, stroke=INK, lw=1.6)


def _deck(cv, x0, y0, x1, y1, s, rng, rails=True):
    pts = _rect_pts(x0, y0, x1, y1)
    _soft_shadow(cv, pts, s, off=0.22, alpha=0.14, steps=4)
    _poly(cv, pts, fill=WOOD)
    along_x = (x1 - x0) >= (y1 - y0)
    cv.saveState()
    _clip(cv, pts)
    cv.setStrokeColor(WOOD_DARK)
    cv.setLineWidth(0.8)
    k = (x0 if along_x else y0) + rng.uniform(4, 7)
    end = x1 if along_x else y1
    while k < end:
        if along_x:
            cv.line(k + rng.uniform(-0.6, 0.6), y0, k + rng.uniform(-0.6, 0.6), y1)
        else:
            cv.line(x0, k + rng.uniform(-0.6, 0.6), x1, k + rng.uniform(-0.6, 0.6))
        if rng.random() < 0.3:
            _poly(cv, _rect_pts(k - 4, y0, k, y1) if along_x else _rect_pts(x0, k - 4, x1, k),
                  fill=WOOD_LIGHT, alpha=0.35)
        k += rng.uniform(5.5, 7.5)
    cv.restoreState()
    if rails:
        r = 0.09 * s
        for side in (0, 1):
            if along_x:
                yy = y1 - r if side == 0 else y0
                rp = _rect_pts(x0, yy, x1, yy + r)
            else:
                xx = x0 if side == 0 else x1 - r
                rp = _rect_pts(xx, y0, xx + r, y1)
            _poly(cv, rp, fill=WOOD_DARK, stroke=INK, lw=0.7)
        for px, py in ((x0, y0), (x1, y0), (x0, y1), (x1, y1)):
            q = 0.08 * s
            px = min(max(px, x0 + q), x1 - q)
            py = min(max(py, y0 + q), y1 - q)
            _poly(cv, _rect_pts(px - q, py - q, px + q, py + q), fill=WOOD_DARK, stroke=INK, lw=0.9)
    _poly(cv, pts, stroke=INK, lw=1.5)


def _windmill_top(cv, x, y, R, s, rng):
    pts = _blob_pts(x, y, R * 0.62, rng, 16, 0.01)
    _soft_shadow(cv, pts, s, off=0.3, alpha=0.11, steps=5)
    base, dark, light = ROOF["thatch"]
    _circle(cv, x, y, R * 0.62, fill=base, stroke=INK, lw=1.6)
    cv.saveState()
    cv.setStrokeColor(dark)
    cv.setStrokeAlpha(0.6)
    cv.setLineWidth(0.6)
    for i in range(36):
        a = 2 * math.pi * i / 36
        cv.line(x, y, x + R * 0.62 * math.cos(a), y + R * 0.62 * math.sin(a))
    cv.restoreState()
    _poly(cv, [(x, y), (x + R * 0.62, y), (x + R * 0.44, y - R * 0.44), (x, y - R * 0.62)], fill=SHADOW, alpha=0.18)
    # four sails, as lattice frames
    for k in range(4):
        a = math.radians(45 + 90 * k)
        ca, sa = math.cos(a), math.sin(a)
        L, wd = R * 0.97, R * 0.2
        p0 = (x + ca * R * 0.18, y + sa * R * 0.18)
        p1 = (x + ca * L, y + sa * L)
        nx, ny = -sa * wd, ca * wd
        sail = [p0, p1, (p1[0] + nx, p1[1] + ny), (p0[0] + nx, p0[1] + ny)]
        _soft_shadow(cv, sail, s, off=0.15, alpha=0.08, steps=3)
        _poly(cv, sail, fill=HexColor("#e9dfc6"), stroke=INK, lw=0.8)
        cv.saveState()
        cv.setStrokeColor(WOOD_DARK)
        cv.setLineWidth(0.5)
        for t in range(1, 6):
            f = t / 6
            q0 = (p0[0] + (p1[0] - p0[0]) * f, p0[1] + (p1[1] - p0[1]) * f)
            cv.line(*q0, q0[0] + nx, q0[1] + ny)
        cv.setLineWidth(1.6)
        cv.line(*p0, *p1)
        cv.restoreState()
    _circle(cv, x, y, 0.07 * s, fill=WOOD_DARK, stroke=INK, lw=0.8)


def _tower_top(cv, x0, y0, x1, y1, s, rng):
    pts = _rect_pts(x0, y0, x1, y1)
    _soft_shadow(cv, pts, s, off=0.45, alpha=0.1, steps=6)
    _poly(cv, pts, fill=WALL_STONE)
    t = 0.16 * s
    _flagstones(cv, x0 + t, y0 + t, x1 - t, y1 - t, s, rng)
    # parapet with merlons
    cv.saveState()
    _clip(cv, pts)
    _poly(cv, pts, stroke=FLAG_DARK, lw=2 * t)
    cv.restoreState()
    m = 0.2 * s
    for xx in _spaced(x0, x1, m):
        for yy in (y0, y1 - t):
            _poly(cv, _rect_pts(xx, yy, xx + m * 0.55, yy + t), fill=WALL_STONE, stroke=INK, lw=0.6)
    for yy in _spaced(y0, y1, m):
        for xx in (x0, x1 - t):
            _poly(cv, _rect_pts(xx, yy, xx + t, yy + m * 0.55), fill=WALL_STONE, stroke=INK, lw=0.6)
    _poly(cv, _rect_pts(x0 + t, y0 + t, x1 - t, y1 - t), stroke=INK, lw=1.0)
    # trapdoor
    cx, cy = x0 + t + 0.35 * s, y1 - t - 0.35 * s
    _poly(cv, _rect_pts(cx - 0.17 * s, cy - 0.17 * s, cx + 0.17 * s, cy + 0.17 * s), fill=WOOD, stroke=INK, lw=0.8)
    _poly(cv, pts, stroke=INK, lw=1.9)


def _spaced(a, b, step):
    out = []
    k = a
    while k + step * 0.5 < b:
        out.append(k)
        k += step
    return out


# ------------------------------------------------------------ floors and walls
def _planks(cv, x0, y0, x1, y1, s, rng, along_x=True):
    _poly(cv, _rect_pts(x0, y0, x1, y1), fill=PLANK_FLOOR)
    cv.saveState()
    _clip(cv, _rect_pts(x0, y0, x1, y1))
    cv.setStrokeColor(WOOD_DARK)
    cv.setStrokeAlpha(0.6)
    cv.setLineWidth(0.5)
    w = 0.14 * s
    k, row = (y0 if along_x else x0), 0
    end = y1 if along_x else x1
    while k < end:
        if along_x:
            cv.line(x0, k, x1, k)
        else:
            cv.line(k, y0, k, y1)
        if rng.random() < 0.25:
            if along_x:
                _poly(cv, _rect_pts(x0, k, x1, k + w), fill=WOOD_LIGHT, alpha=0.18)
            else:
                _poly(cv, _rect_pts(k, y0, k + w, y1), fill=WOOD_LIGHT, alpha=0.18)
        t = (x0 if along_x else y0) + rng.uniform(0, 0.9) * s
        stop = x1 if along_x else y1
        while t < stop:
            if along_x:
                cv.line(t, k, t, k + w)
            else:
                cv.line(k, t, k + w, t)
            t += rng.uniform(0.7, 1.3) * s
        k += w
        row += 1
    cv.restoreState()


def _flagstones(cv, x0, y0, x1, y1, s, rng):
    _poly(cv, _rect_pts(x0, y0, x1, y1), fill=FLAG_DARK)
    cv.saveState()
    _clip(cv, _rect_pts(x0, y0, x1, y1))
    g = 0.24 * s
    yy, row = y0, 0
    while yy < y1:
        hh = g * rng.uniform(0.8, 1.1)
        xx = x0 - (g * 0.5 if row % 2 else 0)
        while xx < x1:
            ww = g * rng.uniform(0.9, 1.5)
            q = _wobble(_rect_pts(xx + 1, yy + 1, xx + ww - 1, yy + hh - 1), rng, 0.5)
            _poly(cv, q, fill=FLAG if rng.random() < 0.7 else HexColor("#d4cab6"), stroke=INK_SOFT, lw=0.4)
            xx += ww
        yy += hh
        row += 1
    cv.restoreState()


def _walls(cv, x0, y0, x1, y1, t, s, rng, stone, gaps):
    """Wall band of thickness t inside the rectangle, cut by door gaps
    [(side, centre_pt, half_width_pt)]."""
    outer = _rect_pts(x0, y0, x1, y1)
    inner = [(x0 + t, y0 + t), (x0 + t, y1 - t), (x1 - t, y1 - t), (x1 - t, y0 + t)]
    p = cv.beginPath()
    p.moveTo(*outer[0])
    for q in outer[1:]:
        p.lineTo(*q)
    p.close()
    p.moveTo(*inner[0])
    for q in inner[1:]:
        p.lineTo(*q)
    p.close()
    cv.saveState()
    cv.setFillColor(WALL_STONE if stone else WALL_TIMBER)
    cv.drawPath(p, fill=1, stroke=0)
    cv.clipPath(p, stroke=0, fill=0)
    cv.setStrokeColor(INK_SOFT if stone else WOOD_DARK)
    cv.setLineWidth(0.5)
    if stone:     # coursed blocks
        for (ax, ay, bx, by, horiz) in ((x0, y0, x1, y0 + t, True), (x0, y1 - t, x1, y1, True),
                                        (x0, y0, x0 + t, y1, False), (x1 - t, y0, x1, y1, False)):
            if horiz:
                cv.line(ax, (ay + by) / 2, bx, (ay + by) / 2)
                k, r = ax, 0
                while k < bx:
                    k += 0.18 * s * rng.uniform(0.8, 1.2)
                    yy = ay if r % 2 else (ay + by) / 2
                    cv.line(k, yy, k, yy + t / 2)
                    r += 1
            else:
                cv.line((ax + bx) / 2, ay, (ax + bx) / 2, by)
                k, r = ay, 0
                while k < by:
                    k += 0.18 * s * rng.uniform(0.8, 1.2)
                    xx = ax if r % 2 else (ax + bx) / 2
                    cv.line(xx, k, xx + t / 2, k)
                    r += 1
    else:         # timber: posts every square
        for xx in _spaced(x0, x1 + 1, s):
            _poly(cv, _rect_pts(xx, y0, xx + t, y1), fill=WOOD_DARK, alpha=0.5)
        for yy in _spaced(y0, y1 + 1, s):
            _poly(cv, _rect_pts(x0, yy, x1, yy + t), fill=WOOD_DARK, alpha=0.5)
    cv.restoreState()
    # door gaps: paint floor-coloured threshold over the wall
    for side, (cx, cy), hw in gaps:
        if side in "ns":
            yy = y1 - t if side == "n" else y0
            q = _rect_pts(cx - hw, yy - 0.5, cx + hw, yy + t + 0.5)
        else:
            xx = x0 if side == "w" else x1 - t
            q = _rect_pts(xx - 0.5, cy - hw, xx + t + 0.5, cy + hw)
        _poly(cv, q, fill=FLAG)
    cv.saveState()
    cv.setStrokeColor(INK)
    cv.setLineWidth(1.0)
    cv.drawPath(p, fill=0, stroke=1)
    cv.restoreState()
    for side, (cx, cy), hw in gaps:     # open door leaf
        L = hw * 1.7
        cv.saveState()
        cv.setStrokeColor(INK)
        cv.setFillColor(WOOD)
        cv.setLineWidth(0.8)
        if side == "s":
            q = _rect_pts(cx - hw, y0 + t, cx - hw + 3, y0 + t + L)
        elif side == "n":
            q = _rect_pts(cx - hw, y1 - t - L, cx - hw + 3, y1 - t)
        elif side == "w":
            q = _rect_pts(x0 + t, cy - hw, x0 + t + L, cy - hw + 3)
        else:
            q = _rect_pts(x1 - t - L, cy - hw, x1 - t, cy - hw + 3)
        cv.drawPath(_path(cv, q), fill=1, stroke=1)
        cv.restoreState()
    _poly(cv, outer, stroke=INK, lw=1.8)


# ------------------------------------------------------------ layer 22 interiors
class Local:
    """Interior frame: u along the door wall, v from the back wall (0) to the
    door wall (D). Converts to points."""

    def __init__(self, ctx, gx0, gy0, gx1, gy1, door):
        self.ctx, self.door = ctx, door
        self.g = (gx0, gy0, gx1, gy1)
        if door in ("n", "s"):
            self.W, self.D = gx1 - gx0, gy1 - gy0
        else:
            self.W, self.D = gy1 - gy0, gx1 - gx0

    def g_of(self, u, v):
        gx0, gy0, gx1, gy1 = self.g
        return {"s": (gx0 + u, gy0 + v), "n": (gx1 - u, gy1 - v),
                "e": (gx0 + v, gy1 - u), "w": (gx1 - v, gy0 + u)}[self.door]

    def P(self, u, v):
        return self.ctx.P(*self.g_of(u, v))

    def rect(self, u0, v0, u1, v1):
        return [self.P(u0, v0), self.P(u1, v0), self.P(u1, v1), self.P(u0, v1)]


def interiors(cv, ctx):
    s = ctx.s
    for i, b in enumerate(ctx.m.buildings):
        rng = rng_for(ctx.m.key, "interior%d" % i)
        if _infernal(cv, ctx, b, i, False):
            continue
        if b["key"] == "mtn_mine_entrance":
            _mine_entrance(cv, ctx, b, top=False)
            continue
        c0, r0, w, h = _bldg(ctx, b)
        kind = _kind(b["key"])
        x0, y1 = ctx.P(c0 + 0.04, r0 + 0.04)
        x1, y0 = ctx.P(c0 + w - 0.04, r0 + h - 0.04)
        if kind == "well":
            _well(cv, ctx, c0, r0, rng)
            continue
        if kind in ("bridge", "gate"):
            _deck(cv, x0, y0, x1, y1, s, rng, rails=kind == "bridge")
            continue
        _soft_shadow(cv, _rect_pts(x0, y0, x1, y1), s, off=HEIGHT.get(kind, 0.4), alpha=0.075, steps=7)
        cv.saveState()
        cv.setStrokeColor(SHADOW)
        cv.setStrokeAlpha(0.22)
        cv.setLineWidth(0.14 * s)
        cv.rect(x0, y0, x1 - x0, y1 - y0, fill=0, stroke=1)       # contact shadow at the wall base
        cv.restoreState()
        stone = any(k in b["key"] for k in STONE_KEYS) or b.get("roof") == "stone"
        t = (0.2 if stone else 0.15) * s
        if kind in ("temple", "tower", "forge", "mill") or stone:
            _flagstones(cv, x0, y0, x1, y1, s, rng)
        else:
            _planks(cv, x0, y0, x1, y1, s, rng, along_x=(x1 - x0) >= (y1 - y0))
        cv.saveState()                                        # occlusion on the floor along the walls
        _clip(cv, _rect_pts(x0, y0, x1, y1))
        cv.setStrokeColor(SHADOW)
        for k in range(1, 5):
            cv.setStrokeAlpha(0.07)
            cv.setLineWidth(2 * t + k * 0.09 * s)
            cv.rect(x0, y0, x1 - x0, y1 - y0, fill=0, stroke=1)
        cv.restoreState()
        doors = b.get("doors", []) or [{"side": "s", "offset": 0}]
        gaps = []
        for d in doors:
            off = int(d.get("offset", 0)) + 0.5
            side = d["side"]
            gx, gy = {"n": (c0 + off, r0), "s": (c0 + off, r0 + h), "w": (c0, r0 + off), "e": (c0 + w, r0 + off)}[side]
            gaps.append((side, ctx.P(gx, gy), 0.28 * s))
        if kind == "stall":
            _stall_counter(cv, ctx, Local(ctx, c0 + 0.1, r0 + 0.1, c0 + w - 0.1, r0 + h - 0.1, doors[0]["side"]), rng)
            _poly(cv, _rect_pts(x0, y0, x1, y1), stroke=INK, lw=1.6)
            continue
        if kind == "windmill":
            _walls(cv, x0, y0, x1, y1, t, s, rng, True, gaps)
            cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
            _millstone(cv, cx, cy, 0.45 * s)
            continue
        _walls(cv, x0, y0, x1, y1, t, s, rng, stone, gaps)
        ins = t / s + 0.04
        L = Local(ctx, c0 + 0.04 + ins, r0 + 0.04 + ins, c0 + w - 0.04 - ins, r0 + h - 0.04 - ins, doors[0]["side"])
        FURNISH.get(kind, _f_home)(cv, L, s, rng, b["key"])


# ---- furniture (local units: squares)
def _table(cv, L, u0, v0, u1, v1, s, rng, stools=True):
    pts = L.rect(u0, v0, u1, v1)
    _soft_shadow(cv, pts, s, off=0.07, alpha=0.18, steps=2)
    _poly(cv, pts, fill=WOOD, stroke=INK, lw=0.9)
    cv.saveState()
    cv.setStrokeColor(WOOD_DARK)
    cv.setLineWidth(0.4)
    along_u = (u1 - u0) >= (v1 - v0)
    for f in (0.33, 0.66):
        if along_u:
            cv.line(*L.P(u0, v0 + (v1 - v0) * f), *L.P(u1, v0 + (v1 - v0) * f))
        else:
            cv.line(*L.P(u0 + (u1 - u0) * f, v0), *L.P(u0 + (u1 - u0) * f, v1))
    cv.restoreState()
    if rng.random() < 0.6:   # mug or candle on the table
        _circle(cv, *L.P(u0 + (u1 - u0) * rng.uniform(0.25, 0.75), v0 + (v1 - v0) * 0.5), 0.04 * s,
                fill=FIRE_CORE, stroke=INK, lw=0.4)
    if stools:
        if along_u:
            n = max(1, int(round(u1 - u0)))
            for k in range(n):
                u = u0 + (k + 0.5) * (u1 - u0) / n
                for v in (v0 - 0.14, v1 + 0.14):
                    _stool(cv, L, u, v, s)
        else:
            n = max(1, int(round(v1 - v0)))
            for k in range(n):
                v = v0 + (k + 0.5) * (v1 - v0) / n
                for u in (u0 - 0.14, u1 + 0.14):
                    _stool(cv, L, u, v, s)


def _stool(cv, L, u, v, s):
    _circle(cv, *L.P(u, v), 0.08 * s, fill=WOOD_LIGHT, stroke=INK, lw=0.6)


def _bed(cv, L, u0, v0, s, rng, w=0.55, d=0.95):
    pts = L.rect(u0, v0, u0 + w, v0 + d)
    _soft_shadow(cv, pts, s, off=0.06, alpha=0.18, steps=2)
    _poly(cv, pts, fill=WOOD_DARK, stroke=INK, lw=0.8)
    _poly(cv, L.rect(u0 + 0.05, v0 + 0.05, u0 + w - 0.05, v0 + 0.25), fill=HexColor("#f2ead8"), stroke=INK, lw=0.5)
    _poly(cv, L.rect(u0 + 0.04, v0 + 0.32, u0 + w - 0.04, v0 + d - 0.04), fill=rng.choice(CLOTH), stroke=INK, lw=0.5)
    cv.saveState()
    cv.setStrokeColor(Color(1, 1, 1))
    cv.setStrokeAlpha(0.35)
    cv.setLineWidth(0.6)
    cv.line(*L.P(u0 + 0.08, v0 + 0.4), *L.P(u0 + w - 0.08, v0 + 0.4))
    cv.restoreState()


def _hearth(cv, L, u, s, rng, w=0.7, d=0.35, v=0.0):
    pts = L.rect(u - w / 2, v, u + w / 2, v + d)
    _poly(cv, pts, fill=WALL_STONE, stroke=INK, lw=0.9)
    cx, cy = L.P(u, v + d * 0.55)
    _circle(cv, cx, cy, 0.24 * s, fill=FIRE, alpha=0.25)
    _circle(cv, cx, cy, 0.13 * s, fill=FIRE, stroke=INK, lw=0.5)
    _circle(cv, cx, cy, 0.06 * s, fill=FIRE_CORE)


def _barrel(cv, x, y, s, r=0.16):
    R = r * s
    _circle(cv, x + 0.04 * s, y - 0.04 * s, R, fill=SHADOW, alpha=0.2)
    _circle(cv, x, y, R, fill=WOOD, stroke=INK, lw=0.8)
    _circle(cv, x, y, R * 0.72, stroke=WOOD_DARK, lw=0.7)
    _circle(cv, x - R * 0.25, y + R * 0.25, R * 0.3, fill=WOOD_LIGHT, alpha=0.5)


def _crate(cv, x, y, s, rng, r=0.2):
    R = r * s
    a = rng.uniform(-0.25, 0.25)
    ca, sa = math.cos(a), math.sin(a)
    pts = [(x + ca * dx - sa * dy, y + sa * dx + ca * dy) for dx, dy in ((-R, -R), (R, -R), (R, R), (-R, R))]
    _soft_shadow(cv, pts, s, off=0.06, alpha=0.2, steps=2)
    _poly(cv, pts, fill=WOOD_LIGHT, stroke=INK, lw=0.8)
    cv.saveState()
    cv.setStrokeColor(WOOD_DARK)
    cv.setLineWidth(0.8)
    cv.line(*pts[0], *pts[2])
    cv.line(*pts[1], *pts[3])
    cv.restoreState()
    ip = [(x + (px - x) * 0.82, y + (py - y) * 0.82) for px, py in pts]
    _poly(cv, ip, stroke=WOOD_DARK, lw=0.6)


def _counter(cv, L, u0, v0, u1, v1, s):
    pts = L.rect(u0, v0, u1, v1)
    _soft_shadow(cv, pts, s, off=0.06, alpha=0.2, steps=2)
    _poly(cv, pts, fill=WOOD_DARK, stroke=INK, lw=0.9)
    _poly(cv, L.rect(u0 + 0.03, v0 + 0.03, u1 - 0.03, v1 - 0.03), fill=WOOD, alpha=0.6)


def _shelf(cv, L, u0, u1, s, rng, v=0.0):
    _poly(cv, L.rect(u0, v, u1, v + 0.2), fill=WOOD_DARK, stroke=INK, lw=0.7)
    k = u0 + 0.08
    while k < u1 - 0.06:
        _circle(cv, *L.P(k, v + 0.1), 0.035 * s, fill=rng.choice(CLOTH + [FIRE_CORE]), stroke=INK, lw=0.3)
        k += rng.uniform(0.1, 0.16)


def _rug(cv, L, u0, v0, u1, v1, s, rng):
    col = rng.choice(CLOTH)
    _poly(cv, L.rect(u0, v0, u1, v1), fill=col, alpha=0.75, stroke=INK, lw=0.5)
    _poly(cv, L.rect(u0 + 0.08, v0 + 0.08, u1 - 0.08, v1 - 0.08), stroke=HexColor("#f0e2c0"), lw=0.8)


def _hay(cv, x, y, s, rng, r=0.3):
    pts = _blob_pts(x, y, r * s, rng, 10, 0.25)
    cv.saveState()
    cv.setFillColor(HexColor("#d8b960"))
    cv.setStrokeColor(INK)
    cv.setLineWidth(0.6)
    cv.drawPath(_smooth_path(cv, pts), fill=1, stroke=1)
    cv.setStrokeColor(HexColor("#9c7d32"))
    cv.setLineWidth(0.4)
    for _ in range(14):
        a = rng.uniform(0, 2 * math.pi)
        d = rng.uniform(0, 0.75) * r * s
        px, py = x + d * math.cos(a), y + d * math.sin(a)
        b = rng.uniform(0, math.pi)
        cv.line(px, py, px + 3 * math.cos(b), py + 3 * math.sin(b))
    cv.restoreState()


def _millstone(cv, x, y, R):
    _circle(cv, x, y, R, fill=HexColor("#a6a29a"), stroke=INK, lw=1.0)
    cv.saveState()
    cv.setStrokeColor(INK_SOFT)
    cv.setLineWidth(0.5)
    for i in range(10):
        a = 2 * math.pi * i / 10
        cv.line(x + 0.25 * R * math.cos(a), y + 0.25 * R * math.sin(a), x + 0.9 * R * math.cos(a + 0.3),
                y + 0.9 * R * math.sin(a + 0.3))
    cv.restoreState()
    _circle(cv, x, y, 0.18 * R, fill=HexColor("#3a332b"))


def _f_home(cv, L, s, rng, key):
    W, D = L.W, L.D
    _hearth(cv, L, W * 0.5, s, rng, w=min(0.7, W * 0.4))
    _bed(cv, L, 0.05, 0.05, s, rng, w=min(0.55, W * 0.32), d=min(0.95, D * 0.55))
    _rug(cv, L, W * 0.3, D * 0.45, W * 0.75, D * 0.8, s, rng)
    _table(cv, L, W * 0.62, D * 0.42, W * 0.62 + 0.45, D * 0.42 + 0.35, s, rng)
    _barrel(cv, *L.P(W - 0.18, 0.2), s)
    if "weaver" in key:
        _poly(cv, L.rect(0.05, D * 0.62, 0.65, D * 0.62 + 0.4), fill=WOOD, stroke=INK, lw=0.8)
        cv.saveState()
        cv.setStrokeColor(CLOTH[3])
        cv.setLineWidth(0.4)
        for k in range(12):
            u = 0.08 + 0.045 * k
            cv.line(*L.P(u, D * 0.62 + 0.03), *L.P(u, D * 0.62 + 0.37))
        cv.restoreState()
    if "apothecary" in key or "healer" in key:
        _shelf(cv, L, W - 0.25 - min(0.8, W * 0.4), W - 0.25, s, rng)
    if "farmhouse" in key:
        _hay(cv, *L.P(W - 0.45, D - 0.45), s, rng, r=0.28)


def _f_hall(cv, L, s, rng, key):
    W, D = L.W, L.D
    _hearth(cv, L, W * 0.5, s, rng, w=min(0.9, W * 0.35))
    if W >= D:
        _table(cv, L, 0.4, D * 0.42, W - 0.4, D * 0.42 + 0.32, s, rng)
    else:
        _table(cv, L, W * 0.5 - 0.17, 0.6, W * 0.5 + 0.17, D - 0.5, s, rng)
    _counter(cv, L, W - 0.3, 0.05, W - 0.05, D * 0.35, s)
    for k in range(2):
        _barrel(cv, *L.P(0.2, 0.2 + 0.34 * k), s)
    _rug(cv, L, W * 0.3, D * 0.72, W * 0.7, D - 0.08, s, rng)


def _f_shop(cv, L, s, rng, key):
    W, D = L.W, L.D
    _shelf(cv, L, 0.05, W - 0.05, s, rng)
    _counter(cv, L, 0.15, D * 0.45, W * 0.65, D * 0.45 + 0.22, s)
    _crate(cv, *L.P(W - 0.25, D * 0.4), s, rng)
    _crate(cv, *L.P(W - 0.25, D * 0.4 + 0.42), s, rng, r=0.16)
    _barrel(cv, *L.P(0.2, D - 0.25), s)
    if "bakery" in key:
        x, y = L.P(W - 0.35, 0.45)
        _circle(cv, x, y, 0.28 * s, fill=HexColor("#b0694a"), stroke=INK, lw=0.9)
        _circle(cv, x, y, 0.14 * s, fill=FIRE)
    if "pottery" in key:
        x, y = L.P(W - 0.35, 0.45)
        _circle(cv, x, y, 0.27 * s, fill=HexColor("#9a6a4a"), stroke=INK, lw=0.9)
        _circle(cv, x, y, 0.1 * s, fill=HexColor("#3a2a20"))
    if "cooper" in key or "brew" in key:
        for k in range(3):
            _barrel(cv, *L.P(W * 0.25 + 0.35 * k, D - 0.25), s)
    if "carpenter" in key:
        _poly(cv, L.rect(W * 0.2, D * 0.72, W * 0.8, D * 0.72 + 0.12), fill=WOOD_LIGHT, stroke=INK, lw=0.6)


def _f_forge(cv, L, s, rng, key):
    W, D = L.W, L.D
    _hearth(cv, L, W * 0.3, s, rng, w=min(0.8, W * 0.45), d=0.45)
    x, y = L.P(W * 0.55, D * 0.55)
    cv.saveState()
    cv.translate(x, y)
    _poly(cv, [(-0.2 * s, -0.07 * s), (0.12 * s, -0.07 * s), (0.22 * s, 0), (0.12 * s, 0.07 * s),
               (-0.2 * s, 0.07 * s)], fill=HexColor("#5d5f66"), stroke=INK, lw=0.8)
    cv.restoreState()
    _barrel(cv, *L.P(W - 0.22, 0.25), s)
    _counter(cv, L, W - 0.3, D * 0.45, W - 0.06, D - 0.1, s)


def _f_temple(cv, L, s, rng, key):
    W, D = L.W, L.D
    _poly(cv, L.rect(W * 0.25, 0.08, W * 0.75, 0.38), fill=WALL_STONE, stroke=INK, lw=0.9)
    _poly(cv, L.rect(W * 0.45, 0.08, W * 0.55, 0.38), fill=CLOTH[0], alpha=0.9)
    for u in (W * 0.3, W * 0.7):
        _circle(cv, *L.P(u, 0.23), 0.05 * s, fill=FIRE_CORE, stroke=INK, lw=0.4)
        _circle(cv, *L.P(u, 0.23), 0.14 * s, fill=FIRE, alpha=0.2)
    _rug(cv, L, W * 0.4, 0.45, W * 0.6, D - 0.1, s, rng)
    v = 0.7
    while v < D - 0.35:
        for u0, u1 in ((0.08, W * 0.38), (W * 0.62, W - 0.08)):
            _poly(cv, L.rect(u0, v, u1, v + 0.16), fill=WOOD, stroke=INK, lw=0.6)
        v += 0.42


def _f_barn(cv, L, s, rng, key):
    W, D = L.W, L.D
    cv.saveState()
    cv.setStrokeColor(WOOD_DARK)
    cv.setLineWidth(2.2)
    u = 0.0
    while u < W - 0.6:
        u += 0.75
        if u < W - 0.2:
            cv.line(*L.P(u, 0), *L.P(u, D * 0.45))
    cv.restoreState()
    u = 0.38
    while u < W - 0.2:
        _hay(cv, *L.P(u, 0.25), s, rng, r=0.2)
        u += 0.75
    _hay(cv, *L.P(W - 0.4, D - 0.4), s, rng, r=0.3)
    _barrel(cv, *L.P(0.2, D - 0.22), s)


def _f_mill(cv, L, s, rng, key):
    W, D = L.W, L.D
    if "brew" in key:
        for k in range(2):
            x, y = L.P(W * (0.3 + 0.4 * k), D * 0.35)
            _circle(cv, x, y, 0.3 * s, fill=WOOD, stroke=INK, lw=1.0)
            _circle(cv, x, y, 0.24 * s, fill=HexColor("#7a5a2a"))
    else:
        x, y = L.P(W * 0.5, D * 0.4)
        _millstone(cv, x, y, min(0.45, W * 0.25) * s)
    for k in range(4):
        x, y = L.P(0.2 + 0.22 * k, D - 0.22)
        cv.saveState()
        cv.setFillColor(HexColor("#d9c49a"))
        cv.setStrokeColor(INK)
        cv.setLineWidth(0.6)
        cv.drawPath(_smooth_path(cv, _blob_pts(x, y, 0.11 * s, rng, 7, 0.15)), fill=1, stroke=1)
        cv.restoreState()
    _crate(cv, *L.P(W - 0.25, D - 0.25), s, rng)


def _f_tower(cv, L, s, rng, key):
    W, D = L.W, L.D
    x, y = L.P(W * 0.3, D * 0.35)
    R = 0.4 * s
    _circle(cv, x, y, R, fill=FLAG, stroke=INK, lw=0.9)
    cv.saveState()
    cv.setStrokeColor(INK_SOFT)
    cv.setLineWidth(0.6)
    for i in range(12):
        a = 2 * math.pi * i / 12
        cv.line(x, y, x + R * math.cos(a), y + R * math.sin(a))
    cv.restoreState()
    _circle(cv, x, y, 0.08 * s, fill=WALL_STONE, stroke=INK, lw=0.6)
    _crate(cv, *L.P(W - 0.25, 0.25), s, rng)
    _barrel(cv, *L.P(W - 0.22, D - 0.25), s)


def _stall_counter(cv, ctx, L, rng):
    s = ctx.s
    W, D = L.W, L.D
    _counter(cv, L, 0.0, D - 0.25, W, D, s)
    for k in range(int(W / 0.2)):
        _circle(cv, *L.P(0.1 + 0.2 * k, D - 0.12), 0.05 * s, fill=rng.choice(CLOTH + [CABBAGE, FIRE_CORE]),
                stroke=INK, lw=0.3)
    _crate(cv, *L.P(W * 0.5, D * 0.35), s, rng, r=0.18)


FURNISH = {"home": _f_home, "hall": _f_hall, "shop": _f_shop, "forge": _f_forge, "temple": _f_temple,
           "barn": _f_barn, "mill": _f_mill, "tower": _f_tower}


# ------------------------------------------------------------ layer 01 finish
def terrain_finish(cv, ctx):
    """Painted overlays on layer 01 after the natural terrain, before trees."""
    import natural
    import dressing
    import settings
    m = ctx.m
    s = ctx.s
    dressing.draw_paths(cv, ctx)
    for kind, g, spec, idx in natural.art(m):
        if g is None or g.is_empty or spec.get("render") in settings.RENDERS:      # drawn complete by settings.py
            continue
        if kind == "cobbles":
            _cobbles(cv, ctx, g, rng_for(m.key, "cobbles%d" % idx))
        elif kind == "palisade":
            _palisade(cv, ctx, m.areas[idx][1], rng_for(m.key, "stakes%d" % idx))
        elif kind == "hedge":
            _hedge(cv, ctx, m.areas[idx][1], rng_for(m.key, "hedge%d" % idx))
        elif kind == "field" and spec.get("render") != "terrace_field":      # terraced fields draw their own crops (#31)
            _crops(cv, ctx, g, m.areas[idx][1], rng_for(m.key, "crops%d" % idx))


def _cobbles(cv, ctx, g, rng):
    """Paved square (#472): irregular flagstones (Voronoi cells of a jittered lattice, shrunk by a mortar
    joint and wobbled), a soft tonal variation and a darker wash along the edge of the paving."""
    import natural
    from shapely.geometry import MultiPoint
    from shapely.ops import voronoi_diagram
    s = ctx.s
    minx, miny, maxx, maxy = g.bounds
    natural.fill_geom(cv, ctx, g, HexColor("#7d7466"))          # mortar
    step = 0.36                                                 # mean stone size, squares
    seeds = []
    gy, row = miny - step, 0
    while gy < maxy + step:
        gx = minx - step + (step / 2 if row % 2 else 0)
        while gx < maxx + step:
            seeds.append((gx + rng.uniform(-0.3, 0.3) * step, gy + rng.uniform(-0.3, 0.3) * step))
            gx += step * rng.uniform(0.8, 1.25)
        gy += step * 0.87
        row += 1
    cells = voronoi_diagram(MultiPoint(seeds), envelope=g.envelope.buffer(1.0))
    cv.saveState()
    cv.clipPath(natural.gpath(cv, ctx, g), stroke=0, fill=0)
    for cell in cells.geoms:
        stone = cell.intersection(g).buffer(-0.022, join_style=2)
        if stone.is_empty or stone.area < 0.004:
            continue
        stone = stone.buffer(0.012).simplify(0.004)            # round the corners slightly
        for poly in natural.O.polygons(stone):
            pts = [ctx.P(x, y) for x, y in list(poly.exterior.coords)[:-1]]
            pts = _wobble(pts, rng, 0.012 * s)
            cv.setFillColor(rng.choice(COBBLE))
            cv.setStrokeColor(INK_SOFT)
            cv.setLineWidth(0.35)
            p = cv.beginPath()
            p.moveTo(*pts[0])
            for q in pts[1:]:
                p.lineTo(*q)
            p.close()
            cv.drawPath(p, fill=1, stroke=1)
            # worn highlight on the north-west edge of each stone
            c = poly.centroid
            hx, hy = ctx.P(c.x - 0.04, c.y - 0.04)
            cv.setFillColor(Color(1, 1, 1))
            cv.setFillAlpha(0.06)
            cv.drawPath(_smooth_path(cv, _blob_pts(hx, hy, 0.09 * s, rng, 7, 0.25)), fill=1, stroke=0)
            cv.setFillAlpha(1)
    # light from the north-west: soft tonal variation
    nz = rng_for(ctx.m.key, "cobtone")
    for _ in range(int(g.area / 6)):
        gx, gy = nz.uniform(minx, maxx), nz.uniform(miny, maxy)
        cv.setFillColor(rng.choice([SHADOW, Color(1, 1, 1)]))
        cv.setFillAlpha(0.035)
        cv.drawPath(_smooth_path(cv, _blob_pts(*ctx.P(gx, gy), nz.uniform(0.8, 1.8) * s, nz, 9, 0.3)),
                    fill=1, stroke=0)
        cv.setFillAlpha(1)
    # edge wash: grime and soil gathered along the edge of the paving, darkest at the edge
    for d in (0.45, 0.3, 0.18, 0.08):
        band = g.difference(g.buffer(-d))
        natural.fill_geom(cv, ctx, band, SOIL, alpha=0.1)
    cv.restoreState()
    natural.stroke_geom(cv, ctx, g, INK, 1.0, 0.8)


def _palisade(cv, ctx, cells, rng):
    s = ctx.s
    cells = sorted(cells)
    cs = set(cells)
    # shadow first, then stakes north to south so southern tops overlap
    tops = []
    for (c, r) in cells:
        horiz = ((c - 1, r) in cs) or ((c + 1, r) in cs)
        vert = ((c, r - 1) in cs) or ((c, r + 1) in cs)
        if horiz and not vert:
            pos = [(c + (k + 0.5) / 4, r + 0.5 + rng.uniform(-0.04, 0.04)) for k in range(4)]
        elif vert and not horiz:
            pos = [(c + 0.5 + rng.uniform(-0.04, 0.04), r + (k + 0.5) / 4) for k in range(4)]
        else:
            pos = [(c + 0.3, r + 0.3), (c + 0.7, r + 0.3), (c + 0.3, r + 0.7), (c + 0.7, r + 0.7)]
        for gx, gy in pos:
            tops.append((gy, gx, rng.uniform(0.11, 0.14)))
    for gy, gx, R in tops:
        x, y = ctx.P(gx, gy)
        _circle(cv, x + 0.12 * s, y - 0.12 * s, R * s, fill=SHADOW, alpha=0.22)
    for gy, gx, R in sorted(tops):
        x, y = ctx.P(gx, gy)
        _circle(cv, x, y, R * s, fill=WOOD, stroke=INK, lw=0.8)
        cv.saveState()
        cv.setStrokeColor(WOOD_DARK)
        cv.setLineWidth(0.5)
        for k in range(5):
            a = 2 * math.pi * k / 5 + 0.3
            cv.line(x, y, x + R * s * 0.9 * math.cos(a), y + R * s * 0.9 * math.sin(a))
        cv.restoreState()
        _circle(cv, x - R * s * 0.3, y + R * s * 0.3, R * s * 0.35, fill=WOOD_LIGHT, alpha=0.6)


def _hedge(cv, ctx, cells, rng):
    s = ctx.s
    leaves = HexColor("#4f7a3a"), HexColor("#3c6130"), HexColor("#6f9a4c")
    blobs = []
    for (c, r) in sorted(cells):
        for _ in range(3):
            blobs.append((r + rng.uniform(0.2, 0.8), c + rng.uniform(0.2, 0.8), rng.uniform(0.28, 0.4)))
    for gy, gx, R in blobs:
        x, y = ctx.P(gx, gy)
        cv.setFillColor(SHADOW)
        cv.setFillAlpha(0.2)
        cv.drawPath(_smooth_path(cv, _blob_pts(x + 0.14 * s, y - 0.14 * s, R * s, rng, 9, 0.2)), fill=1, stroke=0)
        cv.setFillAlpha(1)
    for gy, gx, R in sorted(blobs):
        x, y = ctx.P(gx, gy)
        cv.setFillColor(leaves[0])
        cv.setStrokeColor(INK)
        cv.setLineWidth(0.7)
        cv.drawPath(_smooth_path(cv, _blob_pts(x, y, R * s, rng, 9, 0.2)), fill=1, stroke=1)
        cv.setFillColor(leaves[2])
        cv.drawPath(_smooth_path(cv, _blob_pts(x - R * s * 0.3, y + R * s * 0.3, R * s * 0.4, rng, 7, 0.2)),
                    fill=1, stroke=0)


def _crops(cv, ctx, g, cells, rng):
    import natural
    s = ctx.s
    natural.fill_geom(cv, ctx, g, SOIL, alpha=0.75)
    cv.saveState()
    cv.clipPath(natural.gpath(cv, ctx, g), stroke=0, fill=0)
    minx, miny, maxx, maxy = g.bounds
    along_x = (maxx - minx) >= (maxy - miny)
    cabbage = rng.random() < 0.5
    k = (miny if along_x else minx) + 0.25
    end = maxy if along_x else maxx
    while k < end:
        cv.setStrokeColor(HexColor("#6b5033"))
        cv.setLineWidth(1.4)
        if along_x:
            cv.line(*ctx.P(minx, k + 0.12), *ctx.P(maxx, k + 0.12))
        else:
            cv.line(*ctx.P(k + 0.12, miny), *ctx.P(k + 0.12, maxy))
        t = (minx if along_x else miny) + rng.uniform(0, 0.2)
        stop = maxx if along_x else maxy
        while t < stop:
            gx, gy = (t, k) if along_x else (k, t)
            if (int(gx), int(gy)) in cells:
                x, y = ctx.P(gx, gy)
                if cabbage:
                    _circle(cv, x, y, 0.11 * s, fill=CABBAGE, stroke=INK, lw=0.4)
                    _circle(cv, x - 0.02 * s, y + 0.02 * s, 0.05 * s, fill=CABBAGE_LIGHT)
                else:
                    cv.setStrokeColor(CABBAGE)
                    cv.setLineWidth(0.8)
                    for a in (0.4, 1.4, 2.6):
                        cv.line(x, y, x + 0.09 * s * math.cos(a), y + 0.09 * s * math.sin(a))
            t += 0.3 if cabbage else 0.18
        k += 0.42
    cv.restoreState()
    natural.stroke_geom(cv, ctx, g, INK_SOFT, 0.8, 0.7)


# ------------------------------------------------------------ layer 03 props
def bridge(cv, ctx, rect, rng):
    x0, y0, x1, y1 = ctx.rect_pt(rect)
    _deck(cv, x0, y0, x1, y1, ctx.s, rng, rails=True)


def lantern(cv, ctx, cell_xy):
    s = ctx.s
    x, y = cell_xy
    _circle(cv, x, y, 0.45 * s, fill=FIRE_CORE, alpha=0.16)
    _circle(cv, x, y, 0.25 * s, fill=FIRE_CORE, alpha=0.22)
    _circle(cv, x + 0.05 * s, y - 0.05 * s, 0.1 * s, fill=SHADOW, alpha=0.3)
    _circle(cv, x, y, 0.09 * s, fill=WOOD_DARK, stroke=INK, lw=0.8)
    _circle(cv, x, y, 0.05 * s, fill=FIRE_CORE, stroke=INK, lw=0.5)


def barrels(cv, ctx, cell_xy):
    s = ctx.s
    x, y = cell_xy
    for dx, dy in ((-0.2, 0.18), (0.2, 0.15), (0.0, -0.2)):
        _barrel(cv, x + dx * s, y + dy * s, s, r=0.17)


def crate(cv, ctx, cell_xy, rng):
    _crate(cv, *cell_xy, ctx.s, rng, r=0.3)
