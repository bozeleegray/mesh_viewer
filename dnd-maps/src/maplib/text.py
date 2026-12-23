"""Text with a white halo, and word wrapping."""
from reportlab.pdfbase.pdfmetrics import stringWidth

from .palette import C

FONT = "Helvetica"
FONT_B = "Helvetica-Bold"
HALO_PT = 1.5


def halo_text(cv, x, y, s, size=10, font=FONT, color=None, align="left", halo=HALO_PT, angle=0):
    """Dark text with a white halo (stroke under fill)."""
    color = color or C["ink"]
    cv.saveState()
    cv.translate(x, y)
    if angle:
        cv.rotate(angle)
    w = stringWidth(s, font, size)
    dx = {"left": 0, "center": -w / 2.0, "right": -w}[align]
    if halo:
        cv.saveState()
        t = cv.beginText(dx, 0)
        t.setFont(font, size)
        t.setTextRenderMode(1)
        cv.setStrokeColor(C["halo"])
        cv.setLineWidth(2 * halo)
        cv.setLineJoin(1)
        t.textLine(s)
        cv.drawText(t)
        cv.restoreState()
    t = cv.beginText(dx, 0)
    t.setFont(font, size)
    t.setTextRenderMode(0)
    cv.setFillColor(color)
    t.textLine(s)
    cv.drawText(t)
    cv.restoreState()
    return w


def wrap(s, width, size, font=FONT):
    """Greedy word wrap to `width` points. Explicit newlines are kept."""
    lines = []
    for para in str(s).split("\n"):
        words = para.split()
        cur = ""
        for w in words:
            trial = (cur + " " + w).strip()
            if stringWidth(trial, font, size) <= width or not cur:
                cur = trial
            else:
                lines.append(cur)
                cur = w
        lines.append(cur)
    return lines
