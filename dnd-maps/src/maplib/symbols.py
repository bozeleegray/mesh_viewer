"""Vector symbol library. Every symbol is drawn at PDF point (x, y) with `s`
the size of one grid square in points. `rng` is a seeded random.Random;
`lowink=True` draws outlines and light hatching only."""
import math

from .palette import C


def _blob(cv, x, y, r, rng, n=11, jitter=0.12):
    """Closed wobbly circle path."""
    p = cv.beginPath()
    pts = []
    for i in range(n):
        a = 2 * math.pi * i / n
        rr = r * (1 + rng.uniform(-jitter, jitter))
        pts.append((x + rr * math.cos(a), y + rr * math.sin(a)))
    mids = [((pts[i][0] + pts[(i + 1) % n][0]) / 2, (pts[i][1] + pts[(i + 1) % n][1]) / 2) for i in range(n)]
    p.moveTo(*mids[-1])
    for i in range(n):
        p.curveTo(*_q2c(mids[i - 1], pts[i], mids[i]))
    p.close()
    return p


def _q2c(p0, c, p1):
    """Quadratic control point -> cubic curveTo args."""
    c1 = (p0[0] + 2.0 / 3 * (c[0] - p0[0]), p0[1] + 2.0 / 3 * (c[1] - p0[1]))
    c2 = (p1[0] + 2.0 / 3 * (c[0] - p1[0]), p1[1] + 2.0 / 3 * (c[1] - p1[1]))
    return (c1[0], c1[1], c2[0], c2[1], p1[0], p1[1])


def _fs(cv, fill, stroke, lw, lowink):
    if lowink:
        cv.setFillColor(C["paper"])
        cv.setStrokeColor(C["lowink_line"])
    else:
        cv.setFillColor(fill)
        cv.setStrokeColor(stroke)
    cv.setLineWidth(lw)


# ------------------------------------------------------------ vegetation
def tree_canopy(cv, x, y, s, rng, lowink=False, r=0.62):
    R = r * s
    _fs(cv, C["canopy"], C["canopy_dark"], 1.2, lowink)
    cv.drawPath(_blob(cv, x, y, R, rng, 13, 0.10), fill=1, stroke=1)
    if not lowink:
        cv.setFillColor(C["canopy_light"])
        for _ in range(5):
            a = rng.uniform(0, 2 * math.pi)
            d = rng.uniform(0.15, 0.55) * R
            cv.drawPath(_blob(cv, x + d * math.cos(a) - 0.08 * R, y + d * math.sin(a) + 0.08 * R,
                              rng.uniform(0.18, 0.28) * R, rng, 7, 0.15), fill=1, stroke=0)
    else:
        cv.setStrokeColor(C["lowink_hatch"])
        cv.setLineWidth(0.6)
        for k in range(3):
            rr = R * (0.35 + 0.2 * k)
            cv.arc(x - rr, y - rr, x + rr, y + rr, rng.uniform(20, 80), 110)
    # trunk dot
    cv.setFillColor(C["trunk"] if not lowink else C["lowink_line"])
    cv.circle(x, y, 0.07 * s, fill=1, stroke=0)


def conifer(cv, x, y, s, rng, lowink=False, r=0.55):
    R = r * s
    _fs(cv, C["canopy_dark"], C["canopy_dark"], 1.0, lowink)
    p = cv.beginPath()
    n = 16
    for i in range(n):
        a = 2 * math.pi * i / n
        rr = R if i % 2 == 0 else R * 0.72
        (p.moveTo if i == 0 else p.lineTo)(x + rr * math.cos(a), y + rr * math.sin(a))
    p.close()
    cv.drawPath(p, fill=1, stroke=1)
    cv.setStrokeColor(C["canopy"] if not lowink else C["lowink_hatch"])
    cv.setLineWidth(0.8)
    for i in range(8):
        a = 2 * math.pi * i / 8
        cv.line(x, y, x + 0.7 * R * math.cos(a), y + 0.7 * R * math.sin(a))


def bush(cv, x, y, s, rng, lowink=False, r=0.28):
    R = r * s
    _fs(cv, C["undergrowth"], C["canopy_dark"], 0.8, lowink)
    for _ in range(3):
        cv.drawPath(_blob(cv, x + rng.uniform(-0.4, 0.4) * R, y + rng.uniform(-0.4, 0.4) * R,
                          R * rng.uniform(0.6, 0.9), rng, 8, 0.18), fill=1, stroke=1)


def tuft(cv, x, y, s, rng, lowink=False):
    cv.setStrokeColor(C["grass_dark"] if not lowink else C["lowink_hatch"])
    cv.setLineWidth(0.7)
    for k in (-1, 0, 1):
        cv.line(x + k * 0.03 * s, y, x + k * 0.07 * s, y + 0.09 * s)


def reeds(cv, x, y, s, rng, lowink=False):
    cv.setStrokeColor(C["canopy_dark"] if not lowink else C["lowink_line"])
    cv.setLineWidth(0.8)
    for _ in range(5):
        dx = rng.uniform(-0.12, 0.12) * s
        cv.line(x + dx, y - 0.08 * s, x + dx * 1.4, y + 0.14 * s)


def mushroom(cv, x, y, s, rng, lowink=False, r=0.18):
    R = r * s
    _fs(cv, C["fungus_glow"], C["ink_soft"], 0.8, lowink)
    cv.circle(x, y, R, fill=1, stroke=1)
    cv.setFillColor(C["paper"])
    for _ in range(3):
        cv.circle(x + rng.uniform(-0.5, 0.5) * R, y + rng.uniform(-0.5, 0.5) * R, 0.12 * R, fill=1, stroke=0)


# ------------------------------------------------------------ rock
def boulder(cv, x, y, s, rng, lowink=False, r=0.38):
    R = r * s
    _fs(cv, C["stone"], C["stone_dark"], 1.0, lowink)
    p = cv.beginPath()
    n = 7
    for i in range(n):
        a = 2 * math.pi * i / n + rng.uniform(-0.2, 0.2)
        rr = R * rng.uniform(0.8, 1.05)
        (p.moveTo if i == 0 else p.lineTo)(x + rr * math.cos(a), y + rr * math.sin(a))
    p.close()
    cv.drawPath(p, fill=1, stroke=1)
    cv.setStrokeColor(C["stone_dark"] if not lowink else C["lowink_hatch"])
    cv.setLineWidth(0.6)
    cv.line(x - 0.3 * R, y + 0.1 * R, x + 0.2 * R, y + 0.4 * R)


def rock(cv, x, y, s, rng, lowink=False):
    boulder(cv, x, y, s, rng, lowink, r=rng.uniform(0.08, 0.14))


def rubble(cv, x, y, s, rng, lowink=False):
    for _ in range(6):
        rock(cv, x + rng.uniform(-0.35, 0.35) * s, y + rng.uniform(-0.35, 0.35) * s, s * 0.7, rng, lowink)


def cliff_hatch(cv, pts, s, downhill, lowink=False, spacing=0.18, length=0.45):
    """Hachures along a polyline `pts` (PDF points), ticks pointing to the
    downhill side (+1 = right of travel direction, -1 = left)."""
    cv.setStrokeColor(C["bank_line"] if not lowink else C["lowink_line"])
    cv.setLineWidth(0.9)
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        L = math.hypot(x1 - x0, y1 - y0)
        if L == 0:
            continue
        ux, uy = (x1 - x0) / L, (y1 - y0) / L
        nx, ny = uy * downhill, -ux * downhill
        n = max(1, int(L / (spacing * s)))
        for i in range(n):
            t = (i + 0.5) / n
            px, py = x0 + ux * L * t, y0 + uy * L * t
            ll = length * s * (0.75 + 0.25 * ((i * 7) % 3) / 2)
            cv.line(px, py, px + nx * ll, py + ny * ll)


def stalagmite(cv, x, y, s, rng, lowink=False, r=0.22):
    R = r * s
    _fs(cv, C["stone"], C["stone_dark"], 0.8, lowink)
    cv.circle(x, y, R, fill=1, stroke=1)
    cv.circle(x, y, R * 0.55, fill=0, stroke=1)
    cv.circle(x, y, R * 0.2, fill=1, stroke=1)


def crystal_cluster(cv, x, y, s, rng, lowink=False):
    _fs(cv, C["fungus_glow"], C["ink_soft"], 0.8, lowink)
    for _ in range(4):
        a = rng.uniform(0, 2 * math.pi)
        L = rng.uniform(0.15, 0.3) * s
        w = 0.05 * s
        ca, sa = math.cos(a), math.sin(a)
        p = cv.beginPath()
        p.moveTo(x - sa * w, y + ca * w)
        p.lineTo(x + ca * L, y + sa * L)
        p.lineTo(x + sa * w, y - ca * w)
        p.close()
        cv.drawPath(p, fill=1, stroke=1)


# ------------------------------------------------------------ built
def door(cv, x, y, s, horizontal=True, lowink=False):
    """Door on a wall line through (x, y): a small filled rectangle."""
    w, h = (0.5 * s, 0.14 * s) if horizontal else (0.14 * s, 0.5 * s)
    _fs(cv, C["wood"], C["ink"], 0.8, lowink)
    cv.rect(x - w / 2, y - h / 2, w, h, fill=1, stroke=1)


def secret_door(cv, x, y, s, horizontal=True, lowink=False):
    door(cv, x, y, s, horizontal, lowink=True)
    cv.setFillColor(C["dm_red"])
    cv.setFont("Helvetica-Bold", 0.18 * s)
    cv.drawCentredString(x, y - 0.06 * s, "S")


def stairs(cv, x, y, s, lowink=False, w=0.8, h=0.8):
    _fs(cv, C["stone"], C["ink"], 0.8, lowink)
    cv.rect(x - w * s / 2, y - h * s / 2, w * s, h * s, fill=1, stroke=1)
    for i in range(1, 5):
        yy = y - h * s / 2 + i * h * s / 5
        cv.line(x - w * s / 2, yy, x + w * s / 2, yy)


def ladder(cv, x, y, s, lowink=False):
    cv.setStrokeColor(C["wood_dark"] if not lowink else C["lowink_line"])
    cv.setLineWidth(1.2)
    cv.line(x - 0.15 * s, y - 0.4 * s, x - 0.15 * s, y + 0.4 * s)
    cv.line(x + 0.15 * s, y - 0.4 * s, x + 0.15 * s, y + 0.4 * s)
    for i in range(5):
        yy = y - 0.32 * s + i * 0.16 * s
        cv.line(x - 0.15 * s, yy, x + 0.15 * s, yy)


def portcullis(cv, x, y, s, lowink=False):
    cv.setStrokeColor(C["ink"] if not lowink else C["lowink_line"])
    cv.setLineWidth(1.0)
    for i in range(5):
        xx = x - 0.4 * s + i * 0.2 * s
        cv.line(xx, y - 0.08 * s, xx, y + 0.08 * s)
    cv.line(x - 0.45 * s, y, x + 0.45 * s, y)


def planks(cv, x0, y0, x1, y1, s, rng, lowink=False, across="y"):
    """Plank deck filling the PDF rectangle; planks run across `across`."""
    _fs(cv, C["wood"], C["wood_dark"], 0.9, lowink)
    cv.rect(x0, y0, x1 - x0, y1 - y0, fill=1, stroke=1)
    cv.setLineWidth(0.6)
    if across == "y":
        n = max(2, int((x1 - x0) / (0.2 * s)))
        for i in range(1, n):
            xx = x0 + (x1 - x0) * i / n
            cv.line(xx, y0, xx, y1)
    else:
        n = max(2, int((y1 - y0) / (0.2 * s)))
        for i in range(1, n):
            yy = y0 + (y1 - y0) * i / n
            cv.line(x0, yy, x1, yy)


def log(cv, x0, y0, x1, y1, s, rng, lowink=False, width=0.5):
    """A fallen log from (x0, y0) to (x1, y1) in PDF points."""
    L = math.hypot(x1 - x0, y1 - y0)
    a = math.degrees(math.atan2(y1 - y0, x1 - x0))
    w = width * s
    cv.saveState()
    cv.translate(x0, y0)
    cv.rotate(a)
    _fs(cv, C["wood"], C["wood_dark"], 1.0, lowink)
    cv.roundRect(0, -w / 2, L, w, w / 2.5, fill=1, stroke=1)
    cv.setLineWidth(0.6)
    for i in range(int(L / (0.35 * s))):
        xx = (i + 0.5) * 0.35 * s + rng.uniform(-3, 3)
        cv.line(xx, -w * 0.3, xx + 0.2 * s, -w * 0.05)
        cv.line(xx + 0.1 * s, w * 0.05, xx + 0.3 * s, w * 0.3)
    # root plate / end grain
    _fs(cv, C["wood_dark"], C["wood_dark"], 0.8, lowink)
    cv.circle(L - w * 0.15, 0, w * 0.55, fill=1, stroke=1)
    cv.setStrokeColor(C["wood"] if not lowink else C["lowink_hatch"])
    cv.circle(L - w * 0.15, 0, w * 0.3, fill=0, stroke=1)
    cv.restoreState()


def campfire(cv, x, y, s, rng, lowink=False):
    for i in range(8):
        a = 2 * math.pi * i / 8
        rock(cv, x + 0.28 * s * math.cos(a), y + 0.28 * s * math.sin(a), s * 0.9, rng, lowink)
    _fs(cv, C["lava"], C["wood_dark"], 0.8, lowink)
    cv.circle(x, y, 0.16 * s, fill=1, stroke=1)


def tent(cv, x, y, s, lowink=False, w=1.6, h=1.2):
    _fs(cv, C["sand"], C["wood_dark"], 1.0, lowink)
    cv.rect(x - w * s / 2, y - h * s / 2, w * s, h * s, fill=1, stroke=1)
    cv.line(x - w * s / 2, y, x + w * s / 2, y)


def crate(cv, x, y, s, lowink=False, r=0.38):
    R = r * s
    _fs(cv, C["wood"], C["wood_dark"], 1.0, lowink)
    cv.rect(x - R, y - R, 2 * R, 2 * R, fill=1, stroke=1)
    cv.line(x - R, y - R, x + R, y + R)
    cv.line(x - R, y + R, x + R, y - R)


def barrel(cv, x, y, s, lowink=False, r=0.2):
    R = r * s
    _fs(cv, C["wood"], C["wood_dark"], 1.0, lowink)
    cv.circle(x, y, R, fill=1, stroke=1)
    cv.circle(x, y, R * 0.7, fill=0, stroke=1)


def cart(cv, x, y, s, rng, lowink=False, angle=0.0):
    """Abandoned hand cart filling about one square."""
    cv.saveState()
    cv.translate(x, y)
    cv.rotate(angle)
    _fs(cv, C["wood"], C["wood_dark"], 1.0, lowink)
    cv.rect(-0.32 * s, -0.22 * s, 0.64 * s, 0.44 * s, fill=1, stroke=1)
    cv.setLineWidth(0.6)
    for k in (-0.11, 0.0, 0.11):
        cv.line(-0.32 * s, k * s, 0.32 * s, k * s)
    _fs(cv, C["wood_dark"], C["ink"], 0.9, lowink)
    for sy in (-1, 1):
        cv.rect(-0.12 * s, sy * 0.27 * s - 0.05 * s, 0.24 * s, 0.1 * s, fill=1, stroke=1)
    cv.setLineWidth(1.4)
    cv.line(0.32 * s, -0.12 * s, 0.48 * s, -0.12 * s)
    cv.line(0.32 * s, 0.12 * s, 0.48 * s, 0.12 * s)
    cv.restoreState()


def stone(cv, x, y, s, rng, lowink=False, r=0.13):
    boulder(cv, x, y, s, rng, lowink, r=r)


def difficult_mark(cv, x, y, s, lowink=False):
    """Small triangle in a square's corner: difficult terrain."""
    d = 0.13 * s
    cv.setFillColor(C["ink_soft"] if not lowink else C["lowink_line"])
    p = cv.beginPath()
    p.moveTo(x, y)
    p.lineTo(x + d, y)
    p.lineTo(x, y - d)
    p.close()
    cv.drawPath(p, fill=1, stroke=0)
