"""One drawing function per layer of the 20-layer stack (#399). Each takes
(cv, ctx) where ctx.sheet maps grid positions to points and ctx.m is the
MapModel. All art is vector."""
import math

from reportlab.lib.colors import Color
from reportlab.pdfgen.canvas import FILL_EVEN_ODD

from maplib import symbols as S
from maplib.grid import (PITCH, PT_PER_MM, cell, cell_loops, cell_name, col_letter, region,
                         region_cells, rng_for, round_corners)
from maplib.palette import C, GRID_GRAY, GRID_LINE_MM
from maplib.text import FONT, FONT_B, halo_text
import natural
import structures as style
import wild
import coast
import camp
import ruin
import crypt
import infernal
import chasm
import under
import landscapes
import villages
import settings
from mapdata import TERRAIN, building_nw, roster

# (number, name, default_on, never_print). Numbers 16 (Legend) and 17
# (Beginner guide) are retired: that content and the DM note text are printed
# on the Letter reference sheets built by sheets.py (#708), not on the map.
LAYERS = [
    (1, "01 Terrain - full color", True, False),
    (2, "02 Terrain - low ink", False, False),
    (3, "03 Terrain details", True, False),
    (4, "04 Building footprints", True, False),
    (5, "05 Building roofs (2D)", False, False),
    (6, "06 Elevation and contours", False, False),
    (7, "07 Lighting zones", False, False),
    (8, "08 Grid - squares", True, False),
    (9, "09 Grid - hex flat-top", False, False),
    (10, "10 Grid - hex pointy-top", False, False),
    (11, "11 Grid coordinates", True, False),
    (12, "12 Title and cartouche", True, False),
    (13, "13 Place labels", True, False),
    (14, "14 Building keys", False, False),
    (15, "15 Scale bar and compass", True, False),
    (18, "18 DM - secrets and traps", False, True),
    (19, "19 DM - encounters and start points", False, True),
    (20, "20 Print aids", False, False),
    (21, "21 Rules - grid-exact edges", False, False),
    (22, "22 Building interiors", True, False),
]
# Map-specific layers (numbered 23+), present only when the map YAML has the key.
EXTRA_LAYERS = [
    ("tide", (23, "23 Tide - high water", False, False)),     # cave_sea (#421)
    ("low_tide", (24, "24 Tide - low water", False, False)),  # cave_sea (#914)
]


def layers_for(model):
    """The layer table for one map: the common stack plus its own 23+ layers."""
    return list(LAYERS) + [row for key, row in EXTRA_LAYERS if model.d.get(key)]


SCALE_CHECK_MM = 100.0
SCALE_CHECK_IN = 4.0
LABEL_MIN_PT = 10


class Ctx:
    def __init__(self, sheet, model):
        self.sheet = sheet
        self.m = model
        self.s = PITCH

    def P(self, gx, gy):
        return self.sheet.P(gx, gy)

    def cc(self, c):
        """Centre of square `c` (name or (c, r)) in points."""
        c, r = cell(c)
        return self.P(c + 0.5, r + 0.5)

    def rect_pt(self, reg):
        """Region 'C4-H9' -> (x0, y0, x1, y1) points (y up)."""
        c0, r0, c1, r1 = region(reg)
        x0, y1 = self.P(c0, r0)
        x1, y0 = self.P(c1 + 1, r1 + 1)
        return (x0, y0, x1, y1)

    def rng(self, salt):
        return rng_for(self.m.key, salt)


# ------------------------------------------------------------ helpers
def _extend_edges(loop, cols, rows):
    """Push vertices on the map boundary 1 square outward so rounding never
    pulls a shape away from the sheet edge (the play area is clipped)."""
    out = []
    for x, y in loop:
        x = -1 if x <= 0 else cols + 1 if x >= cols else x
        y = -1 if y <= 0 else rows + 1 if y >= rows else y
        out.append((x, y))
    return out


def _path_from_loops(cv, ctx, loops, smooth):
    p = cv.beginPath()
    for loop in loops:
        loop = _extend_edges(loop, ctx.sheet.cols, ctx.sheet.rows)
        pts = round_corners(loop, 0.8 if smooth else 0.12)
        q = [ctx.P(*xy) for xy in pts]
        p.moveTo(*q[0])
        for xy in q[1:]:
            p.lineTo(*xy)
        p.close()
    return p


def _clip_play(cv, ctx):
    x0, y0, x1, y1 = ctx.sheet.play_rect
    p = cv.beginPath()
    p.rect(x0, y0, x1 - x0, y1 - y0)
    cv.clipPath(p, stroke=0, fill=0)


def _hatch(cv, ctx, path, style, color, lw=0.6, spacing=0.25, rng=None, geom=None):
    """Fill pattern clipped to `path`. `geom` (shapely, grid units) limits the
    'dots' style to the dots that fall inside it (#478)."""
    x0, y0, x1, y1 = ctx.sheet.play_rect
    s = ctx.s
    cv.saveState()
    cv.clipPath(path, stroke=0, fill=0, fillMode=FILL_EVEN_ODD)
    cv.setStrokeColor(color)
    cv.setFillColor(color)
    cv.setLineWidth(lw)
    if style in ("diag", "diag_dense"):
        sp = spacing * s
        d = (y1 - y0)
        k = x0 - d
        while k < x1:
            cv.line(k, y0, k + d, y1)
            k += sp
    elif style == "cross":
        sp = spacing * s
        k = x0
        while k < x1:
            cv.line(k, y0, k, y1)
            k += sp
        k = y0
        while k < y1:
            cv.line(x0, k, x1, k)
            k += sp
    elif style in ("waves", "waves2"):
        sp = (0.33 if style == "waves" else 0.2) * s
        yy = y0 + sp / 2
        while yy < y1:
            p = cv.beginPath()
            p.moveTo(x0, yy)
            xx = x0
            while xx < x1:
                p.curveTo(xx + 0.1 * s, yy + 0.05 * s, xx + 0.15 * s, yy - 0.05 * s, xx + 0.25 * s, yy)
                xx += 0.25 * s
            cv.drawPath(p, stroke=1, fill=0)
            yy += sp
    elif style == "dots":
        rng = rng or ctx.rng("dots")
        sp = 0.2 * s
        bx0, by0, bx1, by1 = x0, y0, x1, y1
        inside = None
        if geom is not None and not geom.is_empty:
            # Only the dots that can fall inside `geom` (#478): same lattice as the
            # sheet-wide pattern, restricted to the geometry's bounds and interior.
            from shapely.geometry import Point
            from shapely.prepared import prep
            gx0, gy0, gx1, gy1 = geom.bounds
            ax, ay = ctx.P(gx0, gy0)
            bx, by = ctx.P(gx1, gy1)
            bx0, bx1 = max(x0, min(ax, bx) - sp), min(x1, max(ax, bx) + sp)
            by0, by1 = max(y0, min(ay, by) - sp), min(y1, max(ay, by) + sp)
            ox, oy = ctx.P(0, 0)
            ux, uy = ctx.P(1, 1)
            kx, ky = ux - ox, uy - oy
            pg = prep(geom.buffer(0.05))
            inside = lambda X, Y: pg.contains(Point((X - ox) / kx, (Y - oy) / ky))
        j = max(0, int(math.floor((by0 - y0) / sp)))
        yy = y0 + j * sp
        while yy < by1:
            off = sp / 2 if j % 2 else 0
            i = max(0, int(math.floor((bx0 - x0 - off) / sp)))
            xx = x0 + off + i * sp
            while xx < bx1:
                X, Y = xx + rng.uniform(-2, 2), yy + rng.uniform(-2, 2)
                if inside is None or inside(X, Y):
                    cv.circle(X, Y, 0.7, fill=1, stroke=0)
                xx += sp
            yy += sp
            j += 1
    cv.restoreState()


def _box(cv, ctx, reg, title=None, fill=None, title_size=16, edge=None):
    x0, y0, x1, y1 = ctx.rect_pt(reg)
    pad = 6
    cv.setFillColor(fill or C["parchment"])
    cv.setStrokeColor(edge or C["parchment_edge"])
    cv.setLineWidth(1.6)
    cv.roundRect(x0 + pad, y0 + pad, x1 - x0 - 2 * pad, y1 - y0 - 2 * pad, 8, fill=1, stroke=1)
    ytop = y1 - pad - 10
    if title:
        cv.setFillColor(C["ink"])
        cv.setFont(FONT_B, title_size)
        cv.drawString(x0 + pad + 12, ytop - title_size, title)
        ytop -= title_size + 10
    return (x0 + pad + 12, y0 + pad + 10, x1 - pad - 12, ytop)


def _cell_kind_cells(m, kinds):
    return {c for c, k in m.kind.items() if k in kinds}


# ------------------------------------------------------------ 01 / 02 terrain
def _terrain(cv, ctx, lowink):
    cv.saveState()
    _clip_play(cv, ctx)
    natural.draw_terrain(cv, ctx, lowink)
    cv.restoreState()


def layer_terrain_color(cv, ctx):
    _terrain(cv, ctx, lowink=False)


def layer_terrain_lowink(cv, ctx):
    _terrain(cv, ctx, lowink=True)


# ------------------------------------------------------------ 03 details
def layer_details(cv, ctx):
    m = ctx.m
    s = ctx.s
    rng = ctx.rng("details")
    cv.saveState()
    _clip_play(cv, ctx)
    natural.draw_details(cv, ctx)
    overlay = m.d.get("rules_overlay", False)   # rules marks on layer 21 only (#417)
    # ford stepping stones (grid-placed; free-form maps draw their own ford bed)
    for (c, r) in ([] if overlay else sorted(m.ford)):
        for _ in range(4):
            S.stone(cv, *ctx.P(c + rng.uniform(0.1, 0.9), r + rng.uniform(0.1, 0.9)), s, rng,
                    r=rng.uniform(0.07, 0.12))
    # features
    for f in m.features:
        t = f["type"]
        if t == "log":
            (ax, ay), (bx, by) = f["from"], f["to"]
            S.log(cv, *ctx.P(ax, ay), *ctx.P(bx, by), s, rng, width=0.55)
        elif t == "cart":
            S.cart(cv, *ctx.cc(f["cells"][0]), s, rng, angle=f.get("angle", 12))
        elif t == "barrels":
            style.barrels(cv, ctx, ctx.cc(f["cells"][0]))
        elif t == "footbridge":
            x0, y0, x1, y1 = ctx.rect_pt(f["rect"])
            S.log(cv, x0 + 0.05 * s, (y0 + y1) / 2 - 0.15 * s, x1 - 0.05 * s, (y0 + y1) / 2 - 0.12 * s, s, rng,
                  width=0.32)
            S.log(cv, x0 + 0.08 * s, (y0 + y1) / 2 + 0.17 * s, x1 - 0.08 * s, (y0 + y1) / 2 + 0.14 * s, s, rng,
                  width=0.32)
        elif t == "stone_ring":
            cx, cy = f["center"]
            R = f["radius"]
            for i in range(11):
                a = 2 * math.pi * i / 11
                S.boulder(cv, *ctx.P(cx + R * math.cos(a), cy + R * math.sin(a)), s, rng, r=0.2)
        elif t == "campfire":
            S.campfire(cv, *ctx.cc(f["cells"][0]), s, rng)
        elif t == "crate":
            style.crate(cv, ctx, ctx.cc(f["cells"][0]), rng)
        elif t == "boulder":
            for cc in sorted(m.feature_cells[f["name"]]):
                S.boulder(cv, *ctx.cc(cc), s, rng)
        elif t == "lantern":
            for cc in sorted(m.feature_cells[f["name"]]):
                style.lantern(cv, ctx, ctx.cc(cc))
        elif t == "bridge":
            style.bridge(cv, ctx, f["rect"], rng)
        elif t in wild.FEATURES:
            wild.draw_feature(cv, ctx, f)
        elif t in coast.FEATURES:
            coast.draw_feature(cv, ctx, f)
        elif t in camp.FEATURES:
            camp.draw_feature(cv, ctx, f)
        elif t in ruin.FEATURES:
            ruin.draw_feature(cv, ctx, f)
        elif t in crypt.FEATURES:
            crypt.draw_feature(cv, ctx, f)
        elif t in infernal.FEATURES:
            infernal.draw_feature(cv, ctx, f)
        elif t in chasm.FEATURES:
            chasm.draw_feature(cv, ctx, f)
        elif t in settings.FEATURES:
            settings.draw_feature(cv, ctx, f)
        elif t in under.FEATURES:
            under.draw_feature(cv, ctx, f)
        elif t in villages.FEATURES:
            villages.draw_feature(cv, ctx, f)
        elif t in landscapes.FEATURES:
            landscapes.draw_feature(cv, ctx, f)
    import dressing
    dressing.draw_items(cv, ctx)
    wild.draw_current(cv, ctx)
    wild.draw_wildlife(cv, ctx)
    # difficult terrain markers
    for (c, r) in ([] if overlay else sorted(m.difficult())):
        S.difficult_mark(cv, *ctx.P(c + 0.04, r + 0.04), s)
    cv.restoreState()


def _run(m, c, r, k, dc, dr):
    """Length of the straight run of kind k through (c, r) along (dc, dr)."""
    n = 1
    for sgn in (1, -1):
        cc, rr = c + sgn * dc, r + sgn * dr
        while m.kind.get((cc, rr)) == k:
            n += 1
            cc, rr = cc + sgn * dc, rr + sgn * dr
    return n


# ------------------------------------------------------------ 04 / 05 / 14 buildings
def _bldg_rect(ctx, b):
    c0, r0 = building_nw(b)
    w, h = (b["h"], b["w"]) if b.get("rot", 0) == 90 else (b["w"], b["h"])
    x0, y1 = ctx.P(c0, r0)
    x1, y0 = ctx.P(c0 + w, r0 + h)
    return x0, y0, x1, y1, c0, r0, w, h


def layer_footprints(cv, ctx):
    style.footprints(cv, ctx)
    wild.draw_piece_footprints(cv, ctx)


def layer_roofs(cv, ctx):
    style.roofs(cv, ctx)
    landscapes.draw_roofs(cv, ctx)
    wild.draw_piece_tops(cv, ctx)
    camp.draw_tops(cv, ctx)
    ruin.draw_tops(cv, ctx)


def layer_interiors(cv, ctx):
    style.interiors(cv, ctx)


def layer_building_keys(cv, ctx):
    for b in ctx.m.buildings:
        x0, y0, x1, y1, *_ = _bldg_rect(ctx, b)
        s = "%s #%s" % (b["key"], b.get("issue", "?"))
        if b.get("copy"):
            s = "%s (copy %d) #%s" % (b["key"], b["copy"], b.get("issue", "?"))
        halo_text(cv, (x0 + x1) / 2, (y0 + y1) / 2 - 5, s, size=LABEL_MIN_PT, align="center")


# ------------------------------------------------------------ 06 elevation
def layer_elevation(cv, ctx):
    m = ctx.m
    cv.saveState()
    _clip_play(cv, ctx)
    natural.draw_elevation_natural(cv, ctx, _arrow)
    wild.draw_elevation(cv, ctx, _arrow)
    camp.draw_elevation(cv, ctx)
    ruin.draw_elevation(cv, ctx, _arrow)
    chasm.draw_elevation(cv, ctx)
    under.draw_elevation(cv, ctx, _arrow)
    landscapes.draw_elevation(cv, ctx)
    for e in m.d.get("elevation", []):
        if "area" not in e:
            continue
        c0, r0, c1, r1 = region(e["area"])
        h = float(e["height"])
        bank = float(e.get("bank", 1))
        levels = [k * 5 for k in range(1, int(h // 5) + 1)]
        for lv in levels:
            inset = bank * lv / h
            gx0, gy0, gx1, gy1 = c0 + inset, r0 + inset, c1 + 1 - inset, r1 + 1 - inset
            xa, ya = ctx.P(gx0, gy1)
            xb, yb = ctx.P(gx1, gy0)
            cv.setStrokeColor(C["bank_line"])
            cv.setLineWidth(1.6 if lv % 10 == 0 else 0.9)
            cv.roundRect(xa, ya, xb - xa, yb - ya, 0.3 * ctx.s, fill=0, stroke=1)
            halo_text(cv, xa + 0.4 * ctx.s, yb - 0.12 * ctx.s - 10, "%d ft" % lv, size=LABEL_MIN_PT)
        # slope arrows across the bank, pointing downhill
        cv.setStrokeColor(C["ink_soft"])
        cv.setFillColor(C["ink_soft"])
        cv.setLineWidth(1.2)
        mids = [((c0 + c1 + 1) / 2, r0, 0, -1), ((c0 + c1 + 1) / 2, r1 + 1, 0, 1),
                (c0, (r0 + r1 + 1) / 2, -1, 0), (c1 + 1, (r0 + r1 + 1) / 2, 1, 0)]
        for gx, gy, dx, dy in mids:
            for k in (-3, 3):
                sx, sy = gx + (k if dy else 0) - dx * bank, gy + (k if dx else 0) - dy * bank
                _arrow(cv, ctx, sx + dx * 0.15, sy + dy * 0.15, sx + dx * (bank + 0.6), sy + dy * (bank + 0.6))
        if e.get("label"):
            halo_text(cv, *ctx.P((c0 + c1 + 1) / 2, r0 + bank + 0.9), e["label"], size=14, font=FONT_B,
                      align="center")
    for sp in m.d.get("spot_heights", []):
        x, y = ctx.cc(sp["at"])
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(1.0)
        cv.line(x - 5, y, x + 5, y)
        cv.line(x, y - 5, x, y + 5)
        halo_text(cv, x + 7, y + 4, "%s ft" % sp["text"], size=LABEL_MIN_PT)
    cv.restoreState()


def _arrow(cv, ctx, gx0, gy0, gx1, gy1):
    x0, y0 = ctx.P(gx0, gy0)
    x1, y1 = ctx.P(gx1, gy1)
    cv.line(x0, y0, x1, y1)
    a = math.atan2(y1 - y0, x1 - x0)
    L = 8
    p = cv.beginPath()
    p.moveTo(x1, y1)
    p.lineTo(x1 - L * math.cos(a - 0.4), y1 - L * math.sin(a - 0.4))
    p.lineTo(x1 - L * math.cos(a + 0.4), y1 - L * math.sin(a + 0.4))
    p.close()
    cv.drawPath(p, fill=1, stroke=0)


# ------------------------------------------------------------ 07 lighting
def layer_lighting(cv, ctx):
    m = ctx.m
    L = m.d.get("lighting")
    if not L:
        return
    cv.saveState()
    _clip_play(cv, ctx)
    if m.d.get("underground"):             # dark by default, rock stops light (#40, #41, #42)
        under.draw_dark(cv, ctx, _hatch)
        cv.restoreState()
        return
    for zone, style, sp, lw in (("dim", "diag", 0.25, 0.7), ("dark", "diag_dense", 0.09, 0.9)):
        spec = L.get(zone)
        if not spec:
            continue
        geom = natural.dim_geometry(m, spec) if "kinds" in spec else None
        for nm in spec.get("areas", []):          # named terrain areas (art outline)
            g = natural.named_art(m, nm)
            if g is not None and not g.is_empty:
                geom = g if geom is None else natural.O.fix(geom.union(g))
        if geom is not None and spec.get("minus"):
            for nm in spec["minus"]:
                g = natural.named_art(m, nm)
                if g is not None:
                    geom = natural.O.fix(geom.difference(g))
        cells = set()
        for r in spec.get("rects", []):
            cells |= region_cells(r)
        if cells:
            cg = natural.O.fix(natural.Polygon()) if geom is None else geom
            rect_geom = natural.O.union([natural.box(c, r, c + 1, r + 1) for c, r in cells])
            geom = rect_geom if geom is None else natural.O.fix(geom.union(rect_geom))
        if geom is None or geom.is_empty:
            continue
        if L.get("tint"):                  # shade the zones as well as hatching them (#45)
            natural.fill_geom(cv, ctx, geom, camp.NIGHT, 0.25 if zone == "dim" else 0.55)
        path = natural.gpath(cv, ctx, geom)
        _hatch(cv, ctx, path, style, Color(0.2, 0.2, 0.3), lw=lw, spacing=sp)
    if L.get("lights"):                    # night view with cast shadows (#44)
        camp.draw_light(cv, ctx, _hatch)
    if L.get("fog"):
        wild.draw_fog(cv, ctx)
    if L.get("squall"):                    # wind-driven snow (#39)
        chasm.draw_squall(cv, ctx)
    cv.restoreState()


# ------------------------------------------------------------ 08-10 grids
def _grid_style(cv):
    cv.setStrokeColor(Color(0, 0, 0))
    cv.setStrokeAlpha(GRID_GRAY)
    cv.setBlendMode("Multiply")
    cv.setLineWidth(GRID_LINE_MM * PT_PER_MM)


def layer_grid_squares(cv, ctx):
    sh = ctx.sheet
    x0, y0, x1, y1 = sh.play_rect
    cv.saveState()
    _grid_style(cv)
    for c in range(sh.cols + 1):
        x = x0 + c * ctx.s
        cv.line(x, y0, x, y1)
    for r in range(sh.rows + 1):
        y = y0 + r * ctx.s
        cv.line(x0, y, x1, y)
    cv.restoreState()


def _hex_grid(cv, ctx, pointy):
    sh = ctx.sheet
    cv.saveState()
    _clip_play(cv, ctx)
    _grid_style(cv)
    R = 1.0 / math.sqrt(3)            # circumradius, 1 in across flats
    p = cv.beginPath()
    if not pointy:                    # flat-top: columns 1.5R apart, rows 1 apart
        ncol = int(sh.cols / (1.5 * R)) + 3
        for i in range(-1, ncol):
            for j in range(-1, sh.rows + 2):
                cx = 0.5 + i * 1.5 * R
                cy = 0.5 + j + (0.5 if i % 2 else 0.0)
                _hex_path(p, ctx, cx, cy, R, 0)
    else:                             # pointy-top: rows 1.5R apart, columns 1 apart
        nrow = int(sh.rows / (1.5 * R)) + 3
        for j in range(-1, nrow):
            for i in range(-1, sh.cols + 2):
                cx = 0.5 + i + (0.5 if j % 2 else 0.0)
                cy = 0.5 + j * 1.5 * R
                _hex_path(p, ctx, cx, cy, R, 30)
    cv.drawPath(p, stroke=1, fill=0)
    cv.restoreState()


def _hex_path(p, ctx, cx, cy, R, rot):
    pts = [ctx.P(cx + R * math.cos(math.radians(60 * k + rot)), cy + R * math.sin(math.radians(60 * k + rot)))
           for k in range(6)]
    p.moveTo(*pts[0])
    for q in pts[1:]:
        p.lineTo(*q)
    p.close()


def layer_grid_hex_flat(cv, ctx):
    _hex_grid(cv, ctx, pointy=False)


def layer_grid_hex_pointy(cv, ctx):
    _hex_grid(cv, ctx, pointy=True)


# ------------------------------------------------------------ 11 coordinates
def layer_coordinates(cv, ctx):
    sh = ctx.sheet
    x0, y0, x1, y1 = sh.play_rect
    size = 14
    # labels sit in the middle of the band between the plotter margin (0.5 in)
    # and the grid edge
    off_x = (sh.border_x - 36) / 2.0
    off_y = (sh.border_y - 36) / 2.0
    cv.setFillColor(C["ink"])
    cv.setFont(FONT_B, size)
    for c in range(sh.cols):
        x = x0 + (c + 0.5) * ctx.s
        s = col_letter(c)
        cv.drawCentredString(x, y1 + off_y - size * 0.35, s)
        cv.drawCentredString(x, y0 - off_y - size * 0.35, s)
    for r in range(sh.rows):
        y = y1 - (r + 0.5) * ctx.s - size * 0.35
        cv.drawCentredString(x0 - off_x, y, str(r + 1))
        cv.drawCentredString(x1 + off_x, y, str(r + 1))


# ------------------------------------------------------------ 12 cartouche
def layer_cartouche(cv, ctx):
    d = ctx.m.d
    reg = d["layout"]["cartouche"]
    x0, y0, x1, y1 = ctx.rect_pt(reg)
    pad = 6
    cv.setFillColor(C["parchment"])
    cv.setStrokeColor(C["parchment_edge"])
    cv.setLineWidth(3)
    cv.roundRect(x0 + pad, y0 + pad, x1 - x0 - 2 * pad, y1 - y0 - 2 * pad, 14, fill=1, stroke=1)
    cv.setLineWidth(1)
    cv.roundRect(x0 + pad + 6, y0 + pad + 6, x1 - x0 - 2 * pad - 12, y1 - y0 - 2 * pad - 12, 10, fill=0, stroke=1)
    cx = (x0 + x1) / 2
    cv.setFillColor(C["ink"])
    cv.setFont(FONT_B, 48)
    cv.drawCentredString(cx, y1 - pad - 70, d["title"])
    cv.setFont(FONT, 18)
    cv.drawCentredString(cx, y1 - pad - 104, d.get("subtitle", ""))
    cv.setFont(FONT, 12)
    paper = {"archE": "ARCH E 36 x 48 in", "roll42": "42 x 60 in roll"}[ctx.sheet.paper]
    meta = "%s  |  version %s, %s  |  issue #%s  |  1 square = 5 ft, 1 in grid, %s, plot at 100 %%" % (
        d.get("set", ""), d.get("version", "1.0"), d.get("date", ""), d.get("issue", "?"), paper)
    cv.drawCentredString(cx, y0 + pad + 22, meta)


# ------------------------------------------------------------ 13 labels
def layer_labels(cv, ctx):
    for lb in ctx.m.d.get("labels", []):
        gx, gy = lb["at"] if isinstance(lb["at"], list) else (cell(lb["at"])[0] + 0.5, cell(lb["at"])[1] + 0.5)
        size = max(LABEL_MIN_PT, lb.get("size", 12))
        x, y = ctx.P(gx, gy)
        halo_text(cv, x, y - size * 0.35, lb["text"], size=size, font=FONT_B if size >= 14 else FONT,
                  align="center", angle=lb.get("angle", 0))


# ------------------------------------------------------------ 15 scale + compass
def layer_scale(cv, ctx):
    reg = ctx.m.d["layout"]["scale"]
    box = _box(cv, ctx, reg, None)
    x0, y0, x1, ytop = box
    s = ctx.s
    # compass rose
    cx, cy = (x0 + x1) / 2, ytop - 1.0 * s
    R = 0.85 * s
    for k in range(8):
        a = math.radians(90 - 45 * k)
        L = R if k % 2 == 0 else R * 0.55
        for side in (-1, 1):
            p = cv.beginPath()
            p.moveTo(cx, cy)
            p.lineTo(cx + L * math.cos(a), cy + L * math.sin(a))
            p.lineTo(cx + 0.14 * s * math.cos(a + side * math.pi / 2), cy + 0.14 * s * math.sin(a + side * math.pi / 2))
            p.close()
            cv.setFillColor(C["ink"] if side < 0 else C["parchment"])
            cv.setStrokeColor(C["ink"])
            cv.setLineWidth(0.8)
            cv.drawPath(p, fill=1, stroke=1)
    cv.setFillColor(C["ink"])
    cv.setFont(FONT_B, 18)
    cv.drawCentredString(cx, cy + R + 6, "N")
    # scale bar 0-30 ft = 6 squares
    y = cy - R - 0.75 * s
    bx = cx - 3 * s
    for i in range(6):
        cv.setFillColor(C["ink"] if i % 2 == 0 else C["paper"])
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(0.8)
        cv.rect(bx + i * s, y, s, 0.16 * s, fill=1, stroke=1)
    cv.setFillColor(C["ink"])
    cv.setFont(FONT, 11)
    for i in range(7):
        cv.drawCentredString(bx + i * s, y + 0.16 * s + 4, "%d" % (i * 5))
    cv.drawString(bx + 6 * s + 6, y + 2, "ft")
    cv.drawCentredString(cx, y - 14, "Scale: 1 square = 5 ft (1 in)")
    # scale-check bars: exact 100 mm and 4 in rectangles (check_pdf measures these)
    y2 = y - 0.75 * s
    mm100 = SCALE_CHECK_MM * PT_PER_MM
    cv.setFillColor(C["ink"])
    cv.setStrokeColor(C["ink"])
    cv.setLineWidth(0)
    cv.rect(x0 + 6, y2, mm100, 8, fill=1, stroke=0)
    for k in range(11):
        cv.rect(x0 + 6 + k * mm100 / 10 - 0.25, y2 + 8, 0.5, 5 if k % 5 else 9, fill=1, stroke=0)
    cv.setFont(FONT, 11)
    cv.drawString(x0 + 6, y2 - 13, "100 mm - measure me")
    y3 = y2 - 0.6 * s
    in4 = SCALE_CHECK_IN * 72.0
    cv.rect(x0 + 6, y3, in4, 8, fill=1, stroke=0)
    for k in range(17):
        cv.rect(x0 + 6 + k * 18 - 0.25, y3 + 8, 0.5, 9 if k % 4 == 0 else 4, fill=1, stroke=0)
    cv.drawString(x0 + 6, y3 - 13, "4 in - measure me (plot at 100 %, no fit-to-page)")


# ------------------------------------------------------------ legend (reference sheet)
# Features drawn as steps; `wagon` is the large form of `cart` (#44).
STAIR_TYPES = {"cliff_stair", "broken_stair", "crypt_steps"}
CART_TYPES = {"cart", "wagon"}


def _legend_shows(m):
    """Which of the general legend entries the map needs (#1407)."""
    used = set(m.kind.values())
    types = {f["type"] for f in m.features}
    return {
        "door": any(b.get("doors") for b in m.buildings),
        "stairs": bool(types & STAIR_TYPES),
        "difficult": bool(m.difficult()),
        "shallow": bool(used & {"stream", "water_shallow"}),
        "deep": "water_deep" in used,
        "tree": bool(m.trees),
        "log": "log" in types,
        "cart": bool(types & CART_TYPES),
        "bank": "bank" in used,
        "light": bool(m.d.get("lighting")),
        "secret": True,                    # always listed: leaving it out would tell players there is none
    }


def legend_items(cv, ctx):
    """[(label, draw(x, y))] for the map's legend; each icon is centred on
    (x, y) and sized from ctx.s. Drawn on the player reference sheet."""
    s = ctx.s
    rng = ctx.rng("legend")
    overlay = ctx.m.d.get("rules_overlay", False)
    diff_label = "Difficult terrain (exact squares: layer 21)" if overlay else "Difficult terrain"
    shows = _legend_shows(ctx.m)
    items = [(label, draw) for key, label, draw in (
        ("door", "Door", lambda x, y: S.door(cv, x, y, s)),
        ("stairs", "Stairs", lambda x, y: S.stairs(cv, x, y, s, w=0.5, h=0.5)),
        ("difficult", diff_label, lambda x, y: (_legend_sq(cv, x, y, s, C["forest_floor"]),
                                                S.difficult_mark(cv, x - 0.25 * s, y + 0.25 * s, s))),
        ("shallow", "Shallow water (difficult)", lambda x, y: _legend_sq(cv, x, y, s, C["water_shallow"])),
        ("deep", "Deep water (swim)", lambda x, y: _legend_sq(cv, x, y, s, C["water_deep"])),
        ("tree", "Tree: blocks its square, half cover", lambda x, y: S.tree_canopy(cv, x, y, s * 0.6, rng)),
        ("log", "Half cover (log, low wall)",
         lambda x, y: S.log(cv, x - 0.3 * s, y, x + 0.3 * s, y, s, rng, width=0.3)),
        ("cart", "Three-quarters cover (cart)", lambda x, y: S.cart(cv, x, y, s * 0.8, rng)),
        ("bank", "Steep bank (high side up)", lambda x, y: _legend_bank(cv, x, y, s)),
        ("light", "Dim light / darkness (layer 07)", lambda x, y: _legend_light(cv, ctx, x, y, s)),
        ("secret", "Trap or secret (DM layer)", lambda x, y: _marker(cv, x, y, "T", C["dm_red"], 0.18 * s)),
    ) if shows[key]]
    used = set(ctx.m.kind.values())
    if ctx.m.d.get("underground"):         # caves: only the surface entries the map can use (see #1407)
        keep = ["Difficult", "Dim light", "Trap or secret", "Secret door"]
        keep += ["Shallow water"] if any(sp.get("render") == "dark_water" for _, _, sp in ctx.m.areas) else []
        keep += ["Deep water"] if "water_deep" in used else []
        items = [it for it in items if it[0].startswith(tuple(keep))]
    if "palisade" in used:
        items.append(("Palisade: blocks movement", lambda x, y: _legend_sq(cv, x, y, s, C["wood_dark"])))
    if "hedge" in used:
        items.append(("Hedge: blocks movement", lambda x, y: _legend_sq(cv, x, y, s, C["canopy_dark"])))
    if "field" in used:
        items.append(("Field: normal terrain", lambda x, y: _legend_sq(cv, x, y, s, C["field"])))
    if "reeds" in used:
        items.append(("Reed bed: difficult, lightly obscured", lambda x, y: (
            _legend_sq(cv, x, y, s, C["reed"]),
            [wild.reed_clump(cv, ctx, *_grid_of(ctx, x + dx * s, y + dy * s), rng, 0.8)
             for dx, dy in ((-0.12, 0.1), (0.1, 0.05), (0.0, -0.12))])))
    if "gravel" in used:
        items.append(("Gravel bar: normal ground", lambda x, y: _legend_sq(cv, x, y, s, C["gravel"])))
    if ctx.m.d.get("current"):
        items.append(("Current: swimmers drift downstream", lambda x, y: _legend_current(cv, x, y, s)))
    items += coast.legend_items(cv, ctx, _legend_sq)
    items += camp.legend_items(cv, ctx, _legend_sq)
    items += ruin.legend_items(cv, ctx, _legend_sq)
    items += crypt.legend_items(cv, ctx, _legend_sq)
    items += infernal.legend_items(cv, ctx, _legend_sq)
    items += settings.legend_items(cv, ctx, _legend_sq)
    items += chasm.legend_items(cv, ctx, _legend_sq)
    items += under.legend_items(cv, ctx, _legend_sq)
    items += villages.legend_items(cv, ctx, _legend_sq)
    items += landscapes.legend_items(cv, ctx, _legend_sq)
    return items


def _grid_of(ctx, x, y):
    """PDF point -> grid position (inverse of ctx.P)."""
    x0, y0, x1, y1 = ctx.sheet.play_rect
    return (x - x0) / ctx.s, (y1 - y) / ctx.s


def _legend_current(cv, x, y, s):
    cv.saveState()
    cv.setStrokeColor(C["water_line"])
    cv.setFillColor(C["water_line"])
    cv.setLineWidth(1.8)
    cv.line(x - 0.28 * s, y, x + 0.15 * s, y)
    p = cv.beginPath()
    p.moveTo(x + 0.3 * s, y)
    p.lineTo(x + 0.12 * s, y + 0.09 * s)
    p.lineTo(x + 0.12 * s, y - 0.09 * s)
    p.close()
    cv.drawPath(p, fill=1, stroke=0)
    cv.restoreState()


def _legend_sq(cv, x, y, s, col):
    cv.setFillColor(col)
    cv.setStrokeColor(C["ink"])
    cv.setLineWidth(0.6)
    cv.rect(x - 0.25 * s, y - 0.25 * s, 0.5 * s, 0.5 * s, fill=1, stroke=1)


def _legend_bank(cv, x, y, s):
    _legend_sq(cv, x, y, s, C["bank"])
    cv.setStrokeColor(C["bank_line"])
    for i in range(5):
        xx = x - 0.25 * s + (i + 0.5) * 0.1 * s
        cv.line(xx, y + 0.25 * s, xx, y - (0.1 if i % 2 else 0.2) * s)


def _legend_light(cv, ctx, x, y, s):
    for dx, sp in ((-0.13, 0.25), (0.13, 0.09)):
        p = cv.beginPath()
        p.rect(x + dx * s - 0.12 * s, y - 0.25 * s, 0.24 * s, 0.5 * s)
        cv.setStrokeColor(C["ink"])
        cv.setLineWidth(0.6)
        cv.rect(x + dx * s - 0.12 * s, y - 0.25 * s, 0.24 * s, 0.5 * s, fill=0, stroke=1)
        _hatch(cv, ctx, p, "diag", Color(0.2, 0.2, 0.3), lw=0.7, spacing=sp)


def _marker(cv, x, y, text, col, r):
    cv.setFillColor(C["paper"])
    cv.setStrokeColor(col)
    cv.setLineWidth(2)
    cv.circle(x, y, r, fill=1, stroke=1)
    cv.setFillColor(col)
    cv.setFont(FONT_B, max(LABEL_MIN_PT, r * 1.0))
    cv.drawCentredString(x, y - r * 0.35, text)


# ------------------------------------------------------------ beginner guide (reference sheet)
GENERAL_GUIDE = [
    ("Reading the grid", "Each square is 5 feet. Count squares to measure movement and range. "
                         "A diagonal step also costs 5 ft (some tables use the variant where every second diagonal "
                         "costs 10 ft)."),
    ("Moving", "Your speed is how far you can move on your turn; most characters have 30 ft = 6 squares. "
               "Difficult terrain (small corner triangle) costs 10 ft per square."),
    ("Cover", "Half cover gives +2 to AC and Dexterity saves (trees, low walls, other creatures). "
              "Three-quarters cover gives +5 (carts, thick trunks). Total cover blocks direct targeting."),
    ("Light and vision", "Dim light (light hatching, layer 07) is lightly obscured: disadvantage on sight-based "
                         "Perception. Darkness (dense hatching) is heavily obscured unless you have darkvision."),
    ("Climbing and swimming", "Each foot climbed or swum costs 1 extra foot unless you have a climbing or "
                              "swimming speed."),
    ("Using this map", "A 25 mm base fills one square; a Large 50 mm base fills 2 x 2 squares. "
                       "Switch layers on and off in the PDF viewer's layer panel; DM layers are hidden by default."),
]


def guide_for(model):
    """General beginner guide, adjusted for maps with a rules overlay."""
    if not model.d.get("rules_overlay"):
        return list(GENERAL_GUIDE)
    kinds = model.d.get("difficult_note", "mud, reeds, shallows")
    return [(h, t.replace("Difficult terrain (small corner triangle) costs",
                          "Difficult terrain (%s; layer 21 marks the exact squares) costs" % kinds))
            for h, t in GENERAL_GUIDE]


# ------------------------------------------------------------ 18 / 19 DM
def layer_dm_secrets(cv, ctx):
    m = ctx.m
    s = ctx.s
    for sc in m.secrets:
        if sc.get("reveal"):               # squares the player view does not show (#47)
            chasm.draw_reveal(cv, ctx, sc)
        if sc.get("wire"):
            a, b = ctx.cc(sc["wire"][0]), ctx.cc(sc["wire"][1])
            cv.setStrokeColor(C["dm_red"])
            cv.setLineWidth(1.5)
            cv.setDash(6, 4)
            cv.line(*a, *b)
            cv.setDash()
        if sc.get("tunnel"):               # hidden passage: [x, y] centre line, drawn one square wide
            path = natural.O.curve_polygon(sc["tunnel"], 1.0)
            natural.fill_geom(cv, ctx, path, C["dm_red"], 0.16)
            natural.stroke_geom(cv, ctx, path, C["dm_red"], 1.8, dash=(7, 4))
        x, y = ctx.cc(sc["at"])
        _marker(cv, x, y, sc["id"], C["dm_red"], 0.24 * s)


def layer_dm_encounters(cv, ctx):
    m = ctx.m
    rost = roster()
    s = ctx.s
    for e in m.encounters:
        key = e["key"]
        d_mm = rost.get(key)
        if d_mm is None:
            raise ValueError("encounter key %r is not in the dnd-minis roster" % key)
        n = 3 if d_mm >= 75 else 2 if d_mm >= 50 else 1
        c, r = cell(e["at"])
        x, y = ctx.P(c + n / 2.0, r + n / 2.0)
        R = d_mm * PT_PER_MM / 2.0
        cv.setFillColor(Color(0.69, 0.19, 0.16, alpha=0.18))
        cv.setStrokeColor(C["dm_red"])
        cv.setLineWidth(1.6)
        cv.circle(x, y, R, fill=1, stroke=1)
        halo_text(cv, x, y - 4, key, size=LABEL_MIN_PT, align="center")
    for p in m.party:
        x, y = ctx.cc(p["at"])
        _marker(cv, x, y, p.get("id", "P"), C["party"], 25 * PT_PER_MM / 2)


# ------------------------------------------------------------ 20 print aids
def layer_print_aids(cv, ctx):
    sh = ctx.sheet
    cv.setStrokeColor(Color(0, 0, 0))
    cv.setLineWidth(0.5)
    L = 18
    for (x, y) in ((0, 0), (sh.W, 0), (0, sh.H), (sh.W, sh.H)):
        dx = 1 if x == 0 else -1
        dy = 1 if y == 0 else -1
        cv.line(x + dx * 9, y + dy * 27, x + dx * 9, y + dy * (27 + L))
        cv.line(x + dx * 27, y + dy * 9, x + dx * (27 + L), y + dy * 9)
    # Letter portrait tiles: 7.5 x 10 in step (0.5 in overlap on 8 x 10.5 in printable area)
    step_x, step_y, ov = 7.5 * 72, 10.0 * 72, 0.5 * 72
    x0, y0, x1, y1 = sh.play_rect
    cols = int(math.ceil((x1 - x0) / step_x))
    rows = int(math.ceil((y1 - y0) / step_y))
    cv.setDash(10, 6)
    cv.setStrokeColor(Color(0.3, 0.3, 0.6))
    for i in range(cols + 1):
        x = min(x0 + i * step_x, x1)
        cv.line(x, y0, x, y1)
    for j in range(rows + 1):
        y = max(y1 - j * step_y, y0)
        cv.line(x0, y, x1, y)
    cv.setDash()
    for i in range(cols):
        for j in range(rows):
            tx, ty = x0 + i * step_x, y1 - j * step_y
            halo_text(cv, tx + 10, ty - 22, "Tile R%dC%d" % (j + 1, i + 1), size=12, font=FONT_B,
                      color=Color(0.3, 0.3, 0.6))
            cv.setStrokeColor(Color(0.3, 0.3, 0.6))
            cv.rect(tx + ov - 4, ty - ov - 4, 8, 8, fill=0, stroke=1)   # overlap alignment mark


def layer_rules_edges(cv, ctx):
    cv.saveState()
    _clip_play(cv, ctx)
    natural.draw_rules_edges(cv, ctx)
    if ctx.m.d.get("rules_overlay"):
        wild.draw_rules_marks(cv, ctx)
    cv.restoreState()


def layer_tide(cv, ctx):
    cv.saveState()
    _clip_play(cv, ctx)
    coast.draw_tide(cv, ctx)
    cv.restoreState()


def layer_low_tide(cv, ctx):
    cv.saveState()
    _clip_play(cv, ctx)
    coast.draw_low_tide(cv, ctx)
    cv.restoreState()


FUNCS = {
    1: layer_terrain_color, 2: layer_terrain_lowink, 3: layer_details, 4: layer_footprints, 5: layer_roofs,
    6: layer_elevation, 7: layer_lighting, 8: layer_grid_squares, 9: layer_grid_hex_flat,
    10: layer_grid_hex_pointy, 11: layer_coordinates, 12: layer_cartouche, 13: layer_labels,
    14: layer_building_keys, 15: layer_scale, 18: layer_dm_secrets,
    19: layer_dm_encounters, 20: layer_print_aids, 21: layer_rules_edges, 22: layer_interiors,
    23: layer_tide, 24: layer_low_tide,
}
