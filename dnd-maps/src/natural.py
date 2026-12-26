"""Natural terrain art for layers 01-03, 06, 07 and 21: organic outlines,
ground texture, relief shading, clustered trees with shadows, flow lines
and ruts along curves. The rules raster (MapModel.kind) is untouched; only
the drawing follows the noisy art geometry."""
import math

from reportlab.lib.colors import Color, HexColor
from reportlab.pdfgen.canvas import FILL_EVEN_ODD
from shapely.affinity import translate
from shapely.geometry import LineString, Point, Polygon, box
from shapely.ops import nearest_points

from maplib import organic as O
from maplib import style as ST
from maplib import symbols as S
from maplib.grid import cell_loops, rng_for, round_corners
from maplib.palette import C
from mapdata import ORGANIC, TERRAIN

LIGHT = (-1 / math.sqrt(2), -1 / math.sqrt(2))     # light from the north-west (grid y south)
SHADOW = Color(0.12, 0.14, 0.08)


# ------------------------------------------------------------ geometry -> path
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


def fill_geom(cv, ctx, geom, color, alpha=1.0, stroke=None, lw=1.0):
    if geom is None or geom.is_empty:
        return
    cv.saveState()
    cv.setFillColor(color)
    if alpha < 1:
        cv.setFillAlpha(alpha)
    if stroke is not None:
        cv.setStrokeColor(stroke)
        cv.setLineWidth(lw)
    cv.drawPath(gpath(cv, ctx, geom), fill=1, stroke=1 if stroke is not None else 0, fillMode=FILL_EVEN_ODD)
    cv.restoreState()


def stroke_geom(cv, ctx, geom, color, lw=1.0, alpha=1.0, dash=None):
    if geom is None or geom.is_empty:
        return
    cv.saveState()
    cv.setStrokeColor(color)
    cv.setLineWidth(lw)
    cv.setLineJoin(1)
    if alpha < 1:
        cv.setStrokeAlpha(alpha)
    if dash:
        cv.setDash(*dash)
    cv.drawPath(gpath(cv, ctx, geom), fill=0, stroke=1)
    cv.restoreState()


def polyline(cv, ctx, pts, color, lw, alpha=1.0, dash=None):
    if len(pts) < 2:
        return
    cv.saveState()
    cv.setStrokeColor(color)
    cv.setLineWidth(lw)
    cv.setLineCap(1)
    cv.setLineJoin(1)
    if alpha < 1:
        cv.setStrokeAlpha(alpha)
    if dash:
        cv.setDash(*dash)
    p = cv.beginPath()
    p.moveTo(*ctx.P(*pts[0]))
    for xy in pts[1:]:
        p.lineTo(*ctx.P(*xy))
    cv.drawPath(p, fill=0, stroke=1)
    cv.restoreState()


# ------------------------------------------------------------ art geometry
def _extend(loop):
    from maplib.grid import COLS, ROWS
    return [(-1.5 if x <= 0 else COLS + 1.5 if x >= COLS else x, -1.5 if y <= 0 else ROWS + 1.5 if y >= ROWS else y)
            for x, y in loop]


def _cells_art(cells, kind, rng, edge=None):
    amp = ORGANIC.get(kind, 0.0) if edge is None else float(edge)
    geom = None
    for loop in cell_loops(cells):
        loop = _extend(loop)
        pts = O.organic_ring(loop, rng, amp, 2.2) if amp > 0 else round_corners(loop, 0.12)
        g = O.fix(Polygon(pts))
        geom = g if geom is None else O.fix(geom.symmetric_difference(g))
    return geom if geom is not None else Polygon()


def art(m):
    """[(kind, art_geom, spec, index)] cached on the model."""
    if getattr(m, "_art", None) is not None:
        return m._art
    out = []
    named = {}
    for i, (kind, cells, spec) in enumerate(m.areas):
        rng = rng_for(m.key, "art%d" % i)
        amp = spec.get("edge", ORGANIC.get(kind, 0.1))
        if "curve" in spec:
            wv = spec.get("width_var", 0.15 if TERRAIN[kind]["fill"].startswith("water") else 0.06)
            g = O.curve_polygon(spec["curve"], float(spec.get("width", 2)), rng, wv, amp * 0.8, 3.0)
        elif "poly" in spec:
            g = O.poly_outline(spec["poly"], rng, amp, 2.5)
        elif "blob" in spec or "blobs" in spec:
            bl = spec.get("blobs") or [spec["blob"]]
            g = O.union([O.poly_outline(O.blob_points(b["center"], b["radius"], rng_for(m.key, "blob%d%s" % (i, k)),
                                                      9, b.get("irregular", 0.2)), rng, amp, 1.5)
                         for k, b in enumerate(bl)])
        elif "line" in spec:                       # built walls stay straight (#46)
            g = O.wall_band(spec["line"], float(spec.get("art_width", 1.0)))
        elif "outline" in spec:
            g = O.fix(Polygon(spec["outline"]))
        elif "arc" in spec:
            a = spec["arc"]
            g = O.arc_band(a["center"], a["radii"], a.get("from", 0), a.get("to", 360))
        elif "band_of" in spec:
            base = named[spec["band_of"]]
            g = O.fix(base.difference(base.buffer(-float(spec.get("width", 1)))))
        else:
            g = _cells_art(cells, kind, rng, spec.get("edge"))
        if spec.get("within") and g is not None:
            g = O.fix(g.intersection(named[spec["within"]]))
        if spec.get("name"):
            named[spec["name"]] = g
        out.append((kind, g, spec, i))
    m._art = out
    m._art_named = named
    return out


def named_art(m, name):
    art(m)
    return m._art_named.get(name)


# ------------------------------------------------------------ 01 / 02
def ground_texture(cv, ctx):
    """Large, soft watercolour washes over the base ground."""
    m = ctx.m
    rng = rng_for(m.key, "ground")
    nz = O.Noise2D(rng_for(m.key, "groundnz"), scale=5.0, octaves=3)
    base = m.base
    if base in ("forest_floor", "grass", "ridge_top"):
        hi, lo, dark = C["canopy_light"], C["dirt"], C["canopy_dark"]
    elif base in ("murk", "alpine", "moss_floor"):
        import landscapes
        hi, lo, dark = landscapes.GROUND[base]
    elif base == "ash":
        hi, lo, dark = C["paper"], C["lava"], C["ash_dark"]
    elif base == "snow" and any(sp.get("render") == "snowfield" for _, _, sp in m.areas):
        hi, lo, dark = C["paper"], C["ice"], HexColor("#9fb3c4")
    elif base in ("sand", "snow"):
        hi, lo, dark = C["paper"], C["stone"], C["stone_dark"]
    else:
        hi, lo, dark = C["grass"], C["dirt"], C["stone_dark"]
    s = ctx.s
    step = 0.9
    gy = -0.5
    while gy < 34.5:
        gx = -0.5
        while gx < 46.5:
            x, y = gx + rng.uniform(0, step), gy + rng.uniform(0, step)
            v = nz(x, y)
            if v > 0.56:
                col, a, r = hi, 0.06 + 0.4 * (v - 0.56), rng.uniform(0.6, 1.4)
            elif v < 0.42:
                col, a, r = dark, 0.05 + 0.35 * (0.42 - v), rng.uniform(0.6, 1.4)
            elif rng.random() < 0.15:
                col, a, r = lo, 0.07, rng.uniform(0.4, 0.9)
            else:
                gx += step
                continue
            cv.setFillColor(col)
            cv.setFillAlpha(min(a, 0.22))
            cv.drawPath(S._blob(cv, *ctx.P(x, y), r * s, rng, 9, 0.3), fill=1, stroke=0)
            gx += step
        gy += step
    cv.setFillAlpha(1)


def _cell_bank_hachures(cv, ctx, cells, lowink):
    """Hachures for cell-based banks next to a rectangular elevation area."""
    from maplib.grid import region_cells
    m = ctx.m
    high = set()
    for e in m.d.get("elevation", []):
        if "area" in e:
            high |= region_cells(e["area"])
    high -= set(cells)
    rng = rng_for(m.key, "cellhach")
    for (c, r) in sorted(cells):
        for (dc, dr) in ((0, -1), (1, 0), (0, 1), (-1, 0)):
            if (c + dc, r + dr) not in high:
                continue
            for i in range(6):
                t = (i + 0.5) / 6 + rng.uniform(-0.04, 0.04)
                ln = (0.8 if i % 2 == 0 else 0.5) * rng.uniform(0.85, 1.1)
                if dr:
                    gx, gy = c + t, r + (0 if dr < 0 else 1)
                    ex, ey = gx + rng.uniform(-0.05, 0.05), gy - dr * ln
                else:
                    gx, gy = c + (0 if dc < 0 else 1), r + t
                    ex, ey = gx - dc * ln, gy + rng.uniform(-0.05, 0.05)
                polyline(cv, ctx, [(gx, gy), (ex, ey)], C["lowink_line"] if lowink else C["bank_line"], 0.9)


def elevated(m):
    """[(outer_art, inner_art, spec)] for elevation entries that name a terrain area."""
    out = []
    for e in m.d.get("elevation", []):
        if "terrain" in e:
            g = named_art(m, e["terrain"])
            if g is not None and not g.is_empty:
                out.append((g, g.buffer(-float(e.get("bank", 1))), e))
    return out


BUILT = {"cobbles", "palisade", "hedge", "field", "stone_floor", "rock_wall"}


def draw_terrain(cv, ctx, lowink):
    import settings
    m = ctx.m
    x0, y0, x1, y1 = ctx.sheet.play_rect
    elev = elevated(m)
    elev_named = {e["terrain"]: (o, i) for o, i, e in elev}
    from layers import _hatch          # shared hatch patterns
    if not lowink:
        cv.setFillColor(C[TERRAIN[m.base]["fill"]])
        cv.rect(x0, y0, x1 - x0, y1 - y0, fill=1, stroke=0)
        ground_texture(cv, ctx)
        import landscapes
        import villages
        own = {sp.get("name") for _, _, sp in m.areas if sp.get("render") in villages.RENDERS + landscapes.RENDERS}
        for outer, inner, e in elev:                  # soft cast shadow of raised ground
            if e["terrain"] in own:                   # drifts and dunes draw their own
                continue
            if settings.own_shadow(m, e["terrain"]):
                continue
            ST.soft_shadow(cv, ctx, outer, 0.35, 0.45, 0.9, 0.5, 7)
    for kind, g, spec, idx in art(m):
        if g is None or g.is_empty:
            continue
        if spec.get("render") == "stakes":          # waist-high palisade (#44)
            import camp
            camp.draw_stakes(cv, ctx, g, spec, idx, lowink)
            continue
        if spec.get("render") == "packed":          # trails merged into trampled ground (#44)
            import camp
            camp.draw_packed(cv, ctx, idx, lowink)
            continue
        if spec.get("render"):          # free-form river art (#417)
            import wild
            wild.draw_area(cv, ctx, kind, g, spec, idx, lowink)
            continue
        rng = rng_for(m.key, "paint%d" % idx)
        t = TERRAIN[kind]
        water = t["fill"].startswith("water")
        if lowink:
            if kind == "bank" and "band_of" in spec:
                base = named_art(m, spec["band_of"])
                o, i = elev_named.get(spec["band_of"], (base, base.buffer(-float(spec.get("width", 1)))))
                ST.rock_face(cv, ctx, o, i, rng, lowink=True)
                continue
            stroke_geom(cv, ctx, g, C["lowink_line"], 0.9)
            if t["hatch"] and kind != "bank":
                _hatch(cv, ctx, gpath(cv, ctx, g), t["hatch"], C["lowink_hatch"], lw=0.5, geom=g)
            if kind == "bank":
                _cell_bank_hachures(cv, ctx, m.areas[idx][1], lowink)
            if water:
                _flow_lines(cv, ctx, spec, g, kind, lowink)
            continue
        if water:
            wet = O.fix(g.buffer(0.2))
            ST.fill(cv, ctx, wet, C["mud"], 0.55)
            ST.grass_blades(cv, ctx, wet, rng, outward=False, every=0.3, color=C["grass_dark"])
            ST.fill(cv, ctx, g, C[t["fill"]])
            for k, a in ((0.3, 0.3), (0.6, 0.3), (0.9, 0.25)):
                ST.fill(cv, ctx, g.buffer(-k), C["water_deep"], a if kind != "water_deep" else a + 0.1)
            ST.edge_wash(cv, ctx, g, C["paper"], 0.12, 0.4, 3)
            _flow_lines(cv, ctx, spec, g, kind, lowink)
            ST.ink_outline(cv, ctx, g, rng, 1.3, C["water_line"], 0.9)
        elif kind in ("trail", "road"):
            ST.fill(cv, ctx, O.fix(g.buffer(0.18).difference(g)), C["grass_dark"], 0.35)
            ST.fill(cv, ctx, g, C[t["fill"]])
            ST.edge_wash(cv, ctx, g, C["dirt_dark"], 0.45, 0.45, 5)
            ST.dashes(cv, ctx, g, rng, 2.4)
            ST.grass_blades(cv, ctx, g, rng, outward=False, every=0.2)
        elif kind == "grass":
            sg = ST.scallop(g, rng, 0.16)
            ST.fill(cv, ctx, sg, C["grass"])
            ST.edge_wash(cv, ctx, sg, C["grass_dark"], 0.5, 0.4)
            c = g.centroid
            ST.glow(cv, ctx, c.x, c.y, max(1.5, math.sqrt(g.area) * 0.6), alpha=0.35)
            ST.grass_blades(cv, ctx, sg, rng, outward=True, every=0.22)
        elif kind == "ridge_top":
            ST.fill(cv, ctx, g, C["ridge_top"])
            ST.edge_wash(cv, ctx, g, C["grass_dark"], 0.6, 0.35)
            c = g.centroid
            ST.glow(cv, ctx, c.x, c.y, math.sqrt(g.area) * 0.45, alpha=0.3)
        elif kind == "bank":
            if "band_of" in spec:
                base = named_art(m, spec["band_of"])
                o, i = elev_named.get(spec["band_of"], (base, base.buffer(-float(spec.get("width", 1)))))
                ST.fill(cv, ctx, g, C["bank"])
                ST.rock_face(cv, ctx, o, i, rng)
            else:
                ST.fill(cv, ctx, g, C["bank"])
                ST.edge_wash(cv, ctx, g, C["bank_line"], 0.3, 0.35)
                _cell_bank_hachures(cv, ctx, m.areas[idx][1], lowink)
        elif kind == "undergrowth":
            ST.fill(cv, ctx, g, C["undergrowth"], 0.55)
            _bushes_in(cv, ctx, g, rng)
        else:
            ST.fill(cv, ctx, g, C[t["fill"]])
            ST.edge_wash(cv, ctx, g, Color(0.2, 0.17, 0.12), 0.3, 0.3, 4)
            if t["hatch"] and t["hatch"] != "dots":
                _hatch(cv, ctx, gpath(cv, ctx, g), t["hatch"], C["ink_soft"], lw=0.35, spacing=0.3)
            if kind in BUILT:
                ST.ink_outline(cv, ctx, g, rng, 1.0, None, 0.7, 0.01)
    if not lowink:                     # cobbles, stakes, hedges, crops (#471)
        import structures
        structures.terrain_finish(cv, ctx)
    draw_trees(cv, ctx, lowink)
    if not lowink:
        lt = m.d.get("light", {})
        for p in lt.get("pools", []):
            ST.glow(cv, ctx, p["center"][0], p["center"][1], p.get("radius", 3), alpha=p.get("alpha", 0.3))
        if lt.get("shafts"):
            ST.light_shafts(cv, ctx, rng_for(m.key, "shafts"), int(lt["shafts"]))
        ST.vignette(cv, ctx, lt.get("vignette_depth", 4.5), lt.get("vignette", 0.5))


def _bushes_in(cv, ctx, g, rng):
    """Fill an undergrowth area with small inked shrubs. Each polygon is sampled in its own
    bounds, so blobs that lie far apart fill as densely as a single one (#1421)."""
    from shapely.prepared import prep
    pts = []
    for poly in O.polygons(g):
        pg = prep(poly)
        minx, miny, maxx, maxy = poly.bounds
        for _ in range(int(poly.area * 6)):
            x, y = rng.uniform(minx, maxx), rng.uniform(miny, maxy)
            if pg.contains(Point(x, y)):
                pts.append((y, x, rng.uniform(0.22, 0.36)))
    for y, x, r in sorted(pts):
        ST.crown(cv, ctx, x, y, r, rng, base=C["undergrowth"], trunk=False)


def _flow_lines(cv, ctx, spec, g, kind, lowink):
    rng = rng_for(ctx.m.key, "flow%s" % spec.get("name", ""))
    col = C["lowink_hatch"] if lowink else C["paper"]
    if "curve" in spec:
        sp = O.curve_spine(spec["curve"])
        w = float(spec.get("width", 2))
        nm = O._normals(sp, False)
        for off in (-0.3, -0.1, 0.12, 0.32):
            pts = [(p[0] + n[0] * off * w, p[1] + n[1] * off * w) for p, n in zip(sp, nm)]
            pts = O.displace(O.densify(pts, 0.3, False), rng, 0.08, 1.5, False)
            # broken strokes: keep runs where noise is high
            nzf = O.Noise1D(rng, 2.0, 2)
            run = []
            sacc = 0.0
            for a, b in zip(pts, pts[1:]):
                sacc += math.hypot(b[0] - a[0], b[1] - a[1])
                if nzf(sacc) > 0.15 and g.contains(Point(b)):
                    run.append(b)
                else:
                    if len(run) > 2:
                        polyline(cv, ctx, run, col, 0.9 if not lowink else 0.6, 0.7)
                    run = []
            if len(run) > 2:
                polyline(cv, ctx, run, col, 0.9 if not lowink else 0.6, 0.7)
    else:
        from layers import _hatch
        _hatch(cv, ctx, gpath(cv, ctx, g), "waves", C["water_line"] if not lowink else C["lowink_hatch"], lw=0.5)
    if not lowink:
        stroke_geom(cv, ctx, g, C["water_line"], 1.1, 0.8)


def tree_items(m):
    """[(gy, gx, R, kind, c, r)] for drawing: free trees when the map places
    them off-grid, else one tree per blocked tree square."""
    if getattr(m, "free_trees", None) is not None:
        return [(y, x, R, k, i, 0) for x, y, R, k, i in m.free_trees]
    items = []
    for (c, r), kind in sorted(m.trees.items()):
        R, dx, dy = getattr(m, "tree_style", {}).get((c, r), (0.6, 0, 0))
        items.append((r + 0.5 + dy, c + 0.5 + dx, R, kind, c, r))
    return items


def draw_trees(cv, ctx, lowink):
    m = ctx.m
    items = tree_items(m)
    import settings
    if settings.crown_style(m):              # `trees: {crowns: ...}`: woods of one setting
        return settings.draw_trees(cv, ctx, items, lowink)
    if not lowink:      # soft shadows first, so no crown is darkened by a neighbour's shadow
        for gy, gx, R, kind, c, r in items:
            g, _, _ = ST.lobed(gx, gy, R * (0.95 if kind == "conifer" else 1.0), rng_for(m.key, "crown%d_%d" % (c, r)))
            ST.soft_shadow(cv, ctx, g, 0.18 + 0.2 * R, 0.24 + 0.22 * R, 0.4, 0.42, 5)
    for gy, gx, R, kind, c, r in sorted(items):      # north first so southern crowns overlap
        rng = rng_for(m.key, "crown%d_%d" % (c, r))
        style = m.d.get("trees", {}).get("style")
        if style:
            import landscapes
            landscapes.tree(cv, ctx, gx, gy, R, kind, rng, style, lowink)
        elif kind == "conifer":
            ST.pine(cv, ctx, gx, gy, R * 0.95, rng, lowink)
        else:
            ST.crown(cv, ctx, gx, gy, R, rng, lowink=lowink)


# ------------------------------------------------------------ 03 details
def fern(cv, x, y, s, rng):
    cv.setStrokeColor(C["canopy"])
    cv.setLineWidth(0.7)
    a0 = rng.uniform(0, 2 * math.pi)
    for k in range(rng.randint(4, 6)):
        a = a0 + k * 2 * math.pi / 5 + rng.uniform(-0.2, 0.2)
        L = rng.uniform(0.14, 0.24) * s
        ex, ey = x + L * math.cos(a), y + L * math.sin(a)
        cv.line(x, y, ex, ey)
        for t in (0.35, 0.6, 0.85):
            px, py = x + (ex - x) * t, y + (ey - y) * t
            for sgn in (-1, 1):
                b = a + sgn * 0.9
                l2 = 0.05 * s * (1.1 - t)
                cv.line(px, py, px + l2 * math.cos(b), py + l2 * math.sin(b))


def flowers(cv, x, y, s, rng):
    for _ in range(rng.randint(2, 4)):
        cv.setFillColor(rng.choice([C["paper"], C["lamp"] if "lamp" in C else C["sand"], Color(0.72, 0.6, 0.82)]))
        cv.circle(x + rng.uniform(-0.1, 0.1) * s, y + rng.uniform(-0.1, 0.1) * s, 0.022 * s, fill=1, stroke=0)


def twig(cv, x, y, s, rng):
    cv.setStrokeColor(C["wood_dark"])
    cv.setLineWidth(0.8)
    a = rng.uniform(0, math.pi)
    L = rng.uniform(0.15, 0.3) * s
    ex, ey = x + L * math.cos(a), y + L * math.sin(a)
    cv.line(x, y, ex, ey)
    mx, my = (x + ex) / 2, (y + ey) / 2
    cv.line(mx, my, mx + 0.07 * s * math.cos(a + 0.7), my + 0.07 * s * math.sin(a + 0.7))


def draw_details(cv, ctx):
    m = ctx.m
    s = ctx.s
    rng = rng_for(m.key, "details2")
    nz = O.Noise2D(rng_for(m.key, "detailnz"), scale=4.0, octaves=2)
    canopy = [(gx, gy, R) for gy, gx, R, *_ in tree_items(m)]
    occupied = set()
    for cs in m.feature_cells.values():
        occupied |= cs
    feet = set()
    for b in m.buildings:
        feet |= m.building_cells(b, door_clear=False)

    def under_canopy(x, y):
        for cx, cy, R in canopy:
            if abs(cx - x) < R and abs(cy - y) < R and (cx - x) ** 2 + (cy - y) ** 2 < R * R:
                return True
        return False

    n = int(46 * 34 * 2.2)
    for _ in range(n):
        x, y = rng.uniform(0, 46), rng.uniform(0, 34)
        cr = (int(x), int(y))
        if cr in occupied or cr in feet:
            continue
        k = m.kind.get(cr, m.base)
        v = nz(x, y)
        px, py = ctx.P(x, y)
        if k in ("forest_floor", "ridge_top"):
            if under_canopy(x, y):
                continue
            roll = rng.random()
            if roll < 0.07 * v:
                S.bush(cv, px, py, s, rng, r=rng.uniform(0.16, 0.3))
            elif roll < 0.10 + 0.25 * v:
                fern(cv, px, py, s, rng)
            elif roll < 0.18 + 0.25 * v:
                S.rock(cv, px, py, s, rng)
            elif roll < 0.30:
                S.tuft(cv, px, py, s, rng)
            elif roll < 0.34:
                twig(cv, px, py, s, rng)
            elif roll < 0.345:
                S.mushroom(cv, px, py, s, rng, r=0.06)
        elif k == "grass":
            roll = rng.random()
            if roll < 0.45:
                S.tuft(cv, px, py, s, rng)
            elif roll < 0.6:
                flowers(cv, px, py, s, rng)
        elif k in ("trail", "road"):
            if rng.random() < 0.08:
                S.rock(cv, px, py, s, rng)
        elif k == "bank":
            roll = rng.random()
            if roll < 0.05:
                S.boulder(cv, px, py, s, rng, r=rng.uniform(0.12, 0.22))
            elif roll < 0.12:
                S.rock(cv, px, py, s, rng)
    # trail ruts, centre grass and puddles along curves
    for kind, g, spec, idx in art(m):
        if kind in ("trail", "road") and "curve" in spec and spec.get("render") not in ("snow_path", "sand_road", "mountain_road", "forest_track", "mire_path"):
            _ruts(cv, ctx, spec, g, rng)
        if TERRAIN[kind]["fill"].startswith("water") and spec.get("render") in (None, "river"):
            _reeds_along(cv, ctx, g, rng)


def _ruts(cv, ctx, spec, g, rng):
    sp = O.densify(O.curve_spine(spec["curve"]), 0.25, False)
    w = float(spec.get("width", 2))
    nm = O._normals(sp, False)
    gate = O.Noise1D(rng, 3.0, 2)
    ford = ctx.m.ford
    for off, col, lw, a in ((-0.24, C["dirt_dark"], 1.6, 0.8), (0.24, C["dirt_dark"], 1.6, 0.8),
                            (0.0, C["grass_dark"], 2.4, 0.45)):
        pts = [(p[0] + n[0] * off * w, p[1] + n[1] * off * w) for p, n in zip(sp, nm)]
        pts = O.displace(pts, rng, 0.05, 1.2, False)
        run, acc = [], 0.0
        for a_, b in zip(pts, pts[1:]):
            acc += math.hypot(b[0] - a_[0], b[1] - a_[1])
            ok = gate(acc + off * 7) > (-0.3 if off else 0.1) and g.contains(Point(b)) \
                and (int(b[0]), int(b[1])) not in ford
            if ok:
                run.append(b)
            else:
                if len(run) > 1:
                    polyline(cv, ctx, run, col, lw, a)
                run = []
        if len(run) > 1:
            polyline(cv, ctx, run, col, lw, a)
    # a few puddles on the ruts
    for _ in range(int(len(sp) / 30)):
        i = rng.randrange(len(sp))
        p, n = sp[i], nm[i]
        off = rng.choice((-0.24, 0.24)) * w
        q = (p[0] + n[0] * off, p[1] + n[1] * off)
        if (int(q[0]), int(q[1])) in ford or not g.contains(Point(q)):
            continue
        cv.setFillColor(C["water_line"])
        cv.setFillAlpha(0.45)
        cv.drawPath(S._blob(cv, *ctx.P(*q), rng.uniform(0.1, 0.18) * ctx.s, rng, 7, 0.3), fill=1, stroke=0)
        cv.setFillAlpha(1)


def _reeds_along(cv, ctx, g, rng):
    for poly in O.polygons(g):
        ring = poly.exterior
        L = ring.length
        k = 0.0
        while k < L:
            k += rng.uniform(0.6, 2.2)
            p = ring.interpolate(k)
            if not (0 < p.x < 46 and 0 < p.y < 34):
                continue
            cr = (int(p.x), int(p.y))
            if ctx.m.kind.get(cr) in ("trail", "road") or cr in ctx.m.ford:
                continue
            S.reeds(cv, *ctx.P(p.x, p.y), ctx.s, rng)
            if rng.random() < 0.3:
                S.stone(cv, *ctx.P(p.x + rng.uniform(-0.2, 0.2), p.y + rng.uniform(-0.2, 0.2)), ctx.s, rng, r=0.07)


# ------------------------------------------------------------ 06 elevation (natural)
def draw_elevation_natural(cv, ctx, arrow):
    from maplib.text import FONT_B, halo_text
    for outer, inner, e in elevated(ctx.m):
        h = float(e["height"])
        bank = float(e.get("bank", 1))
        for lv in range(5, int(h) + 1, 5):
            c = outer.buffer(-bank * lv / h)
            for poly in O.polygons(c):
                stroke_geom(cv, ctx, Polygon(poly.exterior), C["bank_line"], 1.6 if lv % 10 == 0 else 0.9)
                p = poly.exterior.interpolate(0.08, normalized=True)
                halo_text(cv, *ctx.P(p.x, p.y), "%d ft" % lv, size=10)
        ring = inner.exterior if hasattr(inner, "exterior") else None
        if ring is not None:
            for k in range(10):
                p = ring.interpolate(k / 10.0, normalized=True)
                q = nearest_points(outer.exterior, p)[0]
                dx, dy = q.x - p.x, q.y - p.y
                d = math.hypot(dx, dy) or 1
                arrow(cv, ctx, p.x + dx / d * 0.1, p.y + dy / d * 0.1, q.x + dx / d * 0.55, q.y + dy / d * 0.55)
        if e.get("label"):
            c = inner.centroid
            halo_text(cv, *ctx.P(c.x, inner.bounds[1] + 0.9), e["label"], size=14, font=FONT_B, align="center")


# ------------------------------------------------------------ 07 lighting (natural)
def dim_geometry(m, spec):
    """Dim zone following the art in painter order: areas of a dim kind add
    to the zone, areas of other kinds cut it."""
    kinds = set(spec.get("kinds", []))
    g = box(-2, -2, 48, 36) if m.base in kinds else Polygon()
    for k, a, sp, i in art(m):
        if a is None or a.is_empty:
            continue
        g = O.fix(g.union(a)) if k in kinds else O.fix(g.difference(a))
    return g


# ------------------------------------------------------------ 21 rules edges
def draw_rules_edges(cv, ctx):
    """Grid-exact outlines of the squares the rules use: difficult (brown
    dashed), water (blue dashed), blocked (solid dark)."""
    m = ctx.m
    from maplib.grid import cell_loops as loops

    def outline(cells, color, lw, dash):
        for lp in loops(cells):
            pts = lp + [lp[0]]
            polyline(cv, ctx, pts, color, lw, 0.9, dash)

    water = {c for c, k in m.kind.items() if TERRAIN[k]["fill"].startswith("water")}
    diff = m.difficult() - water
    outline(diff, C["bank_line"], 1.6, (6, 3))
    outline(water - m.blocked(), C["dm_blue"], 1.8, (8, 3))
    outline(m.blocked() - set(m.trees), C["ink"], 2.2, None)
    for (c, r) in sorted(m.trees):
        x0, y0 = ctx.P(c + 0.1, r + 0.9)
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(1.0)
        cv.line(x0, y0, x0 + 0.8 * ctx.s, y0 + 0.8 * ctx.s)
        cv.line(x0, y0 + 0.8 * ctx.s, x0 + 0.8 * ctx.s, y0)
