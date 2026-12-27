"""Infernal Citadel (#229): shared set kit.

  basalt_plate          ground plate paved with irregular basalt cells, with glowing cracks and sunken areas.
  pave, crack           the paving and the crack cutter on their own, for floors and wall walks.
  lava_pool             crusted lava in any outline (the crust plates of ud_deepworks.lava).
  columns               cluster of six-sided basalt columns with broken tops.
  lava_plate            ground plate of crust slabs over glowing cracks, for ground that burns.
  cells, flags          Voronoi cells of a rectangle; cutter for cracked floor slabs.
  basalt_face           columnar-basalt relief for a flat wall face; oct_faces puts it on an octagonal tower;
                        basalt_joints cuts the same joints into a face that must stay flush.
  corner_irons          riveted iron angles on the corners of a square tower.
  horn, hook, fang      curved, tapering horn through its points (optional growth rings); the same along a Bezier curve
                        that only leans towards them; short pointed tooth.
  horned_merlon, horned_parapet    battlements: a block that ends in two horns; a corbelled run of them.
  claw_buttress         buttress shaped like a talon hooked over the wall foot.
  fanged_arch           stepped pointed surround with fangs under the arch and tusks at the foot.
  horned_spire          octagonal spire with ridge ribs, two crowns of horns and a barbed tip.
  chain, ring_bolt, spike     ironwork that passes the FDM audit.
  flame, brazier        fire forms.
  mark                  four invented infernal marks, face-local relief.
  glyph                 eight invented letters (and their mirror images) for rows and panels.
  chained_figure        damned soul hung in chains, high relief.
  bone, skull, sinew    demon growths: knuckled bone, horned skull, knotted tendon.

Placement: solids for a wall face are built at the front (-Y side) in face-local coordinates (x along the face,
y = 0 the wall surface, relief towards -y, z up); `turn` places them on another side.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.ud_deepworks import hull
from village.ud_kit import ball
from village.vkit import D, U, box, rod


# ------------------------------------------------------------------ horns and teeth
def horn(pts, r0, r1, rings=0, seg=16, power=1.0):
    """Horn along a smooth curve through pts, tapering from r0 to r1; rings: growth rings on the lower part."""
    P = np.asarray(pts, float)
    n = 5 * (len(P) - 1) if config.QUALITY == "print" else 3 * (len(P) - 1)
    t = np.linspace(0, len(P) - 1, n + 1)
    Q = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    C = []
    for u in t:
        i = min(int(u), len(P) - 2)
        f = u - i
        a, b, c, d = Q[i], Q[i + 1], Q[i + 2], Q[i + 3]
        C.append(0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f ** 3))
    R = [r0 + (r1 - r0) * (k / n) ** power for k in range(n + 1)]
    b = [ball(*c, r, seg=seg) for c, r in zip(C, R)]
    out = [Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])]
    for k in range(rings):
        f = 0.12 + 0.62 * k / max(1, rings)
        i = min(n - 1, int(f * n))
        c, d, r = C[i], C[i + 1] - C[i], R[i]
        d = d / np.linalg.norm(d)
        w = fdm_pick(0.35, 0.55)
        ph, th = math.degrees(math.atan2(d[1], d[0])), math.degrees(math.acos(max(-1, min(1, d[2]))))
        m = U([Manifold.cylinder(w, r * 0.95, r + 0.32, seg), Manifold.cylinder(w, r + 0.32, r * 0.95, seg).translate((0, 0, w - 0.01))])
        out.append(m.rotate((0, th, ph)).translate(tuple(c)))
    return U(out)


# ------------------------------------------------------------------ bone and sinew
def bone(p, q, r=1.0):
    """Long bone from p to q with two knuckles at each end."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    d = (q - p) / np.linalg.norm(q - p)
    e = np.cross(d, (0.3, 0.9, 0.2))
    e = e / np.linalg.norm(e)
    r = max(r, fdm_pick(0.45, 0.6))
    return U([rod(p, q, r, 14)] + [ball(*(c + s * e * r * 0.75), r * 1.25, seg=14) for c in (p, q) for s in (-1, 1)])


def skull(x, y, z, s=2.4, ang=0.0, horns=True):
    """Horned skull resting on z, facing the front, about 2 s wide. Resin: grooves part the 1.24 s wide jaw into up to five equal
    teeth, as many as stay as wide as the minimum feature, and none below three."""
    m = [ball(0, 0.15 * s, 1.25 * s, s, (0.92, 1.05, 0.92), 24), hull([(q * s * 0.62, yy * s, zz * s) for q in (-1, 1) for yy, zz in ((-0.95, 0.85), (-0.95, 0.12), (0.2, 0.9), (0.1, 0.0))]),
         hull([(q * s * 0.8, yy * s, zz * s) for q in (-1, 1) for yy, zz in ((-0.82, 1.5), (-0.7, 1.75), (0.1, 1.6), (0.1, 1.0), (-0.75, 1.15))])]
    cut = [ball(q * s * 0.4, -s * 0.98, s * 1.18, s * 0.27, (1, 1.2, 0.9), 14) for q in (-1, 1)] + [hull([(a * s, yy * s, zz * s) for yy in (-1.5, -0.8) for a, zz in ((-0.14, 0.66), (0.14, 0.66), (0, 0.95))])]
    if not config.FDM:
        n = min(5, int(1.24 * s / (config.min_feature() + 0.24)))
        cut += [box(a - 0.12, a + 0.12, -1.2 * s, -0.85 * s, 0.05 * s, 0.42 * s)
                for a in (1.24 * s * (i / n - 0.5) for i in range(1, n))] if n > 2 else []
    m = D(U(m), cut)
    if horns:
        m = U([m] + [horn([(q * s * 0.7, 0, 1.7 * s), (q * s * 1.25, -0.1 * s, 2.0 * s), (q * s * 1.35, -0.15 * s, 2.6 * s), (q * s * 1.05, -0.1 * s, 3.2 * s)], s * 0.3, fdm_pick(0.35, 0.5), seg=12) for q in (-1, 1)])
    return m.rotate((0, 0, ang)).translate((x, y, z))
