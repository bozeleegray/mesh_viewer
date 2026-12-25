"""Cat-sìth, Medium, 25 mm base: the fairy cat of Scottish folklore (and of the Irish, as the cat sídhe), a
black cat as large as a dog with one white spot on its breast. It was said to steal the soul of a corpse before the
gods could claim it, so the dead were watched night and day (the Feill Fadalach) until burial, with music and games
to keep the cat's mind off its errand; on Samhain a saucer of milk left by the door earned its blessing. Here the
watchers have fled: it stands on the breast of the dead, back arched and every hair on end, drawing the soul out of
the open mouth.

Cat: lofted trunk (`ahuizotl.Loft`) bent into a high arch over legs drawn together, a broad, short-muzzled head turned
to its left with the ears flat and the jaws wide. Coat: pointed locks (`ahuizotl._lock`) lying down the flanks and
legs, rising toward the spine into a standing crest, and flaring off the bottle-brush tail. The white spot is a
bib of broad smooth locks on the breast, raised so it can be picked out in paint.

Base (flagstone): a panelled kist with iron straps; the corpse on it in a winding sheet tied at neck, knees and ankles, the
sheet hanging in folds over the sides; the soul, a wisp with a small wailing face; a saucer of milk, a candlestick
knocked over, and the watchers' fiddle left leaning on a creepie stool.

FDM: thicker lock tips, teeth, ears, claws, ties and fiddle neck; no nail heads on the straps.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up. Modelled facing -Y, x > 0 its left side, then the whole scene is turned TURN degrees,
so that the arch of the back shows from the front.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.ahuizotl import Loft, _cord, _ell, _lock
from detailed.canine import _n

META = {"name": "Cat-sith", "diam": 25.0, "size": "M", "height": 16.0, "color": (92, 92, 106)}
TAGS = {"category": "monster", "race": "cat-sith", "creature_type": "fey", "role": "fairy cat",
        "weapons": ["bite", "claws"], "gear": ["saucer of milk", "fiddle", "candlestick"], "armor": "none",
        "features": ["black cat", "white breast spot", "arched back", "bristling fur", "raised tail", "fangs",
                     "laid-back ears", "shrouded corpse", "stolen soul", "coffin chest"],
        "pose": "arched on a corpse, hair on end, drawing out its soul"}
HEAD_TOP = None
TURN = -35.0
KIST = (3.2, 9.7, 2.5)  # half width, half length, height of the chest
BODY = KIST[2] + 1.75  # where the paws stand, above the base top


def V(x, y, z):
    return np.array([x, y, z], float)


# ------------------------------------------------------------------ cat
def _head(f, L):
    """Cat's head in the frame L (x its left, -y the muzzle), hissing."""
    P, up = L.p, L.R[:, 2]
    row = lambda y, z, w, a, b: (*P((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([row(1.4, -0.1, 1.15, 1.0, 1.1), row(0.2, 0.05, 1.65, 1.3, 1.3), row(-0.8, 0.0, 1.5, 1.12, 0.9),
                row(-1.45, -0.12, 1.1, 0.82, 0.5), row(-2.05, -0.22, 0.88, 0.58, 0.42)], up, n=20), k=0.5)
    f.add(Loft([row(0.0, -1.0, 1.2, 0.5, 0.6), row(-0.8, -1.75, 0.92, 0.3, 0.5), row(-1.6, -2.4, 0.66, 0.27, 0.42)], up, n=12), k=0.25)  # jaw
    f.sub(Loft([row(-0.7, -0.95, 0.65, 0.28, 0.35), row(-1.5, -1.3, 0.7, 0.5, 0.55), row(-2.4, -1.65, 0.72, 0.72, 0.75),
                row(-3.4, -1.9, 0.75, 0.85, 0.9)], up, n=14), k=0.1)  # gape
    t0, t1 = config.fdm_pick((0.24, 0.34), (0.42, 0.5))
    f.add(Loft([row(-0.7, -1.5, 0.42, 0.24, 0.35), row(-1.4, -1.9, 0.46, 0.26, 0.4), row(-2.05, -2.0, 0.36, 0.26, 0.28)], up, n=9), k=0.08)  # tongue
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.15, -0.35, -0.55), (0.65, 0.85, 0.85)), k=0.35)  # cheek
        f.add(L.ell((sx * 0.46, -1.98, -0.35), (0.6, 0.5, 0.48)), k=0.15)  # whisker pad
        f.add(L.cone((sx * 0.52, -2.1, -0.6), (sx * 0.56, -2.15, -1.25), t1 - 0.02, t0), k=0.05)  # fangs
        f.add(L.cone((sx * 0.42, -1.7, -2.2), (sx * 0.48, -1.9, -1.45), t1, t0), k=0.05)
        for j in range(2):  # snarl creases beside the nose
            f.sub(_cord([P((sx * 0.25, -1.75 + 0.42 * j, 0.52 + 0.17 * j)), P((sx * 0.6, -1.85 + 0.42 * j, 0.3 + 0.17 * j)),
                         P((sx * 0.9, -1.75 + 0.4 * j, -0.05))], [0.08, 0.12, 0.07]), k=0.1)
        # large slanted eye under an angry brow
        e = V(sx * 0.78, -1.12, 0.45)
        f.sub(L.ell(e + (sx * 0.08, -0.12, 0), (0.68, 0.55, 0.5), rot_matrix(0, -sx * 22, 0)), k=0.15)
        f.add(L.ell(e + (sx * 0.06, -0.12, -0.04), (0.45, 0.42, 0.34), rot_matrix(0, -sx * 22, 0)), k=0.02)
        a = _n(V(sx * 0.45, -0.9, 0.12))
        f.sub(L.cone(e + a * 0.62 + (0, 0, 0.2), e + a * 0.62 - (0, 0, 0.2), 0.13), k=0.04)  # slit pupil
        f.add(_cord([P(e + q) for q in ((-sx * 0.52, -0.36, 0.12), (-sx * 0.05, -0.26, 0.5), (sx * 0.48, 0.08, 0.68), (sx * 0.66, 0.5, 0.6))],
                    [0.2, 0.28, 0.29, 0.26]), k=0.14)
        # ears flattened sideways and back
        b, tip = V(sx * 1.0, 0.25, 0.85), V(sx * 2.75, 1.0, 1.35)
        ax, op = _n(tip - b), _n(V(sx * 0.35, -1.0, 0.45))
        op = _n(op - ax * (op @ ax))
        wd, ln = np.cross(ax, op), np.linalg.norm(tip - b)
        th = config.fdm_pick(0.34, 0.54)
        f.add(Loft([(*P(b + ax * ln * t), th * L.s, w * L.s, w * L.s) for t, w in ((-0.1, 0.85), (0.25, 0.92), (0.6, 0.66), (1.0, max(th, 0.3)))],
                   L.R @ wd, n=12, blade=True), k=0.15)
        f.sub(Loft([(*P(b + ax * ln * t + op * (th + 0.24)), 0.27, w, w) for t, w in ((0.15, 0.5), (0.4, 0.52), (0.8, 0.28))], L.R @ wd, n=8, blade=True), k=0.08)
        # cheek ruff and crown
        for q, d, l, w in (((1.5, -0.35, 0.0), (0.7, 1, 0.0), 1.5, 0.42), ((1.55, -0.45, -0.6), (0.75, 1, -0.35), 1.7, 0.45),
                           ((1.35, -0.5, -1.15), (0.6, 1, -0.8), 1.6, 0.42), ((0.95, -0.7, -1.65), (0.35, 1, -1.0), 1.4, 0.38),
                           ((0.35, -0.3, 1.2), (0.1, 1, 0.45), 1.4, 0.4), ((0.6, 0.6, 1.15), (0.2, 1, 0.6), 1.5, 0.42)):
            q, d = P((sx * q[0], q[1], q[2])), L.R @ _n(V(sx * d[0], d[1], d[2]))
            o = _n(q - P((0, -0.1, -0.2)))
            f.add(_lock(q - o * 0.12, d, l, w, np.cross(d, o), d - 0.1 * o, t=0.27, n=7, wob=0.05 * sx), k=0.1)
    f.add(L.ell((0, -2.4, 0.05), (0.42, 0.3, 0.27)), k=0.06)  # nose
    f.sub(L.cone((0, -2.68, -0.18), (0, -2.45, -0.6), 0.09), k=0.04)


def _paw(f, c, s=1.0):
    """Paw flat on the shroud, claws hooked into it."""
    f.add(Ellipsoid(c + (0, -0.1, 0), (0.78 * s, 0.95 * s, 0.55 * s)), k=0.25)
    for i, x in enumerate((-0.58, -0.2, 0.2, 0.58)):
        t = c + V(x, -0.8 if i in (1, 2) else -0.6, -0.08) * s
        f.add(Ellipsoid(t, (0.25 * s, 0.42 * s, 0.36 * s)), k=0.06)
        f.add(Cone(t + V(0, -0.25, 0.05) * s, t + V(x * 0.2, -0.68, -0.28) * s, config.fdm_pick(0.31, 0.4), config.fdm_pick(0.28, 0.36)), k=0.04)


def _cat(f, g, rng):
    down = V(0, 0, -1)
    trunk = Loft([(0, 4.9, g + 5.6, 1.2, 1.1, 1.3), (0, 4.0, g + 7.0, 1.75, 1.35, 1.8), (0, 2.5, g + 9.1, 1.7, 1.3, 1.75),
                  (0, 0.6, g + 10.5, 1.55, 1.3, 1.6), (0, -1.3, g + 9.6, 1.65, 1.35, 1.8), (0, -2.9, g + 7.7, 1.75, 1.4, 1.9),
                  (0.1, -4.0, g + 7.3, 1.35, 1.25, 1.55), (0.3, -4.9, g + 7.6, 1.2, 1.1, 1.2)], (0, 0.15, 1.0), n=34)
    f.add(trunk)
    f.add(Ellipsoid((0, -3.3, g + 6.0), (1.35, 1.25, 1.6)), k=0.6)  # breast
    limbs = []
    for sx in (-1, 1):
        lead = -0.45 if sx > 0 else 0.25
        sh, el, wr = V(sx * 1.3, -2.5, g + 6.8), V(sx * 1.5, -1.7, g + 4.4), V(sx * 1.3, -2.5 + lead, g + 1.6)
        ft = V(sx * 1.3, -2.85 + lead, g + 0.35)
        f.add(_ell(V(sx * 0.9, -1.6, g + 9.1), sh + (0, 0, -0.3), 0.75, 1.3, 0.6), k=0.4)
        f.add(_ell(sh, el, 1.05, 1.35, 0.75), k=0.45)
        f.add(Cone(el, wr, 0.86, 0.6), k=0.3)
        f.add(Cone(wr, ft, 0.6, 0.62), k=0.2)
        _paw(f, ft)
        hip, kn = V(sx * 1.25, 3.7, g + 6.5), V(sx * 1.65, 2.1 + 0.4 * lead, g + 4.4)
        hk, an = V(sx * 1.45, 4.5 + 0.5 * lead, g + 2.3), V(sx * 1.4, 3.8 + 0.5 * lead, g + 0.4)
        f.add(_ell(hip, kn, 1.2, 1.75, 0.72), k=0.5)
        f.add(Cone(kn, hk, 0.95, 0.58), k=0.35)
        f.add(_ell(kn, hk, 0.75, 1.0, 0.5), k=0.3)
        f.add(Cone(hk, an, 0.56, 0.6), k=0.2)
        _paw(f, an + (0, -0.2, 0), 0.98)
        limbs.append((sx, ((hip, kn, 1.2, 0.95, 5, 1.6), (kn, hk, 0.85, 0.6, 4, 1.15), (sh, el, 1.1, 0.8, 4, 1.4), (el, wr, 0.75, 0.6, 4, 1.05))))
    tl = Loft([(0, 4.6, g + 6.6, 0.85, 0.85, 0.85), (0.3, 5.7, g + 7.9, 0.95, 0.95, 0.95), (1.2, 6.5, g + 10.4, 1.15, 1.15, 1.15),
               (1.4, 6.3, g + 13.2, 1.1, 1.1, 1.1), (0.4, 5.4, g + 15.4, 0.9, 0.9, 0.9), (-0.9, 4.5, g + 16.3, 0.62, 0.62, 0.62),
               (-1.8, 4.0, g + 16.0, 0.4, 0.4, 0.4)], (1.0, 0.3, 0), n=36)
    f.add(tl, k=0.5)
    sleek = Field(f.lo, f.lo, f.h)  # the body before the coat
    sleek.n, sleek.d = f.n, f.d.copy()
    # ---- flanks: locks hanging down and back, lifting toward the spine
    for i, t in enumerate(np.linspace(0.9, 0.08, 15)):
        for a in np.arange(34, 165, 22):
            for sx in (-1, 1):
                a1 = a + (11 if i % 2 else 0) + rng.uniform(-4, 4)
                c, T, _U, _S, _r = trunk.at(t)
                p = trunk.surf(t, min(a1, 172), sx)
                o = _n(p - c)
                q = sleek.surface_point(c, o, 3.6)
                q = p if q is None else q
                rise = max(0.0, math.cos(math.radians(a1)))
                d = _n(-T * 0.7 + o * (0.18 + 0.75 * rise) + down * 0.9 * (1 - rise))
                f.add(_lock(q - o * 0.18, d, 1.75 * rng.uniform(0.8, 1.2), 0.48 * rng.uniform(0.85, 1.15), np.cross(d, o),
                            _n(-T * 0.8 + down * (1 - rise) - o * 0.12 * (1 - rise)), t=0.28, n=7, wob=0.06 * (1 if i % 2 else -1)), k=0.1)
    # ---- legs
    for sx, segs in limbs:
        for a, b, r0, r1, n, ln in segs:
            w = _n(b - a)
            u = _n(np.cross(w, (1.0, 0, 0)))
            v = np.cross(u, w)
            for i in range(n):
                t = (i + 0.4) / n
                for j in range(8):
                    q = 2 * math.pi * (j + 0.5 * (i % 2)) / 8
                    o = u * math.cos(q) + v * math.sin(q)
                    if o[0] * sx < -0.4:
                        continue
                    c = a + (b - a) * t
                    p = sleek.surface_point(c, o, 2.4)
                    p = c + o * (r0 + (r1 - r0) * t) if p is None else p
                    d = _n(w + o * 0.2 + V(0, 0.25, 0))
                    f.add(_lock(p - o * 0.15, d, ln * rng.uniform(0.8, 1.2), 0.4, np.cross(d, o), _n(w + down * 0.4), t=0.26, n=6, wob=0.05), k=0.1)
    # ---- bottle-brush tail
    for i, t in enumerate(np.linspace(0.08, 0.95, 21)):
        c, T, U, S, r = tl.at(t)
        for j in range(7):
            q = 2 * math.pi * (j + 0.5 * (i % 2)) / 7
            o = U * math.cos(q) + S * math.sin(q)
            d = _n(T * 0.8 + o * 0.75)
            f.add(_lock(c + o * (r[0] - 0.2), d, (1.0 + 0.75 * r[0]) * rng.uniform(0.85, 1.15), 0.42, np.cross(d, o), _n(T + o * 0.35), t=0.29, n=6, wob=0.04), k=0.12)
    f.add(_lock(tl.c[-1] - tl.T[-1] * 0.3, tl.T[-1], 1.3, 0.42, (0, 0, 1.0), tl.T[-1], t=0.36, n=6), k=0.1)
    # ---- crest standing along the spine
    for i, t in enumerate(np.linspace(0.93, 0.06, 27)):
        c, T, U, S, r = trunk.at(t)
        for off in ((-0.28, 0.75) if i % 2 else (-0.75, 0.28)):
            o = _n(U + S * off)
            ln = (1.5 + 0.75 * math.sin(math.pi * t)) * (1 - 0.25 * abs(off))
            f.add(_lock(c + o * (r[1] - 0.3), _n(o - T * 0.45), ln * rng.uniform(0.88, 1.12), 0.55, T, _n(-T * 0.7 + o * 0.7), t=0.36, n=8, wob=0.0), k=0.16)
    # ---- the white spot: a bib of broad smooth locks
    f.add(Ellipsoid((0.05, -4.35, g + 6.1), (1.1, 0.55, 1.45), rot_matrix(-12, 0, 0)), k=0.2)
    for z, xs in ((6.9, (-0.6, 0, 0.6)), (6.1, (-0.75, -0.25, 0.3, 0.8)), (5.3, (-0.45, 0.05, 0.5))):
        for x in xs:
            p = f.surface_point(V(x, -3.0, g + z), (0, -1, 0), 4.0)
            if p is not None:
                f.add(_lock(p + (0, 0.12, 0.2), (x * 0.25, -0.35, -1), 1.35, 0.48, (1, 0, 0), (0, 0.15, -1), t=0.3, n=7, wob=0.0), k=0.06)
    HL = Local(V(0.65, -5.55, g + 8.0), rot_matrix(0, 0, 40) @ rot_matrix(12, 0, 0) @ rot_matrix(0, -6, 0), 1.08)
    _head(f, HL)
    return HL


def _disc(c, ax, r, t, rr=0.12):
    """Round plate, half thickness t, with softened edges."""
    c, ax = np.asarray(c, float), _n(ax)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u = sum(d[k] * ax[k] for k in range(3))
        q = np.sqrt(np.maximum(sum(v * v for v in d) - u * u, 0))
        a, b = q - r + rr, np.abs(u) - t + rr
        return np.hypot(np.maximum(a, 0), np.maximum(b, 0)) + np.minimum(np.maximum(a, b), 0) - rr
    return Func(fn, c - r - t, c + r + t)


# ------------------------------------------------------------------ the wake
def _kist(f, H, seed):
    """Panelled chest with iron straps, and the winding sheet hanging over its sides."""
    w, l, h = KIST
    n1, n2 = Noise3(0.5, seed), Noise3(1.7, seed + 1)

    def grain(X, Y, Z):
        d = np.maximum(np.maximum(np.abs(X) - w + 0.3, np.abs(Y) - l + 0.3), np.abs(Z - H - h / 2 + 0.2) - h / 2 - 0.2)
        return d + 0.07 * n1(X * 1.3, Y * 0.12, Z * 1.3) + 0.04 * n2(X, Y * 0.3, Z)
    f.add(Func(grain, V(-w, -l, H - 0.6), V(w, l, H + h)))
    f.add(Box((0, 0, H + h - 0.35), (w, l, 0.35), 0.12), k=0.08)  # lid
    f.add(Box((0, 0, H + 0.2), (w, l, 0.35), 0.12), k=0.08)  # plinth
    for sx in (-1, 1):
        for y in (-8.6, 8.6):  # iron straps
            f.add(Box((sx * (w - 0.1), y, H + h / 2), (0.3, 0.5, h / 2 + 0.12), 0.1), k=0.04)
            if not config.FDM:
                for z in (0.75, 1.55):
                    f.add(Sphere(V(sx * (w + 0.2), y, H + z), 0.22), k=0.05)
    for sy in (-1, 1):  # rope handles on the ends
        f.add(_cord([V(-1.2, sy * (l - 0.35), H + 1.55), V(-0.8, sy * (l + 0.05), H + 0.95), V(0, sy * (l + 0.1), H + 0.75),
                     V(0.8, sy * (l + 0.05), H + 0.95), V(1.2, sy * (l - 0.35), H + 1.55)], [config.fdm_pick(0.32, 0.5)] * 5), k=0.08)

    def sheet(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        sg = np.where(X > 0, 1.0, -1.0)
        low = np.clip((H + h - Z) / h, 0, 1)
        fold = np.sin(Y * 2.7 + 0.8 * np.sin(Y * 0.9 + sg)) * 0.6 + 0.4 * np.sin(Y * 4.4 + 2 * sg)
        th = 0.36 + low * (0.3 + 0.42 * fold)
        hem = H + 0.75 + 0.35 * np.sin(Y * 0.75 + 1.5 * sg) - 0.12 * fold
        side = np.maximum(np.abs(X) - w - th, w - 0.6 - np.abs(X))
        d = np.maximum(side, np.maximum(hem - Z, Z - (H + h + 0.32 + 0.06 * fold)))
        top = np.maximum(np.abs(X) - w - 0.36, np.abs(Z - H - h) - 0.3 - 0.07 * fold)
        return np.maximum(np.minimum(d, top), np.abs(Y + 0.1) - 7.55 - 0.15 * np.sin(3 * Z)) * 0.8
    f.add(Func(sheet, V(-w - 1, -8, H), V(w + 1, 8, H + h + 0.6)), k=0.12)


def _corpse(f, H):
    """The dead under the cat: wrapped to the neck, face bare, mouth fallen open. Returns the mouth."""
    z = H + KIST[2] + 0.3
    b = Loft([(0, 8.9, z + 0.75, 0.75, 0.95, 0.9), (0, 8.2, z + 0.55, 0.95, 1.0, 0.8), (0, 7.2, z + 0.45, 0.95, 0.6, 0.7), (0, 4.6, z + 0.5, 1.35, 0.85, 0.8),
              (0, 2.6, z + 0.55, 1.75, 1.0, 0.8), (0, 0.4, z + 0.55, 1.75, 0.9, 0.8), (0, -2.4, z + 0.65, 2.15, 1.15, 0.9), (0, -4.0, z + 0.6, 2.2, 0.9, 0.9),
              (0, -5.0, z + 0.6, 1.1, 0.75, 0.8)], (0, 0, 1.0), n=40)
    f.add(b, k=0.25)
    for i, y in enumerate(np.linspace(-4.2, 7.0, 13)):  # creases of the winding sheet, slanting across
        t0 = np.argmin(np.abs(b.c[:, 1] - y)) / (len(b.c) - 1)
        s = 1 if i % 2 else -1
        pts = [b.surf(min(max(t0 + s * 0.0007 * q, 0), 1), abs(q), 1 if q >= 0 else -1, 0.03) for q in (-80, -45, -10, 25, 60, 82)]
        f.sub(_cord(pts, [0.08, 0.17, 0.15, 0.17, 0.15, 0.08]), k=0.18)
    r = config.fdm_pick(0.28, 0.42)
    for y in (5.7, 7.6):  # ties at knees and ankles
        t0 = np.argmin(np.abs(b.c[:, 1] - y)) / (len(b.c) - 1)
        f.add(_cord([b.surf(t0, abs(q), 1 if q >= 0 else -1, 0.02) for q in (-95, -60, -20, 20, 60, 95)], [r] * 6), k=0.06)
        k = b.surf(t0, 0, 1, 0.15)
        f.add(Sphere(k, r * 1.35), k=0.08)
        for sx in (-1, 1):
            f.add(Cone(k, k + V(sx * 0.7, 0.5, -0.12), r * 0.95), k=0.06)
    # head, chin up on a small pillow
    f.add(Box((0, -7.7, z + 0.2), (2.1, 1.35, 0.45), 0.4), k=0.2)
    L = Local(V(0, -7.0, z + 1.35), rot_matrix(0, 24, 0) @ rot_matrix(0, 0, 180) @ rot_matrix(-74, 0, 0), 1.2)  # local -y is the face, turned up; z the crown
    f.add(L.ell((0, 0.45, 0.2), (1.2, 1.1, 1.4)), k=0.3)  # hooded skull, sunk in the pillow
    f.add(_ell(L.p((0, 0.3, -0.6)), V(0, -4.6, z + 0.6), 0.85, 0.8, 0.6), k=0.3)  # neck
    f.add(L.ell((0, -0.35, -0.55), (0.72, 0.75, 0.95)), k=0.15)
    f.add(L.ell((0, -0.15, 0.4), (0.92, 0.95, 0.95)), k=0.15)
    f.add(L.cone((0, -1.0, 0.62), (0, -1.36, 0.08), 0.15, 0.26), k=0.12)  # nose
    for sx in (-1, 1):
        f.sub(L.ell((sx * 0.45, -1.1, 0.5), (0.38, 0.34, 0.3)), k=0.1)  # sunken eye
        f.add(L.ell((sx * 0.44, -0.84, 0.48), (0.34, 0.26, 0.2)), k=0.06)  # closed lid
        f.sub(L.ell((sx * 0.72, -0.85, -0.3), (0.22, 0.35, 0.42)), k=0.2)  # hollow cheek
    f.add(L.ell((0, -0.95, -0.55), (0.52, 0.32, 0.55)), k=0.12)  # lips and chin
    f.sub(L.ell((0, -1.25, -0.5), (0.3, 0.6, 0.36)), k=0.06)
    f.add(_cord([L.p((1.02 * math.sin(q), -0.15 + 0.1 * math.cos(q), 0.2 + 1.25 * math.cos(q))) for q in np.linspace(-2.3, 2.3, 9)],
                [config.fdm_pick(0.27, 0.42)] * 9), k=0.2)  # edge of the hood of the sheet
    return L.p((0, -0.9, -0.55))


def _soul(f, m, jaws):
    """The soul: a twisting wisp out of the dead mouth, with a small wailing face, thinning into the cat's jaws."""
    up = jaws - m
    a = config.fdm_pick(1.0, 1.2)
    pts = [m, m + up * 0.16 + (-0.1, 0.15, 0), m + up * 0.36 + (-0.3, -0.35, 0), m + up * 0.58 + (0.15, -0.6, 0), m + up * 0.8 + (0.3, -0.2, 0), jaws]
    body = Loft([(*p, r * a, r * a, r * a) for p, r in zip(pts, (0.3, 0.36, 0.6, 0.85, 0.5, 0.34))], None, n=22, cap=1.0)
    f.add(body, k=0.12)
    for s0 in range(3):  # streamers winding up it
        line, rs = [], []
        for i, t in enumerate(np.linspace(0.08, 0.92, 12)):
            c, _T, U, S, r = body.at(t)
            q = 2 * math.pi * s0 / 3 + 4.0 * t
            line.append(c + (U * math.cos(q) + S * math.sin(q)) * r[0] * 0.95)
            rs.append(config.fdm_pick(0.2, 0.3) * (0.6 + 0.5 * math.sin(math.pi * t)))
        f.add(_cord(line, rs), k=0.1)
    c = body.at(0.56)[0]
    L = Local(c + V(0.25, -0.4, 0.0), rot_matrix(0, 0, 32) @ rot_matrix(-8, 0, 0), 1.0)
    f.add(L.ell((0, 0, 0.1), (0.85, 0.8, 1.05)), k=0.2)
    for sx in (-1, 1):
        f.sub(L.ell((sx * 0.35, -0.78, 0.3), (0.21, 0.3, 0.25)), k=0.05)
    f.sub(L.ell((0, -0.76, -0.4), (0.22, 0.32, 0.36)), k=0.05)


def _props(f, H):
    # saucer of milk
    c = V(7.3, -3.2, H)
    r = config.fdm_pick(0.34, 0.45)

    def bowl(X, Y, Z):
        q, z = np.hypot(X - c[0], Y - c[1]), Z - c[2]
        wall = 1.55 + 0.68 * np.sqrt(np.clip(z / 1.3, 0, 1))
        d = np.maximum(np.maximum(q - wall, z - 1.25), -0.5 - z) * 0.8
        rim = np.hypot(q - 2.05, z - 1.2) - r
        milk = np.maximum(q - 1.72, 0.85 + 0.05 * np.cos(q * 5) - z)
        return np.minimum(np.maximum(d, -milk + 0.0), rim)
    f.add(Func(bowl, c - (2.6, 2.6, 0.5), c + (2.6, 2.6, 1.7)), k=0.05)
    # candlestick knocked over, the candle broken from it
    a, d = V(6.0, 3.3, H + 0.95), _n(V(0.55, 0.8, -0.12))
    f.add(_disc(a, d, 1.35, config.fdm_pick(0.36, 0.55)), k=0.05)
    f.add(Cone(a, a + d * 3.0, 0.5, 0.45), k=0.25)
    for t, r1 in ((1.2, 0.72), (2.2, 0.62), (3.1, 0.8)):
        f.add(Ellipsoid(a + d * t, (r1, r1, r1 * 0.7)), k=0.1)
    f.add(Cone(V(8.7, 1.6, H + 0.6), V(8.2, 4.0, H + 0.6), 0.52), k=0.05)  # candle
    f.add(Cone(V(8.2, 4.0, H + 0.6), V(8.0, 4.6, H + 0.65), config.fdm_pick(0.3, 0.45)), k=0.05)
    f.add(Ellipsoid((8.8, 1.2, H + 0.2), (0.9, 0.7, 0.35)), k=0.2)  # spilt wax
    # creepie stool with the fiddle against it
    s = V(-7.5, 1.1, H)
    f.add(_disc(s + (0, 0, 3.0), (0, 0, 1), 1.9, 0.5), k=0.0)
    for q in (0.5, 2.6, 4.7):
        o = V(math.cos(q), math.sin(q), 0)
        f.add(Cone(s + o * 1.65 + (0, 0, -0.2), s + o * 0.95 + (0, 0, 2.6), 0.5, 0.55), k=0.12)
    b, ax = V(-7.0, -2.9, H + 0.9), _n(V(-0.05, 0.62, 0.8))
    nrm = _n(np.cross((1.0, 0, 0), ax))
    if nrm[2] < 0:
        nrm = -nrm
    M = np.stack([np.cross(ax, nrm), ax, nrm], 1)
    L = Local(b, M)
    t = config.fdm_pick(0.5, 0.62)
    f.add(L.ell((0, 0.3, 0), (1.5, 1.35, t)), k=0.0)
    f.add(L.ell((0, 2.2, 0), (1.15, 1.1, t)), k=0.35)
    for sx in (-1, 1):
        f.sub(L.sphere((sx * 1.6, 1.35, 0), 0.62), k=0.08)
        f.sub(L.cone((sx * 0.62, 0.8, t), (sx * 0.5, 1.6, t), 0.12), k=0.03)
    f.add(L.cone((0, 2.6, t * 0.8), (0, 5.6, t * 0.8), 0.42, config.fdm_pick(0.36, 0.5)), k=0.08)
    f.add(L.cone((0, -0.8, t * 0.9), (0, 2.6, t * 1.1), 0.26, 0.3), k=0.06)
    f.add(L.box((0, 0.75, t * 1.05), (0.6, 0.16, 0.25), 0.05), k=0.05)
    f.add(L.sphere((0, 5.75, t * 0.65), 0.58), k=0.08)
    for y in (4.9, 5.4):
        f.add(L.cone((-0.85, y, t * 0.8), (0.85, y, t * 0.8), config.fdm_pick(0.32, 0.45)), k=0.05)


# ------------------------------------------------------------------ build
def build(seed=1847):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    f = Field((-R, -R, H - 1.0), (R, R, H + 24.5), config.vox(0.095))
    _props(f, H)
    _kist(f, H, seed)
    mouth = _corpse(f, H)
    # the cat gets its own field, so its coat does not blend into the scene
    c = Field(f.lo, f.lo, f.h)
    c.n, c.d = f.n, np.full_like(f.d, 1e3)
    HL = _cat(c, H + BODY, rng)
    f.d = np.minimum(f.d, c.d - config.fdm_pick(0.035, 0.0))  # lock tips just over 0.6 mm
    _soul(f, mouth, HL.p((0, -1.6, -1.55)))
    f.d -= config.fdm_pick(0.0, 0.085)
    X, Y, Z = f.grid()
    r = np.hypot(X, Y)
    over = (f.d < 0) & (r > R - 0.25)
    if over.any():
        print("cat_sith: cut off at the base radius:", int(over.sum()), "voxels")
    f.d = np.maximum(f.d, np.maximum((H - 0.55) - Z, r - np.where(Z < H + 0.5, R_top - 0.1, R - 0.25))).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    f.fill_voids()
    HEAD_TOP = BODY + 11.8
    m = f.to_manifold().rotate((0, 0, TURN))
    out = textured_base(D, "flagstone", seed=seed)[0] + m
    parts = sorted(out.decompose(), key=lambda p: -p.volume())
    if len(parts) > 1:
        print("cat_sith: loose parts", [(round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts[1:]])
    return parts[0].simplify(0.005)


def measure_height(m):
    """Top of the arched back above the base top (crest and tail excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cat_sith.py",
#  "items": [
#   {"id": "detail:cat_sith", "name": "Cat-sith", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/cat_sith.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "hills"],
#     "features": ["arched back", "black cat", "bristling fur", "coffin chest", "fangs", "laid-back ears", "raised tail", "shrouded corpse", "stolen soul", "white breast spot"],
#     "gear": ["candlestick", "fiddle", "saucer of milk"],
#     "origin": ["irish", "scottish"],
#     "pose": ["arched on a corpse, hair on end, drawing out its soul"],
#     "race": ["cat-sith"],
#     "role": ["fairy cat"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
