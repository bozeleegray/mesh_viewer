"""Ground, water and dressing of the Mountain Stone Town (#31), Swamp Stilt Village (#37) and Forest Treetop Village
(#38). Their buildings are drawn from the finished dnd-minis models (modelplan.py).

Terrain renders
  mountain: alpine (`level: 0|1|2`, higher is barer), cliff_band (rock face falling to the south), crag, mountain_road,
            flag_yard, terrace_field (`crop: barley|cabbage|turnip|fallow`), tarn (`hot: true` for a hot spring),
            snow_patch, ashlar_wall
  swamp:    murk (the base), deep_murk (deep channel), islet (firm ground), mud_island, mire_path
  forest:   moss (the base), leaf_litter, root_tangle, fernbrake, forest_track, brook, range_lane, clearing
Layer 03 features: canopy (`at: [[x, y, r], ...]`, translucent), cascade (`from`, `to`, `width`), log_bridge (`rect`),
  stepping_stones (`at`), ring_stones (`at`, `radius`), rail_fence (`line`, `gaps`), cable_landing (`rect`),
  bridge_ends (`rect`: posts and a dashed outline where a bridge of layer 05 crosses).
Layer 05 features: plank_bridge (`rect`), cableway (`from`, `to`, `pylons`).
Layer 06: `raised: 30` on a building draws its outline with the height; deep_murk and cliff_band draw themselves.
Trees: `trees: {style: cypress | grove}` draws cypresses with dead snags, or a mixed old wood.
Grid positions are continuous squares, x east and y south."""
import math

from reportlab.lib.colors import Color, HexColor
from shapely.affinity import rotate, scale, translate
from shapely.geometry import LineString, Point, Polygon, box
from shapely.prepared import prep

import chasm as K
import infernal as I
import natural as N
import villages as V
import wild as W
from maplib import organic as O
from maplib import style as ST
from maplib import symbols as S
from maplib.grid import cell, region_cells, rng_for
from maplib.palette import C

H = HexColor
WHITE = Color(1, 1, 1)
GRANITE = [H("#b3ada2"), H("#a39d93"), H("#c2bcb0"), H("#948e85")]
ROCK_LIT, ROCK_MID, ROCK_DARK = H("#c9c3b6"), H("#9a9388"), H("#5f5a54")
ALPINE = [H("#a9b272"), H("#b5b088"), H("#bdb8a6")]
TUFT = [H("#7f9150"), H("#8f8f56"), H("#99946f")]
CROPS = {"barley": (H("#b99a52"), [H("#e2c266"), H("#d3ae4f"), H("#eed68a")]), "cabbage": (H("#8f7650"), [H("#7fa850"), H("#97bd66"), H("#6a9442")]),
         "turnip": (H("#927a55"), [H("#6d9a4a"), H("#83ad58"), H("#b58ab0")]), "fallow": (H("#9a7f58"), [H("#8b8a50"), H("#a39a62")])}
MURK_LT, MURK_DK, ALGAE, DUCKWEED = H("#a3b394"), H("#5d7a72"), H("#8fa35a"), H("#a5bb58")
DEEP, DEEPER = H("#4d736f"), H("#2f5355")
MUD, MUD_DK, MUD_LT = H("#8a7452"), H("#5c4a33"), H("#a8916a")
SEDGE = [H("#6f8240"), H("#8a9a4c"), H("#5c7038")]
LEAVES = [H("#c98d3e"), H("#b8662f"), H("#d9b04c"), H("#94552d"), H("#a7a04a")]
BARK, BARK_DK, BARK_LT = H("#7a5f45"), H("#4c3827"), H("#a3866a")
FERN = [H("#5c8a3a"), H("#729f45"), H("#4a7633")]
WOOD, WOOD_DK, ROPE = H("#a67c4e"), H("#6f4c2b"), H("#cbb286")

RENDERS = ("alpine", "cliff_band", "crag", "mountain_road", "flag_yard", "terrace_field", "tarn", "snow_patch", "ashlar_wall",
           "murk", "deep_murk", "islet", "mud_island", "mire_path",
           "moss", "leaf_litter", "root_tangle", "fernbrake", "forest_track", "brook", "range_lane", "clearing")
FEATURES = ("canopy", "cascade", "log_bridge", "stepping_stones", "ring_stones", "rail_fence", "cable_landing", "bridge_ends")
ROOF_FEATURES = ("plank_bridge", "cableway")
MERGED = ("mountain_road", "forest_track", "mire_path")
PLAIN = ("alpine", "murk", "moss", "leaf_litter", "clearing")            # no outline in the low-ink version
LOWINK = {"cliff_band": "cross", "crag": "cross", "terrace_field": "diag", "tarn": "waves", "ashlar_wall": "cross", "deep_murk": "waves2",
          "mud_island": "dots", "root_tangle": "dots", "fernbrake": "dots", "brook": "waves", "islet": None}
GROUND = {"murk": (ALGAE, H("#7f8f5e"), MURK_DK), "alpine": (H("#a8b36a"), H("#d9d2bd"), H("#857f70")), "moss_floor": (H("#b7c768"), H("#b98a4a"), H("#5c7a36"))}


# ------------------------------------------------------------ dispatch
def draw_area(cv, ctx, kind, g, spec, idx, lowink):
    r = spec["render"]
    if r in MERGED:                                # crossing roads are one surface, drawn with the first of them
        same = [(a, i) for _, a, sp, i in N.art(ctx.m) if sp.get("render") == r]
        if idx != same[0][1]:
            return
        g = O.union([a for a, _ in same])
    if lowink:
        if r in PLAIN:
            return
        from layers import _hatch
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.0)
        if LOWINK.get(r):
            _hatch(cv, ctx, N.gpath(cv, ctx, g), LOWINK[r], C["lowink_hatch"], lw=0.5, geom=g)
        return
    globals()["_" + r](cv, ctx, g, spec, rng_for(ctx.m.key, "landscape%d" % idx))


def _scatter_in(g, n, rng):
    """About n random points in g; each polygon is sampled in its own bounds, so blobs far apart fill evenly."""
    return [pt for p in O.polygons(g) if g.area for pt in W._points_in(p, n * p.area / g.area, rng)]


def _slab(cv, ctx, x, y, r, rng, tones=GRANITE, lw=0.7, shadow=0.05):
    q = O.fix(Polygon(W._stone_poly(x, y, r, r * rng.uniform(0.6, 0.85), rng, rng.uniform(0, 3), rng.randint(6, 8), 0.2)))
    I._solid(cv, ctx, q, rng.choice(tones), lw, shadow, min(0.03, r * 0.2))
    return q


def _outcrop(cv, ctx, x, y, r, rng):
    """Bedrock breaking the turf: a pale plate with cracks."""
    q = O.fix(O.poly_outline(O.blob_points((x, y), (r, r * rng.uniform(0.5, 0.8)), rng, 8, 0.3)))
    ST.fill(cv, ctx, O.fix(q.buffer(0.07)), H("#7f8458"), 0.4)
    ST.fill(cv, ctx, q, rng.choice([H("#c6c0b2"), H("#b9b3a5")]))
    ST.fill(cv, ctx, O.fix(q.difference(translate(q, -0.07, -0.08))), ST.SHADOW, 0.28)
    ST.fill(cv, ctx, O.fix(q.difference(translate(q, 0.05, 0.05))), WHITE, 0.35)
    pg = prep(q)
    for _ in range(3):
        pts = [p for p in V._crack((x + rng.uniform(-r, r) * 0.5, y + rng.uniform(-r, r) * 0.3), rng.uniform(0, 6.3), r, rng, 0.12) if pg.contains(Point(p))]
        N.polyline(cv, ctx, pts, C["ink_soft"], 0.6, 0.8)
    ST.ink_outline(cv, ctx, q, rng, 0.8, C["ink_soft"], 0.8, 0.01)


def _taken(m):
    """Ground that loose boulders stay clear of: buildings and hand-placed dressing."""
    out = [box(c, r, c + 1, r + 1) for b in m.buildings for c, r in m.building_cells(b)]
    for d in m.d.get("dressing", []):
        r = max(0.45, float(d.get("w", 0)) * 0.6, float(d.get("length", 0)) * 0.5)
        out.append(Point(*d["at"]).buffer(r))
    return O.union(out)


# ------------------------------------------------------------ mountain
def _alpine(cv, ctx, g, spec, rng):
    """Mountain meadow: green on the lowest terrace, thin turf over rock on the highest."""
    lv = int(spec.get("level", 0))
    ST.fill(cv, ctx, g, ALPINE[lv], 0.8)
    V._mottle(cv, ctx, g, rng, 0.9, [H("#8fa257"), H("#c9c2a4"), H("#a39a78"), H("#c4c98a")][lv > 1:], (0.5, 1.6), 0.24)
    V._strokes(cv, ctx, g, rng, 0.5, (0.4, 1.1), 0.04, TUFT[lv], 0.8, 0.45, 0.05)
    inner = g.buffer(-0.4)
    taken = _taken(ctx.m)
    for x, y in _scatter_in(inner, g.area * (0.035 + 0.03 * lv), rng):
        r = rng.uniform(0.25, 0.7)
        if not taken.intersects(Point(x, y).buffer(r)):
            _outcrop(cv, ctx, x, y, r, rng)
    for x, y in _scatter_in(inner, g.area * (0.9 - 0.2 * lv), rng):
        K._tuft(cv, ctx, x, y, rng, rng.choice([TUFT[lv], H("#8ea34f")]), 0.13, 5)
    for x, y in _scatter_in(inner, g.area * (0.7 + 0.5 * lv), rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.025, 0.075), rng, rng.choice(GRANITE), 0.4)
    for x, y in _scatter_in(inner, g.area * 0.1, rng):
        for _ in range(rng.randint(3, 6)):
            ST.fill(cv, ctx, Point(x + rng.gauss(0, 0.13), y + rng.gauss(0, 0.13)).buffer(0.026, resolution=3), rng.choice([WHITE, H("#e8d15a"), H("#8d7fc4")]))


def _cliff_band(cv, ctx, g, spec, rng):
    """Cliff one or more squares deep, seen from above: top edge in the north, broken strata, scree at the foot."""
    ST.soft_shadow(cv, ctx, g, 0.05, 0.55, 0.5, 0.5, 7)
    for p in O.polygons(g):
        x0, y0, x1, y1 = p.bounds
        ST.fill(cv, ctx, p, ROCK_DARK)
        cv.saveState()
        I._clip(cv, ctx, O.fix(p.buffer(0.05)))
        h = y1 - y0
        n = 3 if h < 1.5 else 4
        base = [0.0, 0.2, 0.5, 0.8, 1.04][:n + 1] if n == 4 else [0.0, 0.26, 0.62, 1.04]
        nz = [O.Noise2D(rng_for(ctx.m.key, "strata%d%.1f" % (k, y0)), 1.3, 3) for k in range(n + 1)]

        def edge(k, x):
            return y0 + h * (base[k] + (0 if k in (0, n) else 0.22 * (nz[k](x, k * 3.0) - 0.5)))
        x = x0 - 0.2
        while x < x1 + 0.1:
            w = rng.uniform(0.22, 0.75)
            lean = rng.uniform(-0.1, 0.1)
            face = rng.uniform(-1, 1)                         # which way the facet looks
            for k in range(n):
                a, b = (x + lean * k, edge(k, x)), (x + w + lean * k, edge(k, x + w))
                c, d = (x + w + lean * (k + 1), edge(k + 1, x + w)), (x + lean * (k + 1), edge(k + 1, x))
                t = (k + 0.5) / n
                col = V.Color(*[ROCK_LIT.rgb()[i] * (1 - t) + ROCK_MID.rgb()[i] * t for i in range(3)])
                W._poly_pts(cv, ctx, [a, b, c, d], fill=col)
                sh = 0.12 + 0.34 * t + 0.13 * face + rng.uniform(-0.04, 0.04)
                W._poly_pts(cv, ctx, [a, b, c, d], fill=ST.SHADOW, alpha=max(0.02, sh))
                N.polyline(cv, ctx, [(a[0], a[1] + 0.03), (b[0], b[1] + 0.03)], WHITE, 1.6, 0.4 - 0.1 * k)
                N.polyline(cv, ctx, [d, c], C["ink"], 0.8, 0.75)
                N.polyline(cv, ctx, [b, c], C["ink"], 0.7, 0.7)
                if rng.random() < 0.5:
                    u = rng.uniform(0.2, 0.8)
                    q = (a[0] + (b[0] - a[0]) * u, a[1] + 0.05)
                    N.polyline(cv, ctx, [q, (q[0] + rng.uniform(-0.05, 0.05), q[1] + (d[1] - a[1]) * rng.uniform(0.4, 0.9))], C["ink"], 0.5, 0.5)
            x += w
        cv.restoreState()
        N.polyline(cv, ctx, ST.wobble([(x0 + (x1 - x0) * i / 60, y0) for i in range(61)], rng, 0.03), C["ink"], 2.2, 0.95)
        for x, y in O.densify([(x0, y0), (x1, y0)], 0.3, False):             # turf hanging over the lip
            if rng.random() < 0.55:
                K._tuft(cv, ctx, x + rng.uniform(-0.1, 0.1), y + 0.05, rng, rng.choice(TUFT), 0.14, 5)
        for x, y in O.densify([(x0, y1), (x1, y1)], 0.24, False):            # scree at the foot
            for _ in range(2):
                if rng.random() < 0.6:
                    W._pebble(cv, ctx, x + rng.uniform(-0.12, 0.12), min(34.2, y + rng.uniform(-0.12, 0.22)), rng.uniform(0.04, 0.13), rng, rng.choice(GRANITE), 0.6)
        for s in (x0, x1):
            N.polyline(cv, ctx, [(s, y0), (s, y1)], C["ink"], 1.6, 0.9)


def _crag(cv, ctx, g, spec, rng):
    """Rock knoll standing above the terrace."""
    for p in O.polygons(g):
        ST.soft_shadow(cv, ctx, p, 0.35, 0.45, 0.4, 0.45, 6)
        r = math.sqrt(p.area / math.pi)
        ST.fill(cv, ctx, p, ROCK_MID)
        lo = O.fix(p.buffer(-0.3 * r))
        ST.rock_face(cv, ctx, p, lo, rng, ROCK_MID)
        ST.fill(cv, ctx, lo, H("#b9b3a5"))
        hi = O.fix(translate(p.buffer(-0.58 * r), -0.06 * r, -0.08 * r))
        if not hi.is_empty:
            ST.rock_face(cv, ctx, O.fix(hi.buffer(0.2)), hi, rng, ROCK_MID)
            ST.fill(cv, ctx, hi, H("#cdc7b9"))
        for x, y in _scatter_in(lo, 7, rng):
            N.polyline(cv, ctx, V._crack((x, y), rng.uniform(0, 6.3), rng.uniform(0.3, 0.8), rng, 0.14), C["ink_soft"], 0.6, 0.7)
        for x, y in _scatter_in(p.buffer(0.25), 16, rng):
            if not p.contains(Point(x, y)):
                W._pebble(cv, ctx, x, y, rng.uniform(0.05, 0.13), rng, rng.choice(GRANITE), 0.6)


def _mountain_road(cv, ctx, g, spec, rng):
    """Gravel road between kerb stones, worn by carts."""
    W._feather(cv, ctx, g, H("#96865f"), None, 0.16, 4, 0.6)
    ST.fill(cv, ctx, g, H("#cbb994"))
    V._mottle(cv, ctx, g, rng, 1.0, [H("#a8946c"), H("#e3d6b6"), H("#b3a688")], (0.3, 1.0), 0.22)
    ST.edge_wash(cv, ctx, g, H("#8a7650"), 0.3, 0.4, 4)
    ST.dashes(cv, ctx, g, rng, 1.3, H("#92805a"), 0.55)
    for x, y in _scatter_in(g.buffer(-0.08), g.area * 3.2, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.02, 0.06), rng, rng.choice([H("#b0a588"), H("#8f8672"), H("#ddd2b8")]), hi=False)
    for p in O.polygons(g):
        for ring in [p.exterior] + list(p.interiors):
            for x, y in O.densify(list(ring.coords), 0.27, False):
                if rng.random() < 0.6 and -0.3 < x < 46.3 and -0.3 < y < 34.3:
                    _slab(cv, ctx, x + rng.uniform(-0.04, 0.04), y + rng.uniform(-0.04, 0.04), rng.uniform(0.07, 0.13), rng, GRANITE, 0.5, 0.03)


def _flag_yard(cv, ctx, g, spec, rng):
    """Square of fitted flagstones with a broken edge."""
    W._feather(cv, ctx, g, H("#8d8468"), None, 0.15, 3, 0.6)
    I._pave(cv, ctx, g, rng, 0.62, [H("#c3bcae"), H("#b5aea0"), H("#cdc7ba"), H("#aaa396")], H("#7f7866"), 0.4)
    for x, y in _scatter_in(g, g.area * 0.8, rng):
        K._tuft(cv, ctx, x, y, rng, H("#7f9150"), 0.08, 4)
    ST.edge_wash(cv, ctx, g, ST.SHADOW, 0.14, 0.4, 3)
    N.stroke_geom(cv, ctx, g, C["ink"], 1.1, 0.85)


def _terrace_field(cv, ctx, g, spec, rng):
    """Narrow field levelled behind a dry-stone wall on its low (south) side."""
    soil, tones = CROPS[spec.get("crop", "barley")]
    for p in O.polygons(g):
        x0, y0, x1, y1 = p.bounds
        ST.soft_shadow(cv, ctx, p, 0.06, 0.24, 0.12, 0.42, 5)
        ST.fill(cv, ctx, p, soil)
        V._mottle(cv, ctx, p, rng, 1.6, [H("#5f4a30"), H("#c7ab7c")], (0.2, 0.6), 0.14)
        n = max(2, int(round((y1 - y0 - 0.3) / 0.3)))
        for k in range(n):
            y = y0 + 0.14 + (k + 0.5) * (y1 - y0 - 0.42) / n
            N.polyline(cv, ctx, [(x0 + 0.1, y + 0.1), (x1 - 0.1, y + 0.1)], H("#5f4a30"), 1.4, 0.4)
            x = x0 + 0.18
            while x < x1 - 0.12:
                if spec.get("crop") == "barley":
                    for _ in range(3):
                        a = -math.pi / 2 + rng.uniform(-0.5, 0.7)
                        L = rng.uniform(0.1, 0.19)
                        N.polyline(cv, ctx, [(x + rng.uniform(-0.03, 0.03), y + 0.05), (x + L * math.cos(a), y + 0.05 + L * math.sin(a))], rng.choice(tones), 1.3)
                    x += 0.095
                else:
                    r = rng.uniform(0.07, 0.1)
                    ST.fill(cv, ctx, Point(x + 0.02, y + 0.03).buffer(r, resolution=5), ST.SHADOW, 0.3)
                    ST.fill(cv, ctx, Point(x, y).buffer(r, resolution=5), rng.choice(tones[:2]))
                    ST.fill(cv, ctx, Point(x - 0.02, y - 0.02).buffer(r * 0.45, resolution=4), tones[1] if spec.get("crop") == "cabbage" else tones[-1], 0.9)
                    x += rng.uniform(0.2, 0.27)
        N.stroke_geom(cv, ctx, p, C["ink_soft"], 0.8, 0.8)
        for row, yy in enumerate((y1 - 0.17, y1 - 0.05)):                     # retaining wall, two courses
            x = x0 - rng.uniform(0, 0.1)
            while x < x1:
                L = rng.uniform(0.16, 0.34)
                q = O.fix(box(max(x0, x), yy - 0.075, min(x1, x + L), yy + 0.075).buffer(-0.012).buffer(0.01))
                if not q.is_empty:
                    I._solid(cv, ctx, q, rng.choice(GRANITE), 0.55, 0, 0.02)
                x += L


def _tarn(cv, ctx, g, spec, rng):
    """Mountain lake; `hot: true` draws a hot spring with mineral rims and steam."""
    hot = spec.get("hot")
    rims = ((0.42, H("#c98d4c"), 0.75), (0.28, H("#e2c07a"), 0.9), (0.13, H("#f3ecd8"), 0.95)) if hot else ((0.34, H("#8d8468"), 0.7), (0.16, H("#c9c0a8"), 0.9))
    for d, col, a in rims:
        q = O.fix(g.buffer(d))
        q = O.fix(Polygon(O.displace(O.densify(list(O.polygons(q)[0].exterior.coords)[:-1], 0.2, True), rng, 0.05, 1.2, True)))
        ST.fill(cv, ctx, q, col, a)
    ST.fill(cv, ctx, g, H("#8fd0cc") if hot else H("#7fb1c0"))
    for d, a in ((0.25, 0.3), (0.55, 0.35), (0.95, 0.4)):
        ST.fill(cv, ctx, g.buffer(-d), H("#2f93a0") if hot else H("#2f6480"), a)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.07, 0.09))), H("#1d4a55"), 0.3)
    V._strokes(cv, ctx, g.buffer(-0.12), rng, 1.6, (0.25, 0.7), 0.03, WHITE, 0.9, 0.6)
    ST.ink_outline(cv, ctx, g, rng, 1.2, C["water_line"], 0.9)
    ring = O.polygons(g)[0].exterior
    for x, y in O.densify(list(ring.coords), 0.4, False):
        if rng.random() < 0.55:
            _slab(cv, ctx, x + rng.uniform(-0.12, 0.12), y + rng.uniform(-0.12, 0.12), rng.uniform(0.08, 0.2), rng)
    if hot:
        for x, y in _scatter_in(g.buffer(-0.2), g.area * 1.3, rng):
            ST.glow(cv, ctx, x, y, rng.uniform(0.35, 0.8), WHITE, 0.24, 4)
        for x, y in _scatter_in(g.buffer(-0.3), g.area * 2.5, rng):
            N.stroke_geom(cv, ctx, Point(x, y).buffer(rng.uniform(0.02, 0.05), resolution=5), WHITE, 0.7, 0.9)


def _snow_patch(cv, ctx, g, spec, rng):
    for p in O.polygons(g):
        ST.fill(cv, ctx, translate(p, 0.07, 0.09), ST.SHADOW, 0.2)
        ST.fill(cv, ctx, p, H("#f4f7f9"))
        ST.fill(cv, ctx, O.fix(p.difference(translate(p, -0.12, -0.14))), H("#b4c8d6"), 0.6)
        V._strokes(cv, ctx, p.buffer(-0.15), rng, 1.2, (0.3, 0.8), 0.04, H("#c3d3de"), 0.9, 0.8, 0.1)
        ST.ink_outline(cv, ctx, p, rng, 0.8, H("#8fa3b1"), 0.8)


def _ashlar_wall(cv, ctx, g, spec, rng):
    """Curtain wall of dressed stone, 1 square thick: flagged walk between battlements."""
    ST.soft_shadow(cv, ctx, g, 0.36, 0.42, 0.2, 0.42, 6)
    ST.fill(cv, ctx, g, H("#8f897e"))
    walk = O.fix(g.buffer(-0.22, join_style=2))
    I._pave(cv, ctx, walk, rng, 0.4, [H("#b7b0a3"), H("#a9a296"), H("#c3bdb0")], H("#7a7468"), 0.3)
    for p in O.polygons(g):
        ring = p.buffer(-0.11, join_style=2).exterior
        n = int(ring.length / 0.36)
        for k in range(n):
            q = ring.interpolate((k + 0.5) / n, normalized=True)
            hi = k % 2 == 0
            I._solid(cv, ctx, box(q.x - 0.15, q.y - 0.1, q.x + 0.15, q.y + 0.1) if min(abs(q.y - p.bounds[1]), abs(q.y - p.bounds[3])) < 0.13
                     else box(q.x - 0.1, q.y - 0.15, q.x + 0.1, q.y + 0.15), H("#cbc5b8") if hi else H("#a59f93"), 0.7, 0.04 if hi else 0, 0.02)
    N.stroke_geom(cv, ctx, walk, C["ink"], 0.7, 0.8)
    N.stroke_geom(cv, ctx, g, C["ink"], 1.6)


# ------------------------------------------------------------ swamp
def _murk(cv, ctx, g, spec, rng):
    """Shallow swamp water: slow ripples, algae, duckweed rafts and drowned wood."""
    V._mottle(cv, ctx, g, rng, 0.5, [MURK_LT, MURK_DK, H("#8c8a5a"), H("#76907f")], (0.8, 2.4), 0.2)
    nz = O.Noise2D(rng_for(ctx.m.key, "duckweed"), 3.4, 3)
    pts = _scatter_in(g, g.area * 15, rng)
    cv.saveState()                                              # duckweed in one path per tone
    paths = [cv.beginPath() for _ in range(3)]
    for x, y in pts:
        v = nz(x, y)
        if v > 0.6 or (v > 0.54 and rng.random() < 0.3):
            X, Y = ctx.P(x, y)
            r = rng.uniform(0.018, 0.045) * ctx.s
            paths[rng.randrange(3)].circle(X, Y, r)
    for p, col in zip(paths, (DUCKWEED, H("#8fa84c"), H("#bccb74"))):
        cv.setFillColor(col)
        cv.setFillAlpha(0.8)
        cv.drawPath(p, stroke=0, fill=1)
    cv.restoreState()
    V._strokes(cv, ctx, g, rng, 0.75, (0.3, 1.0), 0.03, H("#dfe8d6"), 0.9, 0.55, 0.03)
    V._strokes(cv, ctx, g, rng, 0.4, (0.3, 0.9), 0.03, H("#4d6a62"), 0.8, 0.5, 0.03)
    for x, y in _scatter_in(g, g.area * 0.035, rng):                         # sunken branches
        a = rng.uniform(0, 3.14)
        L = rng.uniform(0.4, 1.0)
        ln = [(x, y), (x + L * 0.5 * math.cos(a), y + L * 0.5 * math.sin(a)), (x + L * math.cos(a + 0.2), y + L * math.sin(a + 0.2))]
        N.polyline(cv, ctx, ln, H("#4c4a36"), 2.6, 0.6)
        N.polyline(cv, ctx, ln, H("#7f7759"), 1.2, 0.7)
        N.polyline(cv, ctx, [ln[1], (ln[1][0] + 0.2 * math.cos(a + 1), ln[1][1] + 0.2 * math.sin(a + 1))], H("#5c5840"), 1.4, 0.7)


def _deep_murk(cv, ctx, g, spec, rng):
    """Dark channel between the shallows, with slow current lines."""
    W._feather(cv, ctx, g, DEEP, None, 0.45, 7, 0.75)
    ST.fill(cv, ctx, g, DEEP, 0.55)
    for d, a in ((0.35, 0.25), (0.75, 0.3), (1.1, 0.35)):
        ST.fill(cv, ctx, g.buffer(-d), DEEPER, a)
    sp, nm = W._spine(spec)
    w = float(spec.get("width", 3))
    for k in range(9):
        off = rng.uniform(-0.42, 0.42) * w
        W._broken_strokes(cv, ctx, O.displace([(p[0] + n[0] * off, p[1] + n[1] * off) for p, n in zip(sp, nm)], rng, 0.08, 1.8, False), g, rng,
                          H("#a9c4b8"), 1.0, 0.55, 0.25, 1.8)


def _shore(cv, ctx, g, rng, tones=(MUD_DK, MUD, MUD_LT)):
    """Wet mud margin round an island; returns the wobbly outline."""
    q = O.fix(O.union([Polygon(O.displace(O.densify(list(p.exterior.coords)[:-1], 0.22, True), rng, 0.09, 1.3, True)) for p in O.polygons(g)]))
    W._feather(cv, ctx, O.fix(q.buffer(0.18)), H("#8d8a5f"), None, 0.45, 5, 0.6)
    ST.fill(cv, ctx, translate(q, 0.05, 0.08), tones[0], 0.7)
    ST.fill(cv, ctx, q, tones[1])
    ST.edge_wash(cv, ctx, q, tones[0], 0.3, 0.4, 4)
    ST.ink_outline(cv, ctx, q, rng, 1.0, H("#463826"), 0.8)
    return q


def _sedge_edge(cv, ctx, q, rng, every=0.34, p=0.5):
    for r in O.polygons(q):
        for x, y in O.densify(list(r.exterior.coords), every, False):
            if rng.random() < p and -0.2 < x < 46.2 and -0.2 < y < 34.2:
                K._tuft(cv, ctx, x + rng.uniform(-0.08, 0.08), y + 0.05, rng, rng.choice(SEDGE), 0.24, 6)


def _islet(cv, ctx, g, spec, rng):
    """Firm island: trodden turf inside a rim of mud."""
    q = _shore(cv, ctx, g, rng)
    turf = O.fix(q.buffer(-0.42))
    turf = O.fix(O.union([Polygon(O.displace(O.densify(list(p.exterior.coords)[:-1], 0.25, True), rng, 0.16, 1.6, True)) for p in O.polygons(turf)]))
    W._feather(cv, ctx, turf, H("#a8ab66"), None, 0.2, 4, 0.8)
    ST.fill(cv, ctx, turf, H("#b0b06e"))
    V._mottle(cv, ctx, turf, rng, 1.1, [H("#8c9a4e"), H("#c9bd84"), H("#99894f"), H("#7f9450")], (0.4, 1.3), 0.3)
    for x, y in _scatter_in(turf, turf.area * 1.4, rng):
        K._tuft(cv, ctx, x, y, rng, rng.choice(SEDGE), 0.14, 5)
    for x, y in _scatter_in(turf, turf.area * 0.5, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.02, 0.06), rng, rng.choice([MUD_LT, H("#8d8468")]), 0.3)
    for x, y in _scatter_in(turf.buffer(-0.3), turf.area * 0.06, rng):       # puddles
        pd = Polygon(W._stone_poly(x, y, rng.uniform(0.12, 0.3), rng.uniform(0.08, 0.16), rng, rng.uniform(0, 1), 9, 0.2))
        ST.fill(cv, ctx, O.fix(pd.buffer(0.05)), MUD, 0.7)
        ST.fill(cv, ctx, O.fix(pd), H("#8ba08a"))
        N.stroke_geom(cv, ctx, O.fix(pd), H("#4d6a62"), 0.6, 0.8)
    _sedge_edge(cv, ctx, q, rng)


def _mud_island(cv, ctx, g, spec, rng):
    """Soft mud bank: puddles, tracks and sedge."""
    q = _shore(cv, ctx, g, rng, (MUD_DK, H("#8f7a57"), MUD_LT))
    V._mottle(cv, ctx, q, rng, 1.6, [MUD_LT, MUD_DK, H("#7f7a4c")], (0.3, 0.9), 0.24)
    for x, y in _scatter_in(q.buffer(-0.2), q.area * 1.1, rng):
        pd = O.fix(Polygon(W._stone_poly(x, y, rng.uniform(0.08, 0.26), rng.uniform(0.05, 0.13), rng, rng.uniform(-0.3, 0.3), 9, 0.2)))
        ST.fill(cv, ctx, pd, H("#8ba08a"), 0.95)
        N.stroke_geom(cv, ctx, pd, MUD_DK, 0.6, 0.8)
        N.polyline(cv, ctx, [(x - 0.06, y - 0.02), (x + 0.05, y - 0.03)], WHITE, 0.8, 0.7)
    for x, y in _scatter_in(q.buffer(-0.12), q.area * 1.2, rng):
        K._tuft(cv, ctx, x, y, rng, rng.choice(SEDGE), 0.17, 5)
    _sedge_edge(cv, ctx, q, rng, 0.3, 0.6)


# ------------------------------------------------------------ forest
def _leafs(cv, ctx, pts, rng, tones=LEAVES, r=(0.035, 0.065), alpha=0.9):
    """Fallen leaves, one path per tone."""
    paths = [cv.beginPath() for _ in tones]
    for x, y in pts:
        a, L = rng.uniform(0, 6.28), rng.uniform(*r)
        X, Y = ctx.P(x, y)
        dx, dy = L * ctx.s * math.cos(a), L * ctx.s * math.sin(a)
        p = paths[rng.randrange(len(tones))]
        p.moveTo(X - dx, Y - dy)
        p.curveTo(X - dy * 0.7, Y + dx * 0.7, X - dy * 0.7, Y + dx * 0.7, X + dx, Y + dy)
        p.curveTo(X + dy * 0.7, Y - dx * 0.7, X + dy * 0.7, Y - dx * 0.7, X - dx, Y - dy)
        p.close()
    cv.saveState()
    cv.setFillAlpha(alpha)
    for p, col in zip(paths, tones):
        cv.setFillColor(col)
        cv.drawPath(p, stroke=0, fill=1)
    cv.restoreState()


def _moss(cv, ctx, g, spec, rng):
    """Old forest floor: cushions of moss, fallen leaves, twigs and little ferns."""
    V._mottle(cv, ctx, g, rng, 1.0, [H("#a9bd5c"), H("#7f9a45"), H("#8d8450"), H("#b3a565"), H("#6f8c3e")], (0.5, 1.8), 0.26)
    nz = O.Noise2D(rng_for(ctx.m.key, "leaffall"), 4.5, 3)
    _leafs(cv, ctx, [p for p in _scatter_in(g, g.area * 5, rng) if rng.random() < 1.7 * nz(*p) - 0.45], rng, alpha=0.75)
    for x, y in _scatter_in(g, g.area * 0.55, rng):
        if nz(x, y) < 0.5:                                      # moss cushions
            r = rng.uniform(0.08, 0.2)
            ST.fill(cv, ctx, Point(x + 0.03, y + 0.04).buffer(r, resolution=5), H("#4f6b2c"), 0.35)
            ST.fill(cv, ctx, Point(x, y).buffer(r, resolution=5), rng.choice([H("#96b04c"), H("#86a344"), H("#a5bd5a")]), 0.9)
            ST.fill(cv, ctx, Point(x - r * 0.25, y - r * 0.25).buffer(r * 0.5, resolution=4), H("#c0d278"), 0.6)
    for x, y in _scatter_in(g, g.area * 0.3, rng):
        _fern(cv, ctx, x, y, rng, rng.uniform(0.16, 0.26))
    for x, y in _scatter_in(g, g.area * 0.22, rng):
        N.twig(cv, *ctx.P(x, y), ctx.s, rng)
    for x, y in _scatter_in(g, g.area * 0.12, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.04, 0.12), rng, rng.choice([H("#9a9a84"), H("#8b8f74"), H("#a9a691")]), 0.6)
    for x, y in _scatter_in(g, g.area * 0.03, rng):            # patches of light through the leaves
        ST.glow(cv, ctx, x, y, rng.uniform(0.5, 1.4), C["sun"], 0.3, 5)


def _fern(cv, ctx, x, y, rng, r):
    """Fern from above: feathered fronds round a dark heart."""
    n, a0 = rng.randint(6, 8), rng.uniform(0, 6.28)
    X, Y = ctx.P(x, y)
    s = ctx.s
    cv.saveState()
    cv.setFillColor(ST.SHADOW)
    cv.setFillAlpha(0.18)
    cv.circle(X + 0.04 * s, Y - 0.05 * s, r * 0.8 * s, stroke=0, fill=1)
    cv.setFillAlpha(0.95)
    cv.setLineWidth(0.4)
    cv.setStrokeColor(H("#33521f"))
    cv.setFillColor(rng.choice(FERN))
    p = cv.beginPath()
    for k in range(n):
        a = a0 + 2 * math.pi * k / n + rng.uniform(-0.15, 0.15)
        L = r * rng.uniform(0.8, 1.1) * s
        c, d = math.cos(a), math.sin(a)
        p.moveTo(X, Y)
        for t, w in ((0.15, 0.03), (0.25, 0.1), (0.32, 0.05), (0.45, 0.14), (0.5, 0.06), (0.65, 0.11), (0.7, 0.04), (0.85, 0.07), (1.0, 0.0)):
            p.lineTo(X + L * (t * c - w * d * 1.3), Y + L * (t * d + w * c * 1.3))
        for t, w in ((0.85, 0.07), (0.7, 0.04), (0.65, 0.11), (0.5, 0.06), (0.45, 0.14), (0.32, 0.05), (0.25, 0.1), (0.15, 0.03)):
            p.lineTo(X + L * (t * c + w * d * 1.3), Y + L * (t * d - w * c * 1.3))
        p.close()
    cv.drawPath(p, stroke=1, fill=1)
    cv.restoreState()


def _leaf_litter(cv, ctx, g, spec, rng):
    W._feather(cv, ctx, g, H("#a5814a"), None, 0.5, 6, 0.55)
    _leafs(cv, ctx, _scatter_in(O.fix(g.buffer(0.3)), g.area * 30, rng), rng, r=(0.04, 0.08))


def _clearing(cv, ctx, g, spec, rng):
    """Sunlit glade: short grass and flowers."""
    W._feather(cv, ctx, g, H("#b4c765"), None, 0.6, 6, 0.7)
    c = g.centroid
    ST.glow(cv, ctx, c.x, c.y, math.sqrt(g.area) * 0.62, C["sun"], 0.45, 8)
    for x, y in _scatter_in(g, g.area * 2.2, rng):
        K._tuft(cv, ctx, x, y, rng, rng.choice([H("#7fa040"), H("#93b04c")]), 0.13, 5)
    for x, y in _scatter_in(g, g.area * 0.55, rng):
        N.flowers(cv, *ctx.P(x, y), ctx.s, rng)


def _root(cv, ctx, pts, w0, w1, rng, shade=True):
    """One tapering root along pts."""
    n = len(pts) - 1
    left, right = [], []
    for i, (x, y) in enumerate(pts):
        a, b = pts[max(0, i - 1)], pts[min(n, i + 1)]
        L = math.hypot(b[0] - a[0], b[1] - a[1]) or 1
        nx, ny = -(b[1] - a[1]) / L, (b[0] - a[0]) / L
        w = w0 + (w1 - w0) * i / n
        left.append((x + nx * w, y + ny * w))
        right.append((x - nx * w, y - ny * w))
    g = O.fix(Polygon(left + right[::-1]))
    if shade:
        ST.fill(cv, ctx, translate(g, 0.05, 0.07), ST.SHADOW, 0.35)
    ST.fill(cv, ctx, g, BARK)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.028, 0.03))), BARK_LT, 0.8)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, -0.03, -0.035))), BARK_DK, 0.5)
    N.stroke_geom(cv, ctx, g, BARK_DK, 0.7, 0.9)


def _root_tangle(cv, ctx, g, spec, rng):
    """Roots of a great tree breaking the ground round `heart: [x, y]` (default the middle of the area)."""
    W._feather(cv, ctx, g, H("#7f7142"), None, 0.35, 5, 0.6)
    _leafs(cv, ctx, _scatter_in(g, g.area * 9, rng), rng)
    for p in O.polygons(g):
        c = spec.get("heart") or (p.centroid.x, p.centroid.y)
        r0 = float(spec.get("inner", 0.9))
        n = max(7, int(p.exterior.length / 1.1))
        for k in range(n):
            q = p.exterior.interpolate((k + rng.uniform(0.2, 0.8)) / n, normalized=True)
            a = math.atan2(q.y - c[1], q.x - c[0])
            R = math.hypot(q.x - c[0], q.y - c[1]) * rng.uniform(0.75, 1.02)
            b, wv = rng.uniform(-0.35, 0.35), rng.uniform(0, 6)
            pts = [(c[0] + (r0 + (R - r0) * t) * math.cos(a + b * (t - 0.5) + 0.1 * math.sin(wv + 5 * t)),
                    c[1] + (r0 + (R - r0) * t) * math.sin(a + b * (t - 0.5) + 0.1 * math.sin(wv + 5 * t))) for t in [i / 9 for i in range(10)]]
            m = pts[rng.randint(4, 6)]
            a2 = a + rng.choice([-1, 1]) * rng.uniform(0.5, 0.9)
            L = (R - r0) * rng.uniform(0.25, 0.45)
            _root(cv, ctx, [(m[0] + L * t * math.cos(a2 + 0.3 * t), m[1] + L * t * math.sin(a2 + 0.3 * t)) for t in (0, 0.3, 0.6, 1.0)], 0.05, 0.012, rng)
            _root(cv, ctx, pts, rng.uniform(0.09, 0.14), 0.018, rng)
        for x, y in _scatter_in(p, p.area * 0.5, rng):
            r = rng.uniform(0.06, 0.13)
            ST.fill(cv, ctx, Point(x, y).buffer(r, resolution=5), H("#8faa48"), 0.8)


def _fernbrake(cv, ctx, g, spec, rng):
    """Undergrowth: a brake of ferns and brambles, thick enough to hide in."""
    W._feather(cv, ctx, g, H("#5f7d38"), None, 0.35, 5, 0.7)
    ST.fill(cv, ctx, O.fix(translate(g, 0.1, 0.12)), ST.SHADOW, 0.12)
    pts = sorted(_scatter_in(O.fix(g.buffer(0.1)), g.area * 4.2, rng), key=lambda p: p[1])
    for x, y in pts:
        if rng.random() < 0.72:
            _fern(cv, ctx, x, y, rng, rng.uniform(0.28, 0.44))
        else:
            S.bush(cv, *ctx.P(x, y), ctx.s, rng, r=rng.uniform(0.16, 0.27))


def _forest_track(cv, ctx, g, spec, rng):
    """Soft earth track with leaves blown to its sides and roots across it."""
    W._feather(cv, ctx, g, H("#7a6a3c"), None, 0.25, 5, 0.65)
    ST.fill(cv, ctx, g, H("#bd9c66"))
    V._mottle(cv, ctx, g, rng, 1.2, [H("#8d6f43"), H("#d9bf8c"), H("#a3895a")], (0.3, 1.0), 0.24)
    ST.edge_wash(cv, ctx, g, H("#6f5530"), 0.4, 0.45, 5)
    ST.dashes(cv, ctx, g, rng, 1.5, H("#7f6540"), 0.55)
    edge = O.fix(g.buffer(0.15).difference(g.buffer(-0.3)))
    _leafs(cv, ctx, _scatter_in(edge, edge.area * 9, rng), rng)
    _leafs(cv, ctx, _scatter_in(g, g.area * 1.2, rng), rng)
    for x, y in _scatter_in(g.buffer(-0.1), g.area * 0.9, rng):
        W._pebble(cv, ctx, x, y, rng.uniform(0.025, 0.06), rng, rng.choice([H("#a39878"), H("#8a7f62"), H("#cbbf9d")]), 0.3)
    ST.grass_blades(cv, ctx, g, rng, outward=False, every=0.2, color=H("#7f9a45"))


def _mire_path(cv, ctx, g, spec, rng):
    """Trodden mud on the swamp islands, with split logs laid across the wet places."""
    W._feather(cv, ctx, g, MUD, None, 0.22, 5, 0.6)
    ST.fill(cv, ctx, g, H("#b19a6c"))
    V._mottle(cv, ctx, g, rng, 1.6, [MUD, MUD_LT, H("#c8b387")], (0.2, 0.7), 0.3)
    ST.edge_wash(cv, ctx, g, MUD_DK, 0.3, 0.4, 5)
    ST.dashes(cv, ctx, g, rng, 1.6, MUD_DK, 0.5)
    for sc in [q for _, _, q, _ in N.art(ctx.m) if q.get("render") == "mire_path" and "curve" in q]:
        sp, nm = W._spine(sc)
        w, run = float(sc.get("width", 0.9)), 0.0
        for (px, py), (x, y), (nx, ny) in zip(sp, sp[1:], nm[1:]):
            run += math.hypot(x - px, y - py)
            if run < 0.17 or math.sin(x * 1.7 + y * 1.3) < 0.35:               # runs of corduroy
                continue
            run = 0.0
            a, b = w * rng.uniform(0.4, 0.52), w * rng.uniform(0.4, 0.52)
            I._solid(cv, ctx, LineString([(x - nx * a, y - ny * a), (x + nx * b, y + ny * b)]).buffer(0.066, cap_style=2),
                     rng.choice([H("#9a7c56"), H("#86694a"), H("#a98b63")]), 0.6, 0.03, 0.018)
    ST.grass_blades(cv, ctx, g, rng, outward=False, every=0.2, color=SEDGE[1])


def _brook(cv, ctx, g, spec, rng):
    """Clear forest brook over a stony bed, mossy boulders along the banks."""
    W._feather(cv, ctx, O.fix(g.buffer(0.22)), H("#5a5a34"), None, 0.25, 4, 0.75)
    ST.fill(cv, ctx, g, H("#8cb9b4"))
    for x, y in _scatter_in(g, g.area * 6, rng):
        cv.saveState()
        W._pebble(cv, ctx, x, y, rng.uniform(0.04, 0.12), rng, rng.choice([H("#93a59a"), H("#7f9590"), H("#a9a98c"), H("#6f8784")]), hi=False)
        cv.restoreState()
    for d, a in ((0.25, 0.28), (0.55, 0.32)):
        ST.fill(cv, ctx, g.buffer(-d), H("#3f7f88"), a)
    ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.08, 0.1))), H("#1f4a50"), 0.35)
    sp, nm = W._spine(spec)
    w = float(spec.get("width", 2))
    for _ in range(11):
        off = rng.uniform(-0.42, 0.42) * w
        W._broken_strokes(cv, ctx, O.displace([(p[0] + n[0] * off, p[1] + n[1] * off) for p, n in zip(sp, nm)], rng, 0.09, 1.0, False), g, rng, WHITE, 1.1, 0.7, 0.2, 1.0)
    ST.ink_outline(cv, ctx, g, rng, 1.2, C["water_line"], 0.9)
    for p in O.polygons(g):
        for x, y in O.densify(list(p.exterior.coords), 0.42, False):
            if rng.random() < 0.6 and -0.3 < x < 46.3 and -0.3 < y < 34.3:
                q = _slab(cv, ctx, x + rng.uniform(-0.1, 0.1), y + rng.uniform(-0.1, 0.1), rng.uniform(0.09, 0.22), rng, [H("#a5a392"), H("#8f907e"), H("#b7b4a2")])
                if rng.random() < 0.5:
                    ST.fill(cv, ctx, O.fix(q.intersection(translate(q, -0.05, -0.06))), H("#8faa48"), 0.8)
    for x, y in _scatter_in(g.buffer(-0.35), g.area * 0.22, rng):            # stones breaking the water
        ST.fill(cv, ctx, Point(x, y + 0.05).buffer(0.17, resolution=6), WHITE, 0.5)
        _slab(cv, ctx, x, y, rng.uniform(0.09, 0.17), rng, [H("#a5a392"), H("#8f907e")])


def _range_lane(cv, ctx, g, spec, rng):
    """Archery range: mown lane between ropes, with distance marks every 10 ft."""
    x0, y0, x1, y1 = [round(v) for v in g.bounds]
    g = box(x0, y0, x1, y1)
    ST.fill(cv, ctx, g, H("#c3cc7c"))
    V._mottle(cv, ctx, g, rng, 1.4, [H("#a3b45a"), H("#d9dc9c")], (0.3, 0.8), 0.25)
    for k in range(2, int(y1 - y0), 2):
        N.polyline(cv, ctx, [(x0 + 0.12, y1 - k), (x1 - 0.12, y1 - k)], WHITE, 1.8, 0.75)
    for x in (x0 + 0.05, x1 - 0.05):
        N.polyline(cv, ctx, [(x + 0.03, y0), (x + 0.03, y1)], ST.SHADOW, 1.6, 0.3)
        N.polyline(cv, ctx, [(x, y0), (x, y1)], ROPE, 1.6)
        for k in range(int(y1 - y0) + 1):
            I._solid(cv, ctx, Point(x, y0 + k).buffer(0.05, resolution=5), WOOD, 0.6, 0.03, 0.01)


# ------------------------------------------------------------ trees
def tree(cv, ctx, gx, gy, R, kind, rng, style, lowink):
    """Tree of a `trees: {style: ...}` map; conifers of the cypress style are dead snags."""
    if style == "cypress" and kind == "conifer":
        return _snag(cv, ctx, gx, gy, R, rng, lowink)
    if style == "cypress":
        return _cypress(cv, ctx, gx, gy, R, rng, lowink)
    if kind == "conifer":
        return ST.pine(cv, ctx, gx, gy, R * 0.95, rng, lowink)
    base, dark, light = rng.choices([(H("#5c8f3c"), H("#3b672a"), H("#96c05c")), (H("#4f8240"), H("#335a2c"), H("#82b066")), (H("#7f9f3f"), H("#54702a"), H("#bcd06c")),
                                     (H("#b08a3c"), H("#7a5a26"), H("#dcc068")), (H("#a8683a"), H("#713f22"), H("#d59a5c"))], (9, 7, 6, 2, 1.2))[0]
    ST.crown(cv, ctx, gx, gy, R, rng, base, dark, light, lowink)
    if R > 0.8 and not lowink:                                                  # smaller boughs over the crown
        for k in range(rng.randint(4, 6)):
            a = rng.uniform(0, 6.28)
            d = R * rng.uniform(0.2, 0.5)
            g, _, _ = ST.lobed(gx + d * math.cos(a), gy + d * math.sin(a), R * rng.uniform(0.2, 0.3), rng, 6)
            ST.fill(cv, ctx, translate(g, 0.04, 0.05), dark, 0.55)
            ST.fill(cv, ctx, g, light if k % 2 else base, 0.75)
            N.stroke_geom(cv, ctx, g, dark, 0.5, 0.8)


def _cypress(cv, ctx, gx, gy, R, rng, lowink):
    """Bald cypress: buttressed foot and knees in the water, thin feathery crown hung with moss."""
    n, a0 = rng.randint(7, 9), rng.uniform(0, 6.28)
    if lowink:
        g, _, _ = ST.lobed(gx, gy, R, rng)
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 0.8)
        return
    for k in range(n):
        a = a0 + 2 * math.pi * k / n + rng.uniform(-0.15, 0.15)
        L = R * rng.uniform(0.95, 1.25)
        _root(cv, ctx, [(gx + L * t * math.cos(a + 0.15 * math.sin(4 * t)), gy + L * t * math.sin(a + 0.15 * math.sin(4 * t))) for t in (0.1, 0.4, 0.7, 1.0)], 0.13 * R + 0.03, 0.015, rng)
    for _ in range(4):                                                         # knees
        a, d = rng.uniform(0, 6.28), R * rng.uniform(1.05, 1.4)
        I._solid(cv, ctx, Point(gx + d * math.cos(a), gy + d * math.sin(a)).buffer(rng.uniform(0.04, 0.08), resolution=5), BARK_LT, 0.6, 0.03, 0.015)
    tones = [H("#7f9a68"), H("#93ab74"), H("#6f8a5c"), H("#a8b885")]
    for k in range(n + 3):
        a = a0 + 0.4 + 2 * math.pi * k / (n + 3) * 1.6
        d = R * (0.62 if k < n else 0.24)
        g, _, _ = ST.lobed(gx + d * math.cos(a), gy + d * math.sin(a), R * rng.uniform(0.3, 0.42), rng, 7)
        ST.fill(cv, ctx, translate(g, 0.07, 0.09), H("#33452f"), 0.4)
        ST.fill(cv, ctx, g, rng.choice(tones))
        ST.fill(cv, ctx, O.fix(g.difference(translate(g, -0.1 * R, -0.12 * R))), H("#3f5638"), 0.45)
        ST.fill(cv, ctx, O.fix(g.difference(translate(g, 0.06 * R, 0.07 * R))), H("#cbd6a8"), 0.5)
        N.stroke_geom(cv, ctx, g, H("#33452f"), 0.7, 0.9)
    for _ in range(int(9 * R)):                                                # beards of moss
        x, y = gx + rng.uniform(-0.7, 0.7) * R, gy + rng.uniform(-0.5, 0.8) * R
        for j in range(3):
            N.polyline(cv, ctx, V._wave(x + 0.03 * j, y, 0.02, 0.0, rng, 0, 1) + [(x + 0.03 * j + rng.uniform(-0.03, 0.03), y + rng.uniform(0.12, 0.28))], H("#c3cbb0"), 0.9, 0.9)


def _snag(cv, ctx, gx, gy, R, rng, lowink):
    """Dead tree: grey trunk and bare branches."""
    def branch(x, y, a, L, w, d):
        ex, ey = x + L * math.cos(a), y + L * math.sin(a)
        if lowink:
            N.polyline(cv, ctx, [(x, y), (ex, ey)], C["lowink_line"], 0.9)
        else:
            N.polyline(cv, ctx, [(x + 0.06, y + 0.08), (ex + 0.06, ey + 0.08)], ST.SHADOW, w + 1, 0.3)
            N.polyline(cv, ctx, [(x, y), (ex, ey)], H("#4a4238"), w + 1.4)
            N.polyline(cv, ctx, [(x, y), (ex, ey)], H("#a59b88"), w)
        if d:
            for s in (-1, 1):
                branch(x + (ex - x) * rng.uniform(0.5, 0.9), y + (ey - y) * rng.uniform(0.5, 0.9), a + s * rng.uniform(0.4, 0.9), L * rng.uniform(0.4, 0.6), w * 0.55, d - 1)
    a0 = rng.uniform(0, 6.28)
    for k in range(5):
        branch(gx, gy, a0 + 2 * math.pi * k / 5 + rng.uniform(-0.3, 0.3), R * rng.uniform(0.6, 0.95), 3.2, 2)
    if not lowink:
        I._solid(cv, ctx, Point(gx, gy).buffer(0.17), H("#8d8270"), 0.9, 0.05, 0.03)
        N.stroke_geom(cv, ctx, Point(gx, gy).buffer(0.08), H("#4a4238"), 0.6)


# ------------------------------------------------------------ features
def _frect(f):
    cs = region_cells(f["rect"])
    return min(c for c, _ in cs), min(r for _, r in cs), max(c for c, _ in cs) + 1, max(r for _, r in cs) + 1


def draw_feature(cv, ctx, f):
    globals()["_f_" + f["type"]](cv, ctx, f, rng_for(ctx.m.key, f["name"]))


def draw_roofs(cv, ctx):
    """Things overhead that belong to layer 05."""
    for f in ctx.m.features:
        if f["type"] in ROOF_FEATURES:
            draw_feature(cv, ctx, f)


def _f_canopy(cv, ctx, f, rng):
    """Outline of a giant crown far overhead, clear enough to play under."""
    for x, y, r in f["at"]:
        g, a0, n = ST.lobed(x, y, float(r), rng, rng.randint(10, 13))
        ST.fill(cv, ctx, g, H("#4f7d3a"), 0.13)
        ST.edge_wash(cv, ctx, g, H("#2f5526"), 0.5, 0.2, 4)
        for k in range(n * 2):
            a, d = rng.uniform(0, 6.28), float(r) * rng.uniform(0.3, 0.8)
            q, _, _ = ST.lobed(x + d * math.cos(a), y + d * math.sin(a), rng.uniform(0.35, 0.7), rng, 6)
            N.stroke_geom(cv, ctx, q, H("#3f6e2e"), 0.6, 0.3)
        N.stroke_geom(cv, ctx, g, H("#2f5526"), 1.6, 0.75, dash=(7, 5))


def _f_cascade(cv, ctx, f, rng):
    """Water falling over a rock step, white at the foot."""
    (ax, ay), (bx, by) = f["from"], f["to"]
    w = float(f.get("width", 2))
    g = box(ax - w / 2, ay, ax + w / 2, by)
    ST.fill(cv, ctx, g, H("#5b98a0"))
    for _ in range(int(34 * w)):
        x = ax + rng.uniform(-0.49, 0.49) * w
        y0 = ay + rng.uniform(-0.12, 0.45) * (by - ay)
        N.polyline(cv, ctx, [(x, y0), (x + rng.uniform(-0.03, 0.03), y0 + rng.uniform(0.25, 0.6) * (by - ay))], rng.choice([WHITE, WHITE, H("#cfe8ea")]), rng.uniform(0.9, 2.4), 0.8)
    N.polyline(cv, ctx, [(ax - w / 2, ay), (ax + w / 2, ay)], H("#1f4a50"), 1.6, 0.7)
    for x, y in O.densify([(ax - w / 2, by), (ax + w / 2, by)], 0.14, False):
        ST.fill(cv, ctx, Point(x + rng.uniform(-0.1, 0.1), y + rng.uniform(-0.1, 0.25)).buffer(rng.uniform(0.07, 0.17), resolution=5), WHITE, 0.6)
    for k in range(3):
        N.polyline(cv, ctx, [(ax + w * 0.52 * t, by + 0.3 + 0.22 * k + 0.15 * math.cos(3 * t)) for t in [i / 8 - 1 for i in range(17)]], WHITE, 1.3 - 0.3 * k, 0.75)
    for s in (-1, 1):
        for k in range(5):
            _slab(cv, ctx, ax + s * (w / 2 + rng.uniform(-0.05, 0.12)), ay + (by - ay) * (k + 0.3) / 4.6, rng.uniform(0.13, 0.24), rng, [H("#a5a392"), H("#8f907e"), H("#b7b4a2")])
    ST.glow(cv, ctx, bx, by + 0.2, w * 0.7, WHITE, 0.35, 5, 0.5)


def _planks(cv, ctx, x0, y0, x1, y1, rng, along="x", rails=True, tones=(H("#b08a5c"), H("#a07a4e"), H("#8d6a42"), H("#bb976a"))):
    """Boards across a walkway running along x or y."""
    a, b = (x0, x1) if along == "x" else (y0, y1)
    ST.soft_shadow(cv, ctx, box(x0, y0, x1, y1), 0.1, 0.14, 0.14, 0.42, 4)
    while a < b - 0.05:
        w = min(rng.uniform(0.15, 0.22), b - a)
        t = rng.uniform(-0.03, 0.03)
        q = box(a + 0.01, y0 + t, a + w - 0.01, y1 + t) if along == "x" else box(x0 + t, a + 0.01, x1 + t, a + w - 0.01)
        I._solid(cv, ctx, q, rng.choice(tones), 0.6, 0, 0.018)
        a += w
    if rails:
        for s in (0.02, 0.98):
            ln = [(x0, y0 + (y1 - y0) * s), (x1, y0 + (y1 - y0) * s)] if along == "x" else [(x0 + (x1 - x0) * s, y0), (x0 + (x1 - x0) * s, y1)]
            N.polyline(cv, ctx, ln, C["ink"], 3.4)
            N.polyline(cv, ctx, ln, ROPE, 2.0)
            for x, y in O.densify(ln, 0.75, False):
                I._solid(cv, ctx, Point(x, y).buffer(0.075, resolution=6), WOOD_DK, 0.7, 0.04, 0.015)


def _f_plank_bridge(cv, ctx, f, rng):
    x0, y0, x1, y1 = _frect(f)
    _planks(cv, ctx, x0 - 0.3, y0 + 0.1, x1 + 0.3, y1 - 0.1, rng)


def _f_bridge_ends(cv, ctx, f, rng):
    """Anchor posts and a dashed outline that mark on layer 03 where a bridge of layer 05 crosses."""
    x0, y0, x1, y1 = _frect(f)
    for y in (y0 + 0.12, y1 - 0.12):
        cv.setDash(5, 4)
        N.polyline(cv, ctx, [(x0, y), (x1, y)], C["paper"], 1.8, 0.95)
        cv.setDash()
    for x0a, x1a in ((x0 - 0.42, x0 - 0.04), (x1 + 0.04, x1 + 0.42)):
        _planks(cv, ctx, x0a, y0 + 0.14, x1a, y1 - 0.14, rng, rails=False)
        for y in (y0 + 0.08, y1 - 0.08):
            I._solid(cv, ctx, Point((x0a + x1a) / 2, y).buffer(0.1, resolution=6), WOOD_DK, 0.8, 0.07, 0.02)


def _f_log_bridge(cv, ctx, f, rng):
    """Two split logs with a hand rope, east-west."""
    x0, y0, x1, y1 = _frect(f)
    for y in (y0 + 0.3, y0 + 0.7):
        g = LineString([(x0 - 0.35, y), (x1 + 0.35, y + rng.uniform(-0.05, 0.05))]).buffer(0.2, cap_style=2)
        I._solid(cv, ctx, g, WOOD, 1.0, 0.09, 0.04)
        for k in range(4):
            N.polyline(cv, ctx, V._wave(x0 - 0.2 + rng.uniform(0, 0.5), y - 0.13 + 0.09 * k, x1 - x0, 0.015, rng, 0, 14), WOOD_DK, 0.6, 0.6)
    N.polyline(cv, ctx, [(x0 - 0.3, y0 + 0.04), (x1 + 0.3, y0 + 0.04)], C["ink"], 3.0)
    N.polyline(cv, ctx, [(x0 - 0.3, y0 + 0.04), (x1 + 0.3, y0 + 0.04)], ROPE, 1.8)
    for x in (x0 - 0.3, (x0 + x1) / 2, x1 + 0.3):
        I._solid(cv, ctx, Point(x, y0 + 0.04).buffer(0.07), WOOD_DK, 0.7, 0.04, 0.015)


def _f_stepping_stones(cv, ctx, f, rng):
    for x, y in f["at"]:
        ST.fill(cv, ctx, Point(x, y + 0.04).buffer(0.34), WHITE, 0.4)
        _slab(cv, ctx, x, y, 0.3, rng, [H("#b7b4a2"), H("#a5a392")], 0.9, 0.08)


def _f_ring_stones(cv, ctx, f, rng):
    """Standing stones carved with runes."""
    for x, y in f["at"]:
        r = float(f.get("radius", 0.3))
        q = O.fix(rotate(scale(Point(x, y).buffer(r, resolution=2), 1.0, 0.62), rng.uniform(-25, 25)))
        ST.fill(cv, ctx, O.fix(O.union([q, translate(q, 0.35, 0.42)]).convex_hull), ST.SHADOW, 0.3)
        I._solid(cv, ctx, q, rng.choice(GRANITE), 1.0, 0, 0.05)
        N.polyline(cv, ctx, [(x - 0.08, y - 0.07), (x, y + 0.06), (x + 0.08, y - 0.07), (x, y - 0.1), (x, y + 0.1)], H("#4d6f7d"), 1.0, 0.9)


def _f_rail_fence(cv, ctx, f, rng):
    """Post and rail fence along `line`; the runs listed in `gaps` (index of the segment) lie broken on the ground."""
    pts = [tuple(p) for p in f["line"]]
    for i, (a, b) in enumerate(zip(pts, pts[1:])):
        n = max(1, int(round(math.hypot(b[0] - a[0], b[1] - a[1]) / 0.95)))
        for k in range(n):
            p, q = [(a[0] + (b[0] - a[0]) * t / n, a[1] + (b[1] - a[1]) * t / n) for t in (k, k + 1)]
            if [i, k] in f.get("gaps", []):
                for _ in range(3):
                    m = ((p[0] + q[0]) / 2 + rng.uniform(-0.3, 0.3), (p[1] + q[1]) / 2 + rng.uniform(-0.3, 0.3))
                    g = rotate(LineString([(m[0] - 0.35, m[1]), (m[0] + 0.3, m[1])]).buffer(0.04, cap_style=2), rng.uniform(0, 180))
                    I._solid(cv, ctx, g, rng.choice([WOOD, WOOD_DK]), 0.6, 0.04, 0.015)
                continue
            for d in (-0.035, 0.035):
                L = math.hypot(q[0] - p[0], q[1] - p[1])
                nx, ny = -(q[1] - p[1]) / L * d, (q[0] - p[0]) / L * d
                I._solid(cv, ctx, LineString([(p[0] + nx, p[1] + ny), (q[0] + nx, q[1] + ny)]).buffer(0.024, cap_style=2), WOOD, 0.5, 0.05 if d > 0 else 0, 0.01)
        for k in range(n + 1):
            I._solid(cv, ctx, Point(a[0] + (b[0] - a[0]) * k / n, a[1] + (b[1] - a[1]) * k / n).buffer(0.07, resolution=5), WOOD_DK, 0.6, 0.05, 0.015)


def _f_cable_landing(cv, ctx, f, rng):
    """Timber platform where the rope lift comes down, with a waiting basket and its winding post."""
    x0, y0, x1, y1 = _frect(f)
    _planks(cv, ctx, x0 + 0.12, y0 + 0.12, x1 - 0.12, y1 - 0.12, rng, "x", False)
    N.stroke_geom(cv, ctx, box(x0 + 0.12, y0 + 0.12, x1 - 0.12, y1 - 0.12), C["ink"], 1.4)
    for x, y in ((x0 + 0.2, y0 + 0.2), (x1 - 0.2, y0 + 0.2), (x0 + 0.2, y1 - 0.2), (x1 - 0.2, y1 - 0.2)):
        I._solid(cv, ctx, Point(x, y).buffer(0.11), WOOD_DK, 0.9, 0.07, 0.02)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    b = Point(cx, cy - 0.1).buffer(0.42)
    I._solid(cv, ctx, b, H("#b98f60"), 1.1, 0.12, 0.04)
    I._solid(cv, ctx, b.buffer(-0.1), H("#7d5b3d"), 0.8, 0, 0.03)
    for k in range(18):
        a = 2 * math.pi * k / 18
        N.polyline(cv, ctx, [(cx + 0.33 * math.cos(a), cy - 0.1 + 0.33 * math.sin(a)), (cx + 0.41 * math.cos(a + 0.12), cy - 0.1 + 0.41 * math.sin(a + 0.12))], WOOD_DK, 0.7)
    for k in range(4):
        a = math.pi / 4 + k * math.pi / 2
        N.polyline(cv, ctx, [(cx + 0.38 * math.cos(a), cy - 0.1 + 0.38 * math.sin(a)), (cx, cy - 0.1)], ROPE, 1.4)


def _f_cableway(cv, ctx, f, rng):
    """Ropes of the lift, high above the terrace, over trestle pylons."""
    (ax, ay), (bx, by) = f["from"], f["to"]
    for x, y in f.get("pylons", []):
        for s in (-1, 1):
            I._solid(cv, ctx, LineString([(x - 0.55, y + 0.4 * s), (x + 0.55, y - 0.4 * s)]).buffer(0.05, cap_style=2), WOOD_DK, 0.7, 0.14, 0.015)
        I._solid(cv, ctx, box(x - 0.42, y - 0.09, x + 0.42, y + 0.09), WOOD, 0.9, 0.12, 0.02)
        for s in (-0.22, 0.22):
            I._solid(cv, ctx, Point(x + s, y).buffer(0.1), H("#8f959b"), 0.8, 0.03, 0.02)
    for s in (-0.22, 0.22):
        ln = [(ax + s, ay), (bx + s, by)]
        N.polyline(cv, ctx, [(x + 0.3, y + 0.2) for x, y in ln], ST.SHADOW, 2.4, 0.28)
        N.polyline(cv, ctx, ln, C["ink"], 2.6)
        N.polyline(cv, ctx, ln, ROPE, 1.4)
    t = float(f.get("basket", 0.55))
    x, y = ax + 0.22 + (bx - ax) * t, ay + (by - ay) * t
    ST.fill(cv, ctx, Point(x + 0.4, y + 0.45).buffer(0.28), ST.SHADOW, 0.3)
    I._solid(cv, ctx, Point(x, y).buffer(0.27), H("#b98f60"), 1.0, 0, 0.03)
    I._solid(cv, ctx, Point(x, y).buffer(0.18), H("#6f4c2b"), 0.7, 0, 0.02)


# ------------------------------------------------------------ dressing props
def _t(g, rot):
    return rotate(g, rot, origin=(0, 0))


def _p_ore_cart(cv, c, rng, rot):
    for x in (-0.17, 0.17):
        for y in (-0.19, 0.19):
            I._solid(cv, c, _t(box(x - 0.08, y - 0.03, x + 0.08, y + 0.03), rot), H("#55585c"), 0.6, 0.03, 0.01)
    I._solid(cv, c, _t(box(-0.32, -0.18, 0.32, 0.18), rot), H("#7b6a58"), 0.9, 0.07, 0.03)
    I._solid(cv, c, _t(box(-0.26, -0.13, 0.26, 0.13), rot), H("#4a4038"), 0.6, 0, 0.02)
    for _ in range(9):
        I._solid(cv, c, _t(Polygon(W._stone_poly(rng.uniform(-0.2, 0.2), rng.uniform(-0.08, 0.08), 0.07, 0.055, rng, rng.uniform(0, 3))), rot), rng.choice([H("#8d8f96"), H("#a5794c"), H("#77736c")]), 0.5, 0.02, 0.015)


def _p_ore_pile(cv, c, rng, rot, r=0.42, tones=None):
    tones = tones or [H("#8f8b86"), H("#a5794c"), H("#77736c"), H("#b7a27c")]
    pts = sorted([(rng.gauss(0, r * 0.45), rng.gauss(0, r * 0.38)) for _ in range(26)], key=lambda p: p[1])
    for x, y in pts:
        I._solid(cv, c, O.fix(Polygon(W._stone_poly(x, y, rng.uniform(0.06, 0.12), rng.uniform(0.05, 0.09), rng, rng.uniform(0, 3)))), rng.choice(tones), 0.6, 0.03, 0.02)


def _p_rune_stone(cv, c, rng, rot, r=0.3):
    q = _t(scale(Point(0, 0).buffer(r, resolution=2), 0.8, 1.05), rot)
    ST.fill(cv, c, O.fix(O.union([q, translate(q, 0.3, 0.36)]).convex_hull), ST.SHADOW, 0.3)
    I._solid(cv, c, q, H("#a9a398"), 1.0, 0, 0.04)
    for k in range(3):
        y = -0.14 + 0.13 * k
        N.polyline(cv, c, list(_t(LineString([(-0.09, y), (0, y + 0.07), (0.09, y), (0.02, y - 0.04)]), rot).coords), H("#46606c"), 1.1)


def _p_goat(cv, c, rng, rot, color=None):
    """Goat from above, head towards +x."""
    col = color or rng.choice([H("#e9e2d2"), H("#b9a58a"), H("#7d6a57"), H("#d9cbb0")])
    for x in (-0.13, 0.12):
        for y in (-0.08, 0.08):
            I._flat(cv, c, _t(Point(x, y).buffer(0.035), rot), H("#5d4c3c"), 0.4)
    I._solid(cv, c, _t(O.union([scale(Point(0, 0).buffer(0.12), 1.7, 0.85), box(0.12, -0.035, 0.26, 0.035)]), rot), col, 0.8, 0.06, 0.025)
    I._solid(cv, c, _t(scale(Point(0.29, 0).buffer(0.055), 1.5, 0.85), rot), col, 0.7, 0.02, 0.015)
    for s in (-1, 1):
        N.polyline(cv, c, list(_t(LineString([(0.27, 0.03 * s), (0.21, 0.08 * s), (0.14, 0.09 * s)]), rot).coords), H("#4a4038"), 1.8)
    N.polyline(cv, c, list(_t(LineString([(-0.2, 0), (-0.26, 0.01)]), rot).coords), col, 2.0)


def _p_elk(cv, c, rng, rot):
    """Riding elk from above, head towards +x."""
    HAIR, DARK = H("#a87c50"), H("#6b4a2e")
    for x in (-0.24, 0.22):
        for y in (-0.12, 0.12):
            I._flat(cv, c, _t(Point(x, y).buffer(0.05), rot), DARK, 0.5)
    I._solid(cv, c, _t(O.union([scale(Point(0, 0).buffer(0.18), 1.9, 0.85), LineString([(0.28, 0), (0.52, 0)]).buffer(0.07)]), rot), HAIR, 0.9, 0.08, 0.03)
    I._solid(cv, c, _t(scale(Point(0.58, 0).buffer(0.075), 1.5, 0.8), rot), H("#8d6540"), 0.7, 0.02, 0.02)
    I._solid(cv, c, _t(box(-0.14, -0.17, 0.12, 0.17), rot), rng.choice([H("#4f7d5a"), H("#47719a"), H("#8a4a3a")]), 0.7, 0.02, 0.02)
    for s in (-1, 1):
        beam = [(0.55, 0.05 * s), (0.5, 0.2 * s), (0.34, 0.33 * s), (0.16, 0.36 * s)]
        N.polyline(cv, c, list(_t(LineString(beam), rot).coords), H("#4c3827"), 2.8)
        N.polyline(cv, c, list(_t(LineString(beam), rot).coords), H("#d9c7a0"), 1.6)
        for (x, y), (dx, dy) in zip(beam[1:], ((0.13, 0.05), (0.08, 0.12), (0.0, 0.13))):
            N.polyline(cv, c, list(_t(LineString([(x, y), (x + dx, y + dy * s)]), rot).coords), H("#d9c7a0"), 1.4)


def _p_punt(cv, c, rng, rot, length=2.4):
    L = length / 2
    hull = Polygon([(-L, -0.13), (-L * 0.8, -0.24), (L * 0.8, -0.24), (L, -0.13), (L, 0.13), (L * 0.8, 0.24), (-L * 0.8, 0.24), (-L, 0.13)])
    ST.fill(cv, c, _t(hull.buffer(0.08), rot), H("#dfe8d6"), 0.35)
    I._solid(cv, c, _t(hull, rot), H("#8a6844"), 1.0, 0.07, 0.03)
    I._solid(cv, c, _t(hull.buffer(-0.07), rot), H("#b08a5c"), 0.7, 0, 0.02)
    for x in (-L * 0.45, L * 0.1, L * 0.6):
        I._solid(cv, c, _t(box(x - 0.06, -0.2, x + 0.06, 0.2), rot), H("#9a7a50"), 0.6, 0.03, 0.015)
    N.polyline(cv, c, list(_t(LineString([(-L * 0.9, 0.09), (L * 0.95, -0.08)]), rot).coords), C["ink"], 3.0)
    N.polyline(cv, c, list(_t(LineString([(-L * 0.9, 0.09), (L * 0.95, -0.08)]), rot).coords), H("#d3b888"), 1.8)


def _p_eel_traps(cv, c, rng, rot):
    for x, y, a in ((-0.2, -0.1, 10), (0.12, 0.08, -25), (-0.1, 0.24, 40)):
        q = rotate(Polygon([(-0.24, -0.05), (0.2, -0.12), (0.24, 0), (0.2, 0.12), (-0.24, 0.05)]), a, origin=(0, 0))
        I._solid(cv, c, _t(translate(q, x, y), rot), H("#c3a56c"), 0.7, 0.05, 0.02)
        for k in range(5):
            u = -0.18 + 0.09 * k
            N.polyline(cv, c, list(_t(translate(rotate(LineString([(u, -0.09), (u, 0.09)]), a, origin=(0, 0)), x, y), rot).coords), H("#6f5530"), 0.7)


def _p_skull_post(cv, c, rng, rot):
    """Witch's fetish: skull on a pole with feathers and string."""
    for k in range(4):
        a = rng.uniform(0, 6.28)
        N.polyline(cv, c, [(0, 0), (0.3 * math.cos(a), 0.3 * math.sin(a))], rng.choice([H("#7d3a34"), H("#3f4a5c"), H("#d9d2c0")]), 1.6)
    I._solid(cv, c, Point(0, 0).buffer(0.07), WOOD_DK, 0.7, 0.08, 0.02)
    I._skull(cv, c, 0, -0.03, 0.15)


def _p_mossy_log(cv, c, rng, rot, length=2.0):
    L = length / 2
    g = _t(LineString([(-L, 0), (-L * 0.3, 0.04), (L, -0.03)]).buffer(0.19, cap_style=2), rot)
    I._solid(cv, c, g, H("#7a5f45"), 1.0, 0.1, 0.04)
    for k in range(6):
        y = -0.13 + 0.05 * k
        N.polyline(cv, c, list(_t(LineString([(-L + rng.uniform(0.05, 0.4), y), (L - rng.uniform(0.05, 0.5), y + 0.01)]), rot).coords), BARK_DK, 0.6, 0.6)
    for _ in range(int(6 * length)):
        q = O.fix(_t(Point(rng.uniform(-L, L) * 0.9, rng.uniform(-0.16, 0.05)).buffer(rng.uniform(0.06, 0.15), resolution=5), rot).intersection(g))
        ST.fill(cv, c, q, rng.choice([H("#8faa48"), H("#a8bf5e"), H("#6f8c3e")]), 0.85)
    I._solid(cv, c, _t(scale(Point(-L, 0).buffer(0.19), 0.4, 1), rot), H("#cfae7c"), 0.8, 0, 0.02)
    for k in range(4):
        x, y = _t(Point(rng.uniform(-L, L) * 0.7, 0.2), rot).coords[0]
        I._solid(cv, c, Point(x, y).buffer(0.05), H("#d9a066"), 0.5, 0.02, 0.012)


def _p_toadstools(cv, c, rng, rot, ring=0.0, n=7, color=None):
    """Toadstools in a group, or round a fairy ring of radius `ring`."""
    if ring:
        ST.fill(cv, c, O.fix(Point(0, 0).buffer(ring + 0.12).difference(Point(0, 0).buffer(ring - 0.14))), H("#5c7a36"), 0.35)
        pts = [((ring + rng.uniform(-0.05, 0.05)) * math.cos(6.283 * k / n), (ring + rng.uniform(-0.05, 0.05)) * math.sin(6.283 * k / n)) for k in range(n)]
    else:
        pts = [(rng.gauss(0, 0.17), rng.gauss(0, 0.14)) for _ in range(n)]
    for x, y in sorted(pts, key=lambda p: p[1]):
        r = rng.uniform(0.05, 0.1)
        I._solid(cv, c, Point(x, y).buffer(r), color or rng.choice([H("#c0452f"), H("#b8662f"), H("#d9b98c")]), 0.6, 0.04, 0.02)
        for _ in range(3):
            ST.fill(cv, c, Point(x + rng.uniform(-0.5, 0.5) * r, y + rng.uniform(-0.5, 0.5) * r).buffer(r * 0.16, resolution=3), WHITE)


def _p_glow_shrooms(cv, c, rng, rot, n=6):
    ST.glow(cv, c, 0, 0, 0.6, H("#7fe0c8"), 0.35, 5)
    _p_toadstools(cv, c, rng, rot, 0, n, H("#8fe3d0"))


def _p_fern(cv, c, rng, rot, r=0.4):
    _fern(cv, c, 0, 0, rng, r)


def _p_tree_lantern(cv, c, rng, rot):
    """Lantern hung from a bent sapling."""
    ST.glow(cv, c, 0.18, 0, 0.6, H("#ffd46b"), 0.38, 5)
    N.polyline(cv, c, [(-0.15, 0.05), (0.0, -0.06), (0.18, 0)], BARK_DK, 3.2)
    N.polyline(cv, c, [(-0.15, 0.05), (0.0, -0.06), (0.18, 0)], BARK_LT, 1.6)
    I._solid(cv, c, Point(0.18, 0).buffer(0.09), H("#ffe58a"), 0.8, 0.05, 0.02)


def _p_blocks(cv, c, rng, rot):
    """Dressed stone blocks waiting for the sledge."""
    for x, y, w, h in ((-0.26, -0.12, 0.17, 0.12), (0.12, -0.14, 0.18, 0.12), (-0.1, 0.16, 0.18, 0.12), (0.28, 0.16, 0.13, 0.12), (-0.05, -0.02, 0.15, 0.1)):
        I._solid(cv, c, _t(box(x - w, y - h, x + w, y + h), rot + rng.uniform(-6, 6)), rng.choice([H("#cbc5b8"), H("#b9b3a5"), H("#d6d1c5")]), 0.8, 0.06, 0.03)


def _p_statue(cv, c, rng, rot):
    """Founder's statue on a stepped plinth, seen from above."""
    for r, col in ((0.72, H("#a59f93")), (0.55, H("#bdb7aa")), (0.38, H("#cfc9bd"))):
        I._solid(cv, c, _t(box(-r, -r, r, r), rot), col, 1.0, 0.09, 0.04)
    I._solid(cv, c, _t(scale(Point(0, 0).buffer(0.24), 1.15, 0.7), rot), H("#8f959b"), 0.9, 0.12, 0.04)
    I._solid(cv, c, _t(Point(0, -0.02).buffer(0.1), rot), H("#a9afb5"), 0.8, 0.03, 0.03)
    I._solid(cv, c, _t(box(0.2, -0.3, 0.26, 0.26), rot), H("#6f757b"), 0.7, 0.05, 0.01)
    I._solid(cv, c, _t(box(0.12, -0.38, 0.34, -0.24), rot), H("#8f959b"), 0.7, 0.05, 0.02)


def _p_pennant(cv, c, rng, rot, color=None):
    I._solid(cv, c, Point(0, 0).buffer(0.055), WOOD_DK, 0.6, 0.05, 0.01)
    q = Polygon([(0.03, -0.09), (0.55, -0.02), (0.42, 0.05), (0.55, 0.12), (0.03, 0.1)])
    I._solid(cv, c, _t(q, rot), color or rng.choice([H("#8a3a34"), H("#3f5f86")]), 0.7, 0.1, 0.02)


# ------------------------------------------------------------ layers 06 and 07, legend
def draw_elevation(cv, ctx):
    from maplib.text import FONT_B, halo_text
    m = ctx.m
    for kind, g, sp, _i in N.art(m):
        if sp.get("render") == "deep_murk":
            ST.fill(cv, ctx, g, C["dm_blue"], 0.2)
            N.stroke_geom(cv, ctx, g, C["water_line"], 1.8, 0.95, dash=(8, 4))
        elif sp.get("render") in ("islet", "mud_island"):
            N.stroke_geom(cv, ctx, g, C["bank_line"], 1.6 if kind != "mud" else 1.0, 0.95, dash=None if kind != "mud" else (4, 3))
        elif sp.get("render") == "cliff_band":
            for p in O.polygons(g):
                x0, y0, x1, y1 = p.bounds
                N.polyline(cv, ctx, [(x0, y0), (x1, y0)], C["bank_line"], 3.0)
                N.polyline(cv, ctx, [(x0, y1), (x1, y1)], C["bank_line"], 1.4)
                x = x0 + 0.5
                while x < x1:                                                 # slope marks pointing down the face
                    N.polyline(cv, ctx, [(x, y0), (x, y1 - 0.15)], C["bank_line"], 1.0, 0.9)
                    N.polyline(cv, ctx, [(x - 0.09, y1 - 0.3), (x, y1 - 0.12), (x + 0.09, y1 - 0.3)], C["bank_line"], 1.0, 0.9)
                    x += 1.0
    for b in m.buildings:
        if b.get("raised"):
            c0, r0 = cell("%s%d" % (b["col"], int(b["row"])))
            w, h = (b["h"], b["w"]) if b.get("rot", 0) == 90 else (b["w"], b["h"])
            q = box(c0, r0, c0 + w, r0 + h)
            ST.fill(cv, ctx, q, C["dm_blue"], 0.14)
            N.stroke_geom(cv, ctx, q, C["dm_blue"], 2.4, 0.95)
            halo_text(cv, *ctx.P(c0 + 0.44, r0 + 0.24), "+%d ft" % b["raised"], size=11, font=FONT_B, align="center", color=C["dm_blue"])


def fog_area(m):
    names = m.d["lighting"].get("fog")
    names = names if isinstance(names, list) else ["river"]
    gs = [g for g in (N.named_art(m, n) for n in names) if g is not None]
    return O.union(gs) if gs else None


def legend_items(cv, ctx, sq):
    s = ctx.s
    kinds = set(ctx.m.kind.values())
    renders = {sp.get("render") for _, _, sp in ctx.m.areas}
    types = {f["type"] for f in ctx.m.features}
    out = []

    def add(test, label, col, rim=None):
        def draw(x, y):
            sq(cv, x, y, s, col)
            if rim is not None:
                cv.setFillColor(rim)
                cv.rect(x - 0.14 * s, y - 0.14 * s, 0.28 * s, 0.28 * s, fill=1, stroke=0)
        if test:
            out.append((label, draw))
    add("cliff_band" in kinds, "Cliff band: blocks movement", ROCK_MID, ROCK_DARK)
    add("crag" in kinds, "Crag: steep rock, difficult terrain", ROCK_MID, H("#cdc7b9"))
    add("mountain_road" in renders, "Road and paving: normal ground", H("#cbb994"))
    add("terrace_field" in renders, "Terraced field: normal ground", CROPS["barley"][0], CROPS["cabbage"][1][0])
    add("hot_spring" in kinds, "Hot spring: warm, shallow water, difficult", H("#e2c07a"), H("#59b3b4"))
    add("ashlar_wall" in renders, "Town wall: blocks movement and sight", H("#8f897e"), H("#cbc5b8"))
    add("murk" in kinds, "Murky shallows: difficult terrain", H("#8ba08a"), ALGAE)
    add("deep_murk" in kinds, "Deep channel: swim", DEEP, DEEPER)
    add("islet" in kinds, "Firm island: normal ground", MUD, H("#b0b06e"))
    add("mud_island" in renders, "Mud island: difficult terrain", H("#8f7a57"), MUD_LT)
    add("root_tangle" in kinds, "Roots: difficult terrain", H("#7f7142"), BARK)
    add("fernbrake" in renders, "Undergrowth: difficult, lightly obscured", H("#5f7d38"), FERN[1])
    add("mire_path" in renders, "Muddy path: normal ground", H("#b19a6c"))
    add("forest_track" in renders, "Forest track: normal ground", H("#bd9c66"))
    add("rock_step" in kinds, "Rock step, 10 ft: blocks movement", ROCK_MID, ROCK_LIT)

    def crown(x, y):
        cv.saveState()
        cv.setFillColor(H("#4f7d3a"))
        cv.setFillAlpha(0.25)
        cv.setStrokeColor(H("#2f5526"))
        cv.setLineWidth(1.2)
        cv.setDash(4, 3)
        cv.circle(x, y, 0.28 * s, fill=1, stroke=1)
        cv.restoreState()
    if "canopy" in types:
        out.append(("Crown of a great tree, far overhead", crown))
    return out


PROPS = {n: I._prop(f) for n, f in {
    "ore_cart": _p_ore_cart, "ore_pile": _p_ore_pile, "rune_stone": _p_rune_stone, "goat": _p_goat, "elk": _p_elk, "punt": _p_punt,
    "eel_traps": _p_eel_traps, "skull_post": _p_skull_post, "mossy_log": _p_mossy_log, "toadstools": _p_toadstools, "glow_shrooms": _p_glow_shrooms,
    "fern": _p_fern, "tree_lantern": _p_tree_lantern, "stone_blocks": _p_blocks, "statue": _p_statue, "pennant": _p_pennant}.items()}
