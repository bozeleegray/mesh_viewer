"""Non-humanoid monsters and special undead. All models face -Y with feet at z=0."""
import math

import numpy as np

import quality as QL
from humanoid import head_assembly, humanoid, item_part
from minilib import (D, U, box, boxc, cap, chain, cyl, ell, extrude, extrude_xz, hull, rod, sph, sym)


# FDM (1.0 mm minimum wall): these creatures are CSG, so humanoid's FDM_GROW does not reach them.
# Thin radii and sheets are raised here instead; the margin covers the FIT_TO_BASE shrink.
def _r(r, fdm_min=0.62):
    """Radius of a thin round part (a radius or a list of them)."""
    if isinstance(r, (list, tuple)):
        return [_r(x, fdm_min) for x in r]
    return max(r, fdm_min) if QL.Q["fdm"] else r


def _t(t, fdm_min=1.25):
    """Thickness of a flat part (ears, wing membranes)."""
    return max(t, fdm_min) if QL.Q["fdm"] else t


# ------------------------------------------------------------------ canines / rodents
def wolf(scale=1.0, snarl=True):
    p = []
    p.append(hull(ell((0, -3.8, 8.6), (3.0, 3.4, 3.3)), ell((0, 3.8, 8.6), (2.6, 3.2, 2.8))))
    p.append(ell((0, -4.6, 10.2), (3.2, 2.6, 3.0)))  # ruff
    p.append(cap((0, -5.0, 10.0), (0, -7.6, 12.0), 2.3, 2.0))
    p.append(ell((0, -8.6, 12.4), (2.25, 2.6, 2.05)))
    p.append(hull(ell((0, -9.8, 12.0), (1.45, 1.2, 1.15)), ell((0, -12.6, 11.3), (0.9, 0.9, 0.75))))
    p.append(ell((0, -11.3, 10.7), (1.0, 1.6, 0.5)))  # lower jaw
    p.append(sph((0, -13.35, 11.55), 0.5, 12))  # nose
    for s in (-1, 1):
        p.append(hull(ell((s * 1.25, -8.0, 14.0), (0.75, 0.45, 0.6)), sph((s * 1.5, -7.6, 16.3), 0.2, 8)))
        # front leg
        p.append(chain([(s * 1.7, -4.6, 7.4), (s * 1.8, -5.0, 3.8), (s * 1.8, -5.4, 0.8)], [1.25, 0.9, 0.8]))
        p.append(ell((s * 1.8, -6.0, 0.6), (0.9, 1.3, 0.6)))
        # hind leg
        p.append(chain([(s * 1.8, 3.8, 8.2), (s * 2.0, 5.6, 4.6), (s * 1.9, 4.6, 0.8)], [1.6, 0.95, 0.8]))
        p.append(ell((s * 1.9, 4.0, 0.6), (0.9, 1.3, 0.6)))
    p.append(chain([(0, 6.2, 9.4), (0, 8.6, 7.6), (0, 10.2, 4.2), (0.8, 10.4, 1.4)], [1.3, 1.5, 1.2, 0.7]))
    m = U(p)
    m = D(m, [sph((s * 0.95, -10.0, 13.3), 0.35, 10) for s in (-1, 1)])
    return m.scale((scale, scale, scale))


def rat(scale=1.0):
    p = []
    p.append(hull(ell((0, -2.6, 4.4), (2.3, 2.8, 2.4)), ell((0, 3.0, 4.8), (2.9, 3.6, 3.1))))
    p.append(hull(ell((0, -4.4, 5.6), (1.8, 1.9, 1.7)), ell((0, -8.2, 4.8), (0.55, 0.7, 0.55))))
    p.append(sph((0, -8.7, 4.9), 0.4, 10))
    for s in (-1, 1):
        p.append(cyl((0, 0, 0), 1.25, _t(0.45), 20).rotate((70, 0, s * -15)).translate((s * 1.5, -3.7, 7.2)))
        p.append(chain([(s * 1.5, -2.8, 3.4), (s * 1.8, -3.6, 1.6), (s * 1.8, -4.2, 0.4)], _r([0.75, 0.5, 0.45])))
        p.append(chain([(s * 2.0, 3.4, 3.6), (s * 2.3, 4.2, 1.5), (s * 2.2, 2.8, 0.4)], _r([1.2, 0.7, 0.5])))
    p.append(chain([(0, 6.0, 3.8), (0.6, 8.2, 1.4), (2.6, 9.6, 0.6), (5.4, 9.0, 0.6), (7.6, 6.6, 0.6),
                    (8.6, 3.6, 0.6)], _r([0.85, 0.7, 0.6, 0.5, 0.42, 0.35])))
    if not QL.Q["fdm"]:  # 0.2 mm whiskers cannot be printed on FDM at any thickness that still reads as whiskers
        p += [cap((s * 0.4, -8.4, 4.8), (s * 2.6, -8.8, 4.9), 0.12, 0.08, 6) for s in (-1, 1)]
    m = D(U(p), [sph((s * 1.0, -5.9, 6.0), 0.32, 10) for s in (-1, 1)])
    return m.scale((scale, scale, scale))


def boar(scale=1.0):
    p = [hull(ell((0, -3.0, 7.6), (3.6, 3.8, 3.8)), ell((0, 4.0, 7.0), (3.0, 3.4, 3.1)))]
    p.append(hull(ell((0, -6.2, 8.0), (2.5, 2.2, 2.4)), ell((0, -10.0, 6.8), (1.3, 1.0, 1.2))))
    p.append(cyl((0, -10.9, 6.8), 1.35, 0.6, 20).rotate((90, 0, 0)).translate((0, 0, 0)) if False else
             cyl((0, 0, 0), 1.35, 0.6, 20).rotate((90, 0, 0)).translate((0, -10.4, 6.8)))
    p.append(chain([(0, -6.8, 10.6), (0, -2.0, 11.6), (0, 3.0, 10.4)], [0.7, 0.9, 0.6]))  # mane ridge
    for s in (-1, 1):
        p.append(chain([(s * 1.1, -9.6, 6.1), (s * 1.9, -9.9, 7.4), (s * 1.8, -9.4, 8.6)], [0.42, 0.33, 0.12]))
        p.append(hull(ell((s * 1.7, -5.6, 10.0), (0.7, 0.4, 0.6)), sph((s * 2.4, -5.0, 11.8), 0.2, 8)))
        p.append(chain([(s * 2.0, -3.6, 5.0), (s * 2.0, -4.0, 0.6)], [1.1, 0.8]))
        p.append(chain([(s * 2.0, 4.0, 5.0), (s * 2.0, 4.4, 0.6)], [1.2, 0.8]))
    p.append(chain([(0, 7.1, 8.0), (0.5, 8.0, 6.0)], [0.4, 0.25]))
    m = D(U(p), [sph((s * 1.35, -7.6, 8.7), 0.33, 10) for s in (-1, 1)])
    return m.scale((scale, scale, scale))


# ------------------------------------------------------------------ spider
def giant_spider():
    p = [ell((0, -4.0, 7.0), (4.2, 4.8, 3.4)), ell((0, 7.0, 10.0), (7.0, 8.0, 6.4))]
    p.append(cap((0, -1.0, 7.4), (0, 2.0, 8.6), 2.4))
    p.append(ell((0, -8.2, 7.4), (2.6, 1.8, 2.0)))  # head
    for s in (-1, 1):
        p.append(chain([(s * 0.9, -9.4, 6.8), (s * 1.1, -10.4, 4.6), (s * 0.5, -10.0, 3.4)], [0.75, 0.55, 0.2]))
        p += [sph((s * x, -9.3, z), r, 10) for x, z, r in [(0.7, 8.6, 0.55), (1.6, 8.3, 0.4), (0.5, 9.4, 0.35)]]
        for i, (ang, reach) in enumerate([(-50, 19.0), (-18, 20.0), (14, 20.0), (45, 19.0)]):
            a = math.radians(ang)
            hip = np.array([s * 3.2, -5.5 + i * 1.8, 7.4])
            dirv = np.array([s * math.cos(a), math.sin(a), 0])
            knee = hip + dirv * reach * 0.42 + np.array([0, 0, 8.5])
            ankle = hip + dirv * reach * 0.82 + np.array([0, 0, 2.5])
            foot = hip + dirv * reach + np.array([0, 0, -6.8])
            p.append(chain([hip, knee, ankle, foot], [1.15, 0.95, 0.7, 0.5]))
    # abdomen markings (raised hourglass bands)
    p.append(ell((0, 7.0, 16.0), (2.0, 4.5, 0.8)))
    return U(p)


# ------------------------------------------------------------------ bat (on flight stand)
def giant_bat():
    body = [ell((0, 0, 0), (2.4, 2.2, 3.0)), ell((0, -0.4, 3.4), (1.9, 1.8, 1.7))]
    body.append(hull(ell((0, -1.6, 3.1), (0.9, 0.8, 0.7)), sph((0, -2.6, 2.9), 0.4, 10)))
    for s in (-1, 1):
        # FIT_TO_BASE shrinks the bat to ~80 %, so its FDM minimums are raised by 1/0.8.
        body.append(hull(ell((s * 1.0, -0.2, 4.8), (0.7, _r(0.4, 0.75), 0.6)), sph((s * 1.8, 0.0, 7.8), _r(0.2, 0.75), 8)))
        wing = [(1.2, 2.2), (5.0, 4.6), (9.6, 5.8), (14.0, 3.2), (12.2, 0.6), (13.0, -2.6), (9.4, -1.6),
                (8.4, -4.2), (5.6, -1.9), (3.6, -3.4), (1.6, -1.6)]
        w = extrude_xz([(s * x, z) for x, z in wing], _t(0.9, 1.5)).rotate((-12, 0, s * 12)).translate((0, 0.6, 0))
        body.append(w)
        body.append(chain([(s * 1.4, 0.6, 2.0), (s * 5.0, 1.2, 4.6), (s * 9.6, 2.4, 5.8), (s * 14.0, 3.6, 3.0)],
                          _r([0.7, 0.55, 0.45, 0.3], 0.75)))
        body.append(cap((s * 1.0, 0.4, -2.6), (s * 1.0, 0.6, -4.0), *_r([0.5, 0.35], 0.75)))
    m = D(U(body), [sph((s * 0.85, -1.85, 4.1), 0.3, 10) for s in (-1, 1)])
    m = m.translate((0, 0, 20.0))
    stand = rod((0, 0.9, 0), (0, 0.9, 18.5), 1.3, 16) + cyl((0, 0.9, 0), 3.0, 1.0, 24, r2=1.3)
    return m + stand


# ------------------------------------------------------------------ ooze
def ooze(seed=3):
    rng = np.random.default_rng(seed)
    blobs = [ell((0, 0, 2.6), (9.5, 9.0, 4.0)), ell((0.8, -0.6, 6.0), (6.4, 6.0, 4.4)), ell((0, 0, 9.4), (3.6, 3.4, 3.4))]
    for _ in range(9):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(4, 9)
        blobs.append(sph((r * math.cos(a), r * math.sin(a), rng.uniform(1.0, 3.6)), rng.uniform(1.6, 3.2)))
    blobs.append(chain([(4.0, -3.0, 6.0), (7.0, -5.5, 10.0), (8.0, -6.2, 13.0)], [2.2, 1.4, 1.0]))
    blobs.append(chain([(-4.0, -2.0, 6.0), (-7.4, -4.0, 8.0)], [2.0, 1.2]))
    # skull and bones half-sunk in the slime
    sk = head_assembly({"_ears": None, "hair": None}, "skull").scale((0.9, 0.9, 0.9)).rotate((15, 0, 25))
    blobs.append(sk.translate((-3.0, -6.4, 5.4)))
    blobs.append(rod((2.0, -8.0, 2.0), (6.5, -6.0, 3.2), 0.6) + sph((2.0, -8.0, 2.0), 0.9) + sph((6.5, -6.0, 3.2), 0.9))
    return D(U(blobs), [sph((x, y, z), 0.9) for x, y, z in [(1.5, -5.6, 8.4), (-1.0, -3.0, 11.6), (3.2, 5.0, 6.4)]])


# ------------------------------------------------------------------ skeleton
def skeleton(weapon="sword", shield=True):
    p = []
    bone = 0.85
    for s in (-1, 1):
        hip, knee, ank = (s * 1.6, 0.0, 12.6), (s * 1.8, -0.4, 6.6), (s * 1.9, 0.0, 1.4)
        p += [cap(hip, knee, bone), cap(knee, ank, bone * 0.9), sph(knee, 1.2), sph(hip, 1.15)]
        p.append(hull(ell((s * 1.9, -0.7, 0.8), (1.0, 1.9, 0.75)), sph(ank, 0.9)))
    pelvis = D(ell((0, 0, 13.4), (2.9, 1.8, 1.5)), [ell((0, -1.6, 13.0), (1.5, 1.2, 1.3))])
    p.append(pelvis)
    p.append(chain([(0, 0.7, 13.6), (0, 1.0, 17.0), (0, 0.6, 21.5), (0, 0.3, 24.0)], 0.75))
    for k, z in enumerate([16.0, 17.6, 19.2, 20.6]):
        w = 3.1 + 0.25 * k
        # rib: round-section bar around the chest, open at the sternum
        pts = [(w * math.sin(t), 0.05 - 2.0 * math.cos(t), z - 0.35 * math.cos(t)) for t in np.linspace(0.3, 2 * math.pi - 0.3, 14)]
        p.append(chain(pts, _r(0.42, 0.56)))
    p.append(cap((-0.0, -1.7, 16.4), (0, -1.8, 20.6), 0.75))  # sternum
    p.append(cap((-3.9, 0.3, 21.6), (3.9, 0.3, 21.6), 0.65))  # clavicles
    rh = np.array([-4.6, -4.2, 15.0])
    lh = np.array([4.6, -3.6, 13.6])
    for s, h in ((-1, rh), (1, lh)):
        sh = np.array([s * 4.0, 0.3, 21.4])
        e = np.array([s * 5.4, 1.6, 17.0])
        p += [cap(sh, e, bone * 0.9), cap(e, h, bone * 0.8), sph(e, 1.0), sph(sh, 1.2), sph(h, 0.95)]
    if weapon:
        p.append(item_part(weapon, rh, -1, (0, -0.4, 1)))
    if shield:
        p.append(item_part("shield", lh, 1))
    sk = head_assembly({"_ears": None, "hair": None}, "skull").scale((1.1, 1.1, 1.1))
    p.append(sk.translate((0, -0.2, 26.4)))
    return U(p)


def skeleton_archer():
    m = skeleton(weapon=None, shield=False)
    return m + item_part("bow", np.array([4.6, -3.6, 13.6]), 1) + rod((-2.0, 2.3, 12.0), (1.6, 2.6, 23.0), 0.9)


# ------------------------------------------------------------------ ghost
def ghost():
    p = []
    p.append(revolve_tail())
    p.append(hull(ell((0, 0, 14.0), (3.2, 2.3, 2.2)), ell((0, 0.1, 20.0), (3.9, 2.5, 2.4))))
    for s in (-1, 1):
        sh = np.array([s * 3.8, 0.2, 21.0])
        h = np.array([s * 3.6, -8.2, 19.8])
        e = np.array([s * 5.0, -3.6, 19.6])
        p += [cap(sh, e, 1.4, 1.3), cap(e, h, 1.3, 1.5), sph(h, 0.9)]
        p += [cap(h, h + np.array([s * dx, -1.8, -0.6]), 0.35, 0.12) for dx in (-0.7, 0, 0.7)]
        p.append(hull(sph(e + np.array([0, 0.4, -0.6]), 1.2), sph(e + np.array([s * 0.6, 1.4, -5.0]), 0.3, 8)))
    head = head_assembly({"_ears": None, "hair": None, "hat": "hood"}, "skull").scale((1.15, 1.15, 1.15))
    p.append(head.translate((0, -0.4, 26.0)))
    return U(p)


def revolve_tail():
    """Tapered wispy lower body, rising from a twisting point on the base."""
    rings = []
    for k, t in enumerate(np.linspace(0, 1, 7)):
        z = 1.0 + t * 13.0
        r = 0.9 + t * 3.2
        x = 1.6 * math.sin(t * 4.0)
        y = 1.2 * math.cos(t * 3.0) + 0.8
        rings.append(ell((x, y, z), (r, r * 0.8, 1.2)))
    parts = [hull(rings[i], rings[i + 1]) for i in range(len(rings) - 1)]
    parts += [chain([(0, 1.2, 8.0), (3.4, 3.4, 5.0), (5.0, 5.4, 1.0)], [1.0, 0.6, 0.3]),
              chain([(-0.6, 1.6, 9.0), (-3.8, 3.8, 6.0), (-5.0, 3.0, 2.4)], [1.0, 0.6, 0.3])]
    return U(parts)


# ------------------------------------------------------------------ owlbear (large)
def owlbear():
    p = []
    p.append(hull(ell((0, 0.6, 14.0), (8.0, 6.6, 8.0)), ell((0, 0.2, 25.0), (8.4, 6.2, 6.4))))
    p.append(ell((0, -3.2, 18.0), (6.0, 4.0, 7.0)))  # chest feathers
    for s in (-1, 1):
        p.append(chain([(s * 5.0, 0.6, 8.0), (s * 5.6, -0.6, 3.6), (s * 5.4, -1.2, 1.2)], [3.4, 2.8, 2.4]))
        p.append(ell((s * 5.4, -2.6, 1.0), (2.6, 3.4, 1.4)))
        p += [cap((s * (5.4 + dx), -5.0, 1.0), (s * (5.4 + dx), -6.8, 0.4), 0.55, 0.2) for dx in (-1.2, 0, 1.2)]
        sh = np.array([s * 8.0, 0.0, 25.0])
        e = np.array([s * 11.2, -2.0, 18.0])
        h = np.array([s * 9.0, -9.0, 20.0])
        p += [cap(sh, e, 3.2, 2.6), cap(e, h, 2.6, 2.2), sph(h, 2.4)]
        p += [cap(h + np.array([0, -1.0, 0]), h + np.array([s * dx, -4.2, -1.4]), 0.65, 0.2) for dx in (-1.4, 0, 1.4)]
    hd = [ell((0, 0, 0), (6.4, 5.4, 5.6)), ell((0, -2.4, 0.4), (5.6, 3.0, 4.6))]  # head + facial disc
    hd.append(hull(ell((0, -4.6, 0.4), (1.5, 1.0, 1.6)), sph((0, -7.2, -1.4), 0.4, 10), ell((0, -5.0, -1.6), (1.1, 1.0, 0.8))))
    for s in (-1, 1):
        hd.append(hull(ell((s * 3.8, -0.6, 4.0), (1.4, 1.0, 1.2)), sph((s * 5.4, -0.2, 8.0), 0.35, 10)))
    head = D(U(hd), [sph((s * 2.4, -5.0, 1.8), 1.0) for s in (-1, 1)])
    head = U([head] + [sph((s * 2.4, -4.3, 1.8), 0.8, 12) for s in (-1, 1)])
    p.append(head.translate((0, -0.8, 33.0)))
    p += [ell((x, 5.6, z), (2.6, 1.4, 3.0)) for x, z in [(-3.0, 22.0), (3.0, 22.0), (0, 16.0), (-4.0, 12.0), (4.0, 12.0)]]
    return U(p)


# ------------------------------------------------------------------ young dragon (large)
def young_dragon():
    p = []
    p.append(hull(ell((0, -5.0, 11.0), (5.4, 6.0, 5.4)), ell((0, 6.0, 10.0), (5.0, 6.4, 4.8))))
    p.append(ell((0, -4.0, 8.4), (4.2, 5.6, 3.0)))  # belly plates
    neck = [(0, -8.0, 13.5), (0, -11.5, 18.0), (0, -12.4, 23.0), (0, -14.0, 26.5)]
    p.append(chain(neck, [3.6, 2.8, 2.4, 2.2]))
    hd = [ell((0, 0, 0), (2.8, 3.2, 2.6)), hull(ell((0, -2.0, -0.4), (2.2, 2.0, 1.8)), ell((0, -6.6, -1.0), (1.3, 1.2, 1.0))),
          ell((0, -4.0, -2.0), (1.7, 3.0, 0.8))]
    for s in (-1, 1):
        hd.append(chain([(s * 1.6, 1.0, 1.6), (s * 2.6, 3.6, 2.6), (s * 2.8, 6.4, 2.2)], _r([0.9, 0.6, 0.15])))
        hd.append(chain([(s * 2.0, 0.6, 0.2), (s * 3.2, 2.6, 0.0), (s * 3.6, 4.2, -0.6)], _r([0.5, 0.35, 0.1])))
        hd.append(ell((s * 1.5, -1.6, 1.2), (0.7, 0.9, 0.6)))
    head = D(U(hd), [sph((s * 0.9, -7.4, -0.7), 0.35, 10) for s in (-1, 1)])
    p.append(head.translate((0, -15.5, 27.6)))
    for s in (-1, 1):
        p.append(chain([(s * 4.0, -6.0, 10.0), (s * 5.4, -8.4, 5.0), (s * 5.0, -9.4, 1.0)], [2.4, 1.8, 1.4]))
        p += [cap((s * (5.0 + dx), -10.0, 0.8), (s * (5.0 + dx * 1.3), -12.0, 0.4), *_r([0.55, 0.2])) for dx in (-0.9, 0, 0.9)]
        p.append(chain([(s * 4.2, 6.0, 10.0), (s * 6.4, 8.0, 5.6), (s * 5.4, 6.0, 1.0)], [3.0, 2.0, 1.4]))
        p.append(ell((s * 5.4, 4.4, 0.8), (1.6, 2.6, 0.8)))
        # wing: arm bones + membrane
        root = np.array([s * 3.6, -3.0, 15.0])
        elbow = np.array([s * 10.0, -0.6, 25.0])
        wrist = np.array([s * 16.0, 2.4, 32.0])
        tips = [np.array([s * 24.0, 6.0, 25.0]), np.array([s * 22.0, 9.0, 16.0]), np.array([s * 15.0, 10.0, 11.0])]
        p += [cap(root, elbow, 1.4, 1.1), cap(elbow, wrist, 1.1, 0.9)] + [cap(wrist, t, *_r([0.7, 0.3])) for t in tips]
        memb = []
        mr = _t(0.9) / 2  # membrane half-thickness
        anchors = [root, elbow, wrist, tips[0], tips[1], tips[2], np.array([s * 6.0, 5.0, 13.0])]
        for i in range(len(anchors) - 1):
            memb.append(hull(sph(wrist, mr, 8), sph(anchors[i], mr, 8), sph(anchors[i + 1], mr, 8)))
        memb.append(hull(sph(root, mr, 8), sph(anchors[-1], mr, 8), sph(wrist, mr, 8)))
        p += memb
    p.append(chain([(0, 11.0, 10.0), (0, 16.0, 6.0), (4.0, 19.5, 2.0), (10.0, 19.0, 1.0), (14.5, 14.0, 1.0),
                    (15.0, 9.0, 1.0)], _r([3.6, 2.6, 1.9, 1.4, 1.0, 0.6])))
    p.append(hull(sph((15.0, 9.0, 1.0), _r(0.6), 10), sph((16.5, 6.5, 1.0), _r(0.3), 8), sph((13.5, 7.0, 1.0), _r(0.3), 8)))
    # dorsal spines
    for k, (y, z) in enumerate([(-11.0, 20.0), (-12.0, 24.0), (-6.0, 15.6), (-1.0, 15.4), (4.0, 15.0), (9.0, 14.0), (14.0, 9.6)]):
        p.append(cap((0, y, z), (0, y + 1.6, z + 2.4), *_r([0.9, 0.12])))
    return U(p)


# ------------------------------------------------------------------ campaign villains
def ogre():
    return humanoid("ogre", outfit="loincloth", belly=True, hair="wild", rhand="greatclub", rpose="out",
                    rdir=(0.2, -0.3, 1), lpose="hip", tusks=True, boots=False, stance=1.2)


def zombie():
    return humanoid("zombie", outfit="rags", rpose="zombie", lpose="zombie", hair="wild", head_fwd=1.2,
                    head_tilt=12, boots=False)


# ------------------------------------------------------------------ whales
def killer_whale():
    """Killer whale (SRD 5.1, Large beast, 50 mm base): a black whale surfacing on its 50 mm base, head toward -Y.

    Body: a tapered spindle along the spine, widest a third of the way back from a rounded melon, with a
    squared-off snout and a separate lower jaw. The tail
    stock thins into a peduncle that spreads into two broad, angled flukes with a notch in the trailing edge.
    A tall, swept dorsal fin rises from the back, and two long paddle pectoral fins hang from the flanks.
    Dark eyes sit behind the snout. The whole figure is scaled 1.2x so it fills the base; its belly rests on the
    base top.
    """
    p = []
    # spine: head -> torso -> peduncle, radii taper smoothly
    spine = [(0, -13.0, 3.2), (0, -10.0, 4.2), (0, -6.0, 4.6), (0, -1.0, 4.4), (0, 4.5, 3.6), (0, 9.5, 2.5), (0, 13.0, 1.9), (0, 16.0, 1.9)]
    p.append(chain(spine, [2.2, 3.1, 3.5, 3.4, 2.7, 1.9, 1.3, 1.2], seg=36))
    p.append(ell((0, -10.5, 3.6), (3.3, 3.4, 3.2), seg=40))  # melon fills out the front of the head
    # squared snout cap and separate lower jaw with a mouth line
    p.append(ell((0, -14.4, 3.7), (2.3, 1.4, 1.8), seg=40))
    p.append(ell((0, -13.4, 1.9), (2.0, 2.4, 0.9), seg=40))  # lower jaw
    for s in (-1, 1):
        # flukes: broad, angled plates from the peduncle, tipped up; FDM thickens the thin edge
        # built at the origin, turned about the fluke root, then moved into place (so the root stays on the peduncle)
        fl = ell((0, 0, 0), (3.6, 1.7, _t(0.34, 0.55)), seg=48).rotate((-12 * s, 0, 0)).rotate((0, 0, s * 14))
        p.append(fl.translate((s * 3.6, 16.2, 2.9)))
        # pectoral fin: a flattened paddle that hangs and sweeps back from the flank
        p.append(chain([(s * 3.2, -5.5, 3.0), (s * 4.3, -5.9, 2.1), (s * 4.8, -5.4, 1.0)], _r([1.0, 0.8, 0.45])))
        p.append(ell((s * 4.9, -5.2, 0.9), (1.0, 1.1, _t(0.3, 0.5))))
    # tall, swept dorsal fin: leading edge rises, tip sweeps back
    p.append(chain([(0, -2.0, 7.2), (0, 0.8, 9.6), (0, 3.4, 9.0), (0, 4.4, 7.8)], _r([1.2, 0.9, 0.5, 0.3]), seg=24))
    m = D(U(p), [sph((s * 3.2, -8.8, 5.5), 0.45, 10) for s in (-1, 1)])  # eyes
    # notch in the trailing edge of the flukes
    m = D(m, [sph((0, 17.6, 2.8), 1.1, 12)])
    return m.scale((1.2, 1.2, 1.2))
