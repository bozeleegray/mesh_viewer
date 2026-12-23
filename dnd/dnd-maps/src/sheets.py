"""Letter-size reference sheets that go with each map (#708).

The printable map carries only what is needed at the table (terrain, grid,
title, scale); the legend, lighting key, beginner guide and location tips go
on a player reference sheet, and the DM note text on a separate DM sheet, so
neither takes space on the plotted map.

    pdf/<key>_player_sheet.pdf   legend, lighting, how to play, map tips
    pdf/<key>_dm_sheet.pdf       secrets and traps, encounters, figures
"""
import os

from reportlab.lib.pagesizes import letter
from reportlab.pdfgen import canvas

from layers import Ctx, guide_for, legend_items
from maplib.grid import cell, cell_name, region
from maplib.palette import C
from reportlab.pdfbase.pdfmetrics import stringWidth

from maplib.text import FONT, FONT_B, wrap

W, H = letter                      # 612 x 792 pt (8.5 x 11 in), portrait
MARGIN = 0.5 * 72                  # inside the printable area of office printers
ICON = 36.0                        # legend icon scale (pt per "square")
BODY = 10.0
LEAD = BODY * 1.25


class _PageSheet:
    """Stand-in for maplib.grid.Sheet so the map's legend icons (which take a
    ctx) can be drawn on the Letter page: grid unit = ICON points."""

    def __init__(self):
        self.W, self.H = W, H
        self.cols, self.rows = W / ICON, H / ICON

    def P(self, gx, gy):
        return (gx * ICON, H - gy * ICON)

    @property
    def play_rect(self):
        return (0.0, 0.0, W, H)


class _IconCtx(Ctx):
    def __init__(self, model):
        Ctx.__init__(self, _PageSheet(), model)
        self.s = ICON


class Writer:
    """Top-to-bottom text flow with page breaks and a running header."""

    def __init__(self, path, title, subtitle, accent):
        self.cv = canvas.Canvas(path, pagesize=letter, invariant=1, pageCompression=1)
        self.cv.setTitle("%s - %s" % (title, subtitle))
        self.title, self.subtitle, self.accent = title, subtitle, accent
        self.x0, self.x1 = MARGIN, W - MARGIN
        self.page = 0
        self._new_page()

    def _new_page(self):
        if self.page:
            self.cv.showPage()
        self.page += 1
        cv = self.cv
        top = H - MARGIN
        cv.setFillColor(C["ink"])
        cv.setFont(FONT_B, 18 if self.page == 1 else 12)
        cv.drawString(self.x0, top - 18, self.title)
        cv.setFont(FONT, 11)
        cv.setFillColor(self.accent)
        cv.drawRightString(self.x1, top - 16, self.subtitle + ("" if self.page == 1 else " (cont.)"))
        cv.setStrokeColor(self.accent)
        cv.setLineWidth(1.4)
        cv.line(self.x0, top - 26, self.x1, top - 26)
        cv.setFillColor(C["ink"])
        cv.setFont(FONT, 8)
        cv.drawRightString(self.x1, MARGIN - 14, "Page %d" % self.page)
        self.y = top - 40

    def need(self, h):
        if self.y - h < MARGIN:
            self._new_page()

    def heading(self, text):
        self.need(14 + 2 * LEAD)
        self.y -= 14
        self.cv.setFillColor(self.accent)
        self.cv.setFont(FONT_B, 13)
        self.cv.drawString(self.x0, self.y, text)
        self.y -= 6

    def para(self, text, head=None, indent=0.0):
        """Paragraph; `head` is set in bold at the start of the first line."""
        x = self.x0 + indent
        width = self.x1 - x
        hw = 0.0
        if head:
            head = head.rstrip(".:") + ":"
            hw = stringWidth(head, FONT_B, BODY) + 4
        lines = wrap(text, width - hw, BODY)
        if hw and len(lines) > 1:     # rewrap the rest at full width
            words = str(text).split()
            first = lines[0]
            lines = [first] + wrap(" ".join(words[len(first.split()):]), width, BODY)
        self.need(LEAD * min(len(lines), 2))
        for i, ln in enumerate(lines):
            self.need(LEAD)
            self.y -= LEAD
            self.cv.setFillColor(C["ink"])
            if i == 0 and head:
                self.cv.setFont(FONT_B, BODY)
                self.cv.drawString(x, self.y, head)
            self.cv.setFont(FONT, BODY)
            self.cv.drawString(x + (hw if i == 0 else 0), self.y, ln)
        self.y -= BODY * 0.4

    def save(self):
        self.cv.showPage()
        self.cv.save()


def _where(spec):
    """'AE21-AL22' or 'AE21' -> readable square reference."""
    c0, r0, c1, r1 = region(spec)
    if (c0, r0) == (c1, r1):
        return "square %s" % cell_name(c0, r0)
    return "squares %s-%s" % (cell_name(c0, r0), cell_name(c1, r1))


def _legend(w, model):
    ctx = _IconCtx(model)
    items = legend_items(w.cv, ctx)
    col_w = (w.x1 - w.x0) / 2.0
    row_h = ICON * 0.8
    rows = (len(items) + 1) // 2
    w.heading("Legend")
    w.need(rows * row_h + 4)
    top = w.y - 4
    for i, (label, draw) in enumerate(items):
        col, row = divmod(i, rows)
        xc = w.x0 + col * col_w + 0.35 * ICON
        yc = top - (row + 0.5) * row_h
        w.cv.saveState()
        draw(xc, yc)
        w.cv.restoreState()
        w.cv.setFillColor(C["ink"])
        w.cv.setFont(FONT, BODY)
        lines = wrap(label, col_w - 0.9 * ICON - 6, BODY)
        y = yc + (len(lines) - 1) * LEAD / 2.0 - BODY * 0.35
        for ln in lines:
            w.cv.drawString(xc + 0.6 * ICON, y, ln)
            y -= LEAD
    w.y = top - rows * row_h - 4


def _lighting(w, model):
    L = model.d.get("lighting")
    if not L:
        return
    from layers import _hatch
    from reportlab.lib.colors import Color
    ctx = _IconCtx(model)
    w.heading("Lighting (map layer 07)")
    w.need(30)
    y = w.y - 24
    x = w.x0
    for label, sp in (("Dim light: lightly obscured", 0.25), ("Darkness: heavily obscured", 0.09)):
        p = w.cv.beginPath()
        p.rect(x, y, 30, 18)
        _hatch(w.cv, ctx, p, "diag", Color(0.2, 0.2, 0.3), lw=0.7, spacing=sp * 72 / ICON)
        w.cv.setStrokeColor(C["ink"])
        w.cv.setLineWidth(0.6)
        w.cv.rect(x, y, 30, 18, fill=0, stroke=1)
        w.cv.setFillColor(C["ink"])
        w.cv.setFont(FONT, BODY)
        w.cv.drawString(x + 38, y + 5, label)
        x += (w.x1 - w.x0) / 2.0
    w.y = y - 4
    if L.get("note"):
        w.para(L["note"])


def player_sheet(model, path):
    w = Writer(path, model.d["title"], "Player reference sheet", C["party"])
    _legend(w, model)
    _lighting(w, model)
    w.heading("How to play on this map")
    for head, text in guide_for(model):
        w.para(text, head=head)
    tips = model.callouts
    if tips:
        w.heading("Tips for this map")
        for co in tips:
            w.para(co["text"], head="Near %s" % _where(co["near"]))
    w.save()


def dm_sheet(model, path):
    w = Writer(path, model.d["title"], "DM sheet - keep hidden from players", C["dm_red"])
    w.para("Markers for everything below are on map layers 18 (secrets and traps) and 19 (encounters and "
           "start points); both are hidden and never printed by default.")
    if model.secrets:
        w.heading("Secrets and traps")
        for sc in model.secrets:
            w.para(sc["text"], head="%s (square %s)" % (sc["id"], sc["at"]))
    if model.encounters or model.d.get("encounter_text"):
        w.heading("Encounters")
        if model.d.get("encounter_text"):
            w.para(model.d["encounter_text"])
        counts, where = {}, {}
        for e in model.encounters:
            counts[e["key"]] = counts.get(e["key"], 0) + 1
            where.setdefault(e["key"], []).append(cell_name(*cell(e["at"])))
        if counts:
            w.para(", ".join("%s x%d" % (k, v) for k, v in counts.items()), head="Figures")
            for k in counts:
                w.para(", ".join(where[k]), head="%s start squares" % k, indent=12)
    if model.party:
        w.para(", ".join("%s %s" % (p.get("id", "P"), cell_name(*cell(p["at"]))) for p in model.party),
               head="Party start points")
    w.save()


def build(model, pdf_dir):
    """Write both sheets for `model`; return their paths."""
    out = []
    for suffix, fn in (("_player_sheet", player_sheet), ("_dm_sheet", dm_sheet)):
        path = os.path.join(pdf_dir, model.key + suffix + ".pdf")
        fn(model, path)
        out.append(path)
    return out
