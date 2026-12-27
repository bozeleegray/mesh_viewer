"""Steppe Nomad Camp (#162), batch 5: the camp's spirit places, built on the set kit
(village/steppe_kit.py).

  steppe_sky_shrine    Sky Cairn Shrine (#181, 1x1, solid scenery): a cairn of stacked stones round a
                       central pole with a spear tip and a horsehair tassel; four cloth scarves tied
                       to the pole and draped over the stones; four lines of prayer flags from the
                       pole to stakes in the corners; an offering slab with two bowls and a horse
                       skull, a second horse skull on the cairn; a worn ring path round it.
                       Pieces: base.
  steppe_shaman_tent   Sky Shaman's Tent (#182, 2x2): felt wall and door from the kit, set back to
                       leave room for two carved spirit posts (faces, ribbon ties, eagles with raised
                       wings) at the door; inside a smoke altar with a censer and a rising smoke
                       column under the crown ring, a frame drum on a stand with its beater, an
                       antlered headdress and a mirror robe on a post, felt spirit dolls hung on the
                       lattice, a chest, a bedroll and a rug. Pieces: base, roof (open crown).
  steppe_burial_mound  Chieftain's Burial Mound (#183, 3x3): a grass mound split at the top of a
                       timber-lined chamber; the top lifts out of a recess in the lower mound. In
                       the chamber a log coffin with the chief's skeleton, sword and torc, the
                       broken lid, a saddle, a cauldron, a chest with a bow, a quiver, spears and
                       horse skulls; a robber's trench and propped tunnel breaking through the
                       chamber wall, spoil heaps with a spade and a basket; a kerb at the mound foot
                       and a ring of standing stones with a carved stele and a toppled stone.
                       Pieces: base, top.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_kit import basket, lip_gap
from village.steppe_kit import (GP, bedroll, bow, bowl, chest, cloud_scroll, eagle_relief, felt_roof, felt_rug,
                                frame, grass_plate, horse_relief, quiver, roof_profile, saddle, tent_wall)
from village.vkit import G, T, U, box, cyl, cyl_x, cyl_y, rod
from village.vkit_fit import make_room


def _clip(m, h):
    return m ^ box(-h, h, -h, h, 0, 300)


# ------------------------------------------------------------------ shared pieces
def _rock(x, y, z, r, rng, flat=0.7, j=0.3):
    """Rough stone about (x, y, z), radius about r: hull of four jittered flattened spheres."""
    s = Manifold.sphere(1.0, config.seg(14))
    pts = [s.scale((r * rng.uniform(0.55, 0.8), r * rng.uniform(0.55, 0.8), r * flat * rng.uniform(0.6, 0.8)))
           .translate((x + o[0], y + o[1], z + o[2] * 0.5)) for o in rng.normal(0, r * j, (4, 3))]
    return Manifold.batch_hull(pts)


def band(p, q, w, t, nrm, ext=0.15):
    """Flat cloth band from p to q: w wide, t thick along nrm (made perpendicular to the band), with square
    edges, extended ext at both ends so consecutive bands overlap at a bend."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    d = (q - p) / np.linalg.norm(q - p)
    n = np.asarray(nrm, float)
    n = n - d * float(np.dot(n, d))
    n /= np.linalg.norm(n)
    sd = np.cross(d, n)
    p, q = p - d * ext, q + d * ext
    pts = [c + sd * a + n * b for c in (p, q) for a in (-w / 2, w / 2) for b in (-t / 2, t / 2)]
    return Manifold.hull_points(np.array(pts))


def offering_bowl(x, y, z, r=1.0, h=0.8):
    """Solid bowl heaped with grain (no thin rim)."""
    b = cyl(x, y, z - 0.1, r * 0.97, h + 0.1, 20, r2=r)          # nearly straight: no undercut rim
    return b + Manifold.sphere(1.0, 16).scale((r - 0.18, r - 0.18, 0.55)).translate((x, y, z + h - 0.15))   # equator under the rim plane


def pole_head(x, y, zt, rng):
    """Head of a ritual pole at zt: a disc, a ball and a leaf-shaped spear tip, with a horsehair tassel of
    fourteen strands (0.84 mm resin, 1.0 mm FDM) hanging from under the disc."""
    s = Manifold.sphere(1.0, 14)
    parts = [cyl(x, y, zt - 0.6, 2.0, 0.8, 20), s.scale(0.9).translate((x, y, zt + 0.6)),
             Manifold.batch_hull([s.scale((0.85, fdm_pick(0.65, 0.8), 1.0)).translate((x, y, zt + 1.9)),
                                  s.scale(fdm_pick(0.32, 0.5)).translate((x, y, zt + 4.0))])]
    sr = fdm_pick(0.42, 0.62)
    for k in range(14):
        a = 2 * math.pi * k / 14 + rng.uniform(-0.1, 0.1)
        L = rng.uniform(4.0, 5.5)
        parts.append(rod((x + 1.5 * math.cos(a), y + 1.5 * math.sin(a), zt - 0.4),
                         (x + 2.2 * math.cos(a), y + 2.2 * math.sin(a), zt - 0.4 - L), sr, 8))
    return U(parts)


def horse_skull(x, y, z, L=6.4, yaw=0.0, pitch=0.0):
    """Horse skull L mm long lying on z, muzzle toward +X before pitch (nose down for positive pitch) and
    yaw (degrees about Z): broad cranium with brow ridges, a long tapering face, the lower jaw beneath,
    and eye sockets and nostrils cut in resin."""
    k = L / 6.7
    gk = fdm_pick(0.0, 0.3) / k                   # FDM: every part grows 0.3 mm

    class _S:
        def scale(self, v):
            v = (v, v, v) if np.isscalar(v) else v
            return Manifold.sphere(1.0, config.seg(18)).scale(tuple(a + gk for a in v))
    s = _S()
    cran = s.scale((1.5, 1.35, 1.2)).translate((0, 0, 1.25))
    face = Manifold.batch_hull([s.scale((1.2, 1.1, 1.0)).translate((1.0, 0, 1.3)),
                                s.scale((0.75, 0.62, 0.55)).translate((4.4, 0, 0.95))])
    nose = s.scale((0.6, 0.7, 0.5)).translate((4.6, 0, 0.8))
    jaw = Manifold.batch_hull([s.scale((0.9, 1.0, 0.55)).translate((-0.3, 0, 0.55)),
                               s.scale((0.5, 0.45, 0.4)).translate((4.2, 0, 0.42))])
    brows = [s.scale((0.65, 0.55, 0.5)).translate((0.5, sy * 0.95, 2.05)) for sy in (-1, 1)]
    m = U([cran, face, nose, jaw] + brows)
    if not config.FDM:
        cuts = [Manifold.sphere(1.0, 14).scale((0.4, 0.4, 0.35)).translate((0.75, sy * 1.25, 1.55)) for sy in (-1, 1)]
        if L >= 6.0:                                  # nostrils only where the septum stays 0.6 mm thick
            cuts += [Manifold.sphere(1.0, 14).scale((0.35, 0.22, 0.3)).translate((5.0, sy * 0.55, 1.05)) for sy in (-1, 1)]
        m = m - U(cuts)
    m = m.translate((0, 0, -0.2)).scale((k, k, k))
    return m.rotate((0, pitch, 0)).rotate((0, 0, yaw)).translate((x, y, z))


def _blade_t(x, y, z, h, lean, az):
    """Grass blade as the kit's, 1.25 mm thick at the foot in FDM (the kit blade measures under 0.9 mm on
    a slope, where the blades make up much of the surface)."""
    r0, r1 = fdm_pick(0.4, 0.65), fdm_pick(0.36, 0.6)
    return Manifold.cylinder(h, r0, r1, 8).rotate((lean, 0, az)).translate((x, y, z - 0.2))


def _surface_tufts(n, ok, zf, rng, lim, keep=None):
    """n grass tufts on the surface z = zf(x, y), each blade sunk at its own foot; ok(x, y) says where a
    tuft may stand, lim = (x0, x1, y0, y1) bounds the search and keep is a keep-out solid."""
    out, placed = [], 0
    for _ in range(n * 30):
        if placed >= n:
            break
        x, y = rng.uniform(lim[0], lim[1]), rng.uniform(lim[2], lim[3])
        if not ok(x, y):
            continue
        blades = []
        for _ in range(int(rng.integers(4, 7))):
            bx, by = x + rng.uniform(-0.6, 0.6), y + rng.uniform(-0.6, 0.6)
            blades.append(_blade_t(bx, by, zf(bx, by) - 0.15, rng.uniform(1.3, 2.3), rng.uniform(10, 30),
                                   rng.uniform(0, 360)))
        t = U(blades)
        if keep is not None and not (t ^ keep).is_empty():
            continue
        out.append(t)
        placed += 1
    return out


def _stele(x, y, z, w, d, h, rng, motifs=("horse", "eagle")):
    """Dressed standing stone w x d, h tall, set 0.6 mm into the ground, with a rounded head; its front
    (-Y) face carries the reliefs named in motifs (bottom to top) over a cloud scroll, its back a
    cloud scroll."""
    s = Manifold.sphere(1.0, config.seg(20))
    zs = z + h - w * 0.45
    body = box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, z - 0.6, zs)
    head = Manifold.batch_hull([box(x - w / 2, x + w / 2, y - d / 2, y + d / 2, zs - 0.01, zs),
                                s.scale((w * 0.32, d / 2, w * 0.3)).translate((x, y, z + h - w * 0.3))])
    parts = [body, head]
    n = len(motifs)
    span = zs - z - 3.6
    for i, mo in enumerate(motifs):
        zc = z + 3.4 + span * (i + 0.5) / n
        fr = frame((x, y - d / 2, zc), (1, 0, 0), (0, 0, 1))
        parts.append(horse_relief(fr, w - 1.2) if mo == "horse" else eagle_relief(fr, w - 1.0))
    parts.append(cloud_scroll(frame((x, y - d / 2, z + 1.8), (1, 0, 0), (0, 0, 1)), w - 1.0))
    parts.append(cloud_scroll(frame((x, y + d / 2, z + h * 0.55), (-1, 0, 0), (0, 0, 1)), w - 1.0))
    return U(parts)


# ================================================================== #181 Sky Cairn Shrine
def _cairn(rng, z0=GP):
    """Stacked-stone cairn: five rings of rough stones narrowing upward round a cone core; returns
    (cairn, top z)."""
    tiers = ((4.0, 9, 1.6, 0.5), (3.2, 8, 1.5, 2.5), (2.4, 7, 1.35, 4.4), (1.6, 6, 1.2, 6.3), (0.9, 4, 1.05, 8.0))
    parts = [cyl(0, 0, z0 - 0.2, 4.4, 9.4, config.seg(24), r2=0.9)]
    for rr, n, s, dz in tiers:
        ph = rng.uniform(0, 360)
        for i in range(n):
            a = math.radians(ph + 360.0 * i / n)
            parts.append(_rock(rr * math.cos(a), rr * math.sin(a), z0 + dz, s * rng.uniform(0.9, 1.1), rng))
    return U(parts), z0 + 8.8


def _flag_line(p0, p1, sag, n_flags, rng, fw=2.3, fh=2.6):
    """Rope from p0 to p1 sagging sag mm at mid-span with n_flags cloth flags hung along it: each flag a
    rectangular panel square to the rope (no acute corners), tipped alternately 15 degrees either way
    about the rope as if blown."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    rr = fdm_pick(0.65, 0.8)          # rope clearly thicker than the flags, so no face runs tangent to it
    ft = fdm_pick(1.0, 1.3)
    ez = np.array([0.0, 0.0, 1.0])

    def at(t):
        return p0 + (p1 - p0) * t - ez * sag * 4 * t * (1 - t)

    pts = [at(i / 12) for i in range(13)]
    parts = [rod(a, b, rr, 8) for a, b in zip(pts[:-1], pts[1:])] + [Manifold.sphere(rr, 8).translate(tuple(p)) for p in pts[1:-1]]
    for j in range(n_flags):
        t = (j + 1) / (n_flags + 1)
        c = at(t)
        tan = (p1 - p0) - ez * sag * 4 * (1 - 2 * t)
        tan /= np.linalg.norm(tan)
        down = -ez + tan * float(np.dot(ez, tan))
        down /= np.linalg.norm(down)
        sw = math.radians(15.0 if j % 2 else -15.0)
        down = down * math.cos(sw) + np.cross(tan, down) * math.sin(sw)
        nrm = np.cross(tan, down)
        h = fh * rng.uniform(0.9, 1.1)
        corners = [c + tan * a_ + down * b_ + nrm * d_ for a_ in (-fw / 2, fw / 2) for b_ in (-rr * 0.5, h)
                   for d_ in (-ft / 2, ft / 2)]
        parts.append(Manifold.hull_points(np.array(corners)))
    return U(parts)


def _stake(x, y, rng):
    pr = fdm_pick(0.7, 0.8)
    parts = [cyl(x, y, GP - 0.2, pr, 6.8, 12), Manifold.sphere(pr * 1.25, 12).translate((x, y, GP + 6.6))]
    for k in range(3):
        a = math.radians(120 * k + rng.uniform(0, 60))
        parts.append(_rock(x + 1.3 * math.cos(a), y + 1.3 * math.sin(a), GP + 0.2, 1.1, rng))
    return U(parts)


def sky_shrine(seed=181):
    rng = np.random.default_rng(seed)
    hp = G / 2
    z = GP
    cairn, ztop = _cairn(rng)
    # central pole with a collar, a spear tip, a disc and a horsehair tassel at the head
    PR, H = 0.9, 26.0
    pole = U([cyl(0, 0, z, PR, H, 16), cyl(0, 0, z + H - 3.2, PR + 0.35, fdm_pick(0.8, 1.2), 16), pole_head(0, 0, z + H, rng)])
    zk = 19.0                                  # scarf knot on the pole
    parts = [cairn, pole, cyl(0, 0, zk - 0.6, PR + 0.4, fdm_pick(0.9, 1.2), 16)]
    # four scarves tied at the knot: they sag out clear of the stones, then hang steeply into the upper tiers
    bw, bt = fdm_pick(1.5, 1.7), fdm_pick(0.8, 1.25)
    path = ((0.7, 19.0), (1.4, 16.0), (2.0, 13.4), (2.5, 11.6), (2.8, 10.6), (3.0, 9.4), (3.1, 8.0), (3.15, 7.0))
    for adeg in (0.0, 180.0, 250.0, 290.0):              # clear of the flag lines and the skull at the back
        a = math.radians(adeg)
        c, s = math.cos(a), math.sin(a)
        pts = [(c * r, s * r, zz + z - GP) for r, zz in path]
        parts += [band(p, q, bw, bt, (c, s, 1.0)) for p, q in zip(pts[:-1], pts[1:])]
    # four lines of prayer flags from the pole to stakes in the corners
    for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
        d = np.array([sx, sy]) / math.sqrt(2)
        p0 = (0.5 * d[0], 0.5 * d[1], 15.0)
        p1 = (sx * 10.3, sy * 10.3, z + 6.2)
        parts += [_flag_line(p0, p1, 0.8, 3, rng), _stake(sx * 10.3, sy * 10.3, rng)]
    # offering slab in front: two bowls and a horse skull; a second skull on the cairn
    sp = Manifold.sphere(1.0, config.seg(16))
    slab = Manifold.batch_hull([sp.scale((1.0, 1.0, 0.75)).translate((sx * 3.4, sy, z + 0.55))
                                for sx in (-1, 1) for sy in (-6.5, -4.8)])
    zs = z + 1.3
    parts += [slab,
              offering_bowl(-2.6, -5.9, zs - 0.05), offering_bowl(2.6, -5.9, zs - 0.05),
              horse_skull(0.0, -4.2, zs - 0.05, L=3.8, yaw=-90.0),
              horse_skull(0.0, 0.9, ztop - 1.0, L=4.4, yaw=90.0, pitch=14.0)]
    # worn ring path: an annulus trodden 0.3 mm into the grass, with pebbles
    r0, r1 = 7.8, 10.4
    ring = cyl(0, 0, z - 0.3, r1, 1.0, config.seg(64)) - cyl(0, 0, z - 1.0, r0, 2.0, config.seg(64))
    keep = U([cyl(0, 0, -1, 6.4, 40, 32), box(-4.4, 4.4, -7.8, -4.0, -1, 40),
              cyl(0, 0, -1, r1 + 0.4, 40, 48) - cyl(0, 0, -2, r0 - 0.4, 42, 48)]
             + [cyl(sx * 10.3, sy * 10.3, -1, 2.6, 40, 16) for sx in (-1, 1) for sy in (-1, 1)])
    plate = grass_plate(hp, hp, rng, keep, tufts=10, stones=1) - ring
    pebbles = []
    for _ in range(22):
        a, rr = rng.uniform(0, 2 * math.pi), rng.uniform(r0 + 0.5, r1 - 0.5)
        pr = fdm_pick(0.42, 0.55) * rng.uniform(1.0, 1.4)
        pebbles.append(Manifold.sphere(pr, 10).scale((1, 1, 0.7)).translate((rr * math.cos(a), rr * math.sin(a), z - 0.3)))
    return {"base": _clip(U([plate] + pebbles + parts), hp)}


# ================================================================== #182 Sky Shaman's Tent
def _face(x, yf, zf, s=1.0):
    """Carved face on a post face at y = yf (facing -Y): brow ridge, wedge nose, cheek pads, a mouth bar
    and, in resin, eye pits."""
    rh = fdm_pick(0.6, 1.0)                     # brow and mouth bar height
    parts = [box(x - 1.1 * s, x + 1.1 * s, yf - 0.45, yf + 0.3, zf + 0.9 * s, zf + 0.9 * s + rh),
             Manifold.batch_hull([box(x - 0.25 * s, x + 0.25 * s, yf - 0.2, yf + 0.3, zf + 0.9 * s, zf + 1.0 * s),
                                  box(x - 0.55 * s, x + 0.55 * s, yf - 0.85, yf + 0.3, zf - 0.6 * s, zf - 0.5 * s)]),
             box(x - 0.75 * s, x + 0.75 * s, yf - 0.4, yf + 0.3, zf - 1.0 * s - rh, zf - 1.0 * s)]
    for sx in (-1, 1):
        parts.append(Manifold.sphere(1.0, 12).scale((0.45 * s, 0.35, 0.45 * s)).translate((x + sx * 0.85 * s, yf, zf - 0.4 * s)))
    m = U(parts)
    if not config.FDM:
        m = m - U([Manifold.sphere(0.32 * s, 10).translate((x + sx * 0.55 * s, yf - 0.05, zf + 0.45 * s)) for sx in (-1, 1)])
    return m


def _eagle(x, y, z):
    """Carved eagle perched at z: upright body, head with a hooked beak toward -Y, wings raised in a V
    (steeper than 45 degrees) with three primaries each, a tail resting on the perch."""
    s = Manifold.sphere(1.0, config.seg(16))
    wt = fdm_pick(0.8, 1.15)
    parts = [s.scale((1.0, 1.0, 1.7)).translate((x, y, z + 1.6)), s.scale(0.75).translate((x, y - 0.3, z + 3.5)),
             Manifold.batch_hull([s.scale(0.4).translate((x, y - 0.9, z + 3.6)), s.scale(0.3).translate((x, y - 1.4, z + 3.1))])]
    for sx in (-1, 1):
        root, tip = (x + sx * 0.6, y + 0.2, z + 2.5), (x + sx * 3.6, y + 0.5, z + 6.0)
        parts.append(band(root, tip, 2.6, wt, (0, -1, 0)))
        for k, (dx, dz) in enumerate(((0.9, 0.3), (0.6, 1.0), (0.1, 1.4))):
            q = (tip[0] + sx * dx, tip[1], tip[2] + dz)
            parts.append(band((x + sx * (2.6 + 0.3 * k), y + 0.5, z + 4.6 + 0.4 * k), q, fdm_pick(0.9, 1.25), wt, (0, -1, 0)))
    parts.append(band((x, y + 0.6, z + 1.2), (x, y + 1.6, z + 0.2), 1.8, wt, (0, 1, 1)))
    return U(parts)


def _spirit_post(x, y, h, rng):
    """Carved spirit post facing -Y: octagonal post on a ring of stones, two carved faces between turned
    bands, a ribbon tie with three ribbons laid down the post, and an eagle on a perch disc on top."""
    z = GP
    pr = fdm_pick(1.3, 1.4)
    ap = pr * math.cos(math.radians(22.5))
    parts = [Manifold.cylinder(h, pr, pr, 8).rotate((0, 0, 22.5)).translate((x, y, z - 0.2))]
    zt = z + h - 0.2
    zf1, zf2 = zt - 4.2, zt - 11.0
    parts += [_face(x, y - ap, zf1), _face(x, y - ap, zf2, 0.8)]
    for zb in (zf1 + 2.3, zf1 - 2.4, zf2 - 2.1):
        parts.append(cyl(x, y, zb, pr + 0.3, fdm_pick(0.7, 1.0), 16))
    zr = z + 7.4
    parts.append(cyl(x, y, zr, pr + 0.3, fdm_pick(0.8, 1.0), 16))
    rw, rt = fdm_pick(0.9, 1.2), fdm_pick(0.6, 1.1)
    for k, a in enumerate((-130.0, -50.0, 60.0)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        pts = [(x + c * (ap + 0.1) - s * 0.3 * math.sin(i * 1.3 + k), y + s * (ap + 0.1) + c * 0.3 * math.sin(i * 1.3 + k),
                zr + 0.2 - i * 1.1) for i in range(5)]
        parts += [band(p, q, rw, rt, (c, s, 0.0)) for p, q in zip(pts[:-1], pts[1:])]
    parts += [cyl(x, y, zt - 0.1, pr + 0.4, 0.8, 16), _eagle(x, y, zt + 0.6)]
    for k in range(6):
        a = math.radians(60 * k + rng.uniform(0, 30))
        parts.append(_rock(x + (pr + 0.7) * math.cos(a), y + (pr + 0.7) * math.sin(a), z + 0.2, 1.1, rng))
    return U(parts)


def _smoke_altar(z, rng):
    """Stone altar under the crown ring: a stepped block with a cloud scroll on each face, a censer with
    embers, juniper bundles at the corners and a smoke column twisting up from the censer."""
    parts = [box(-3.2, 3.2, -3.2, 3.2, z - 0.1, z + 1.2), box(-2.6, 2.6, -2.6, 2.6, z + 1.1, z + 4.4),
             box(-3.0, 3.0, -3.0, 3.0, z + 4.3, z + 5.2)]
    for o, u in (((0, -2.6), (1, 0)), ((2.6, 0), (0, 1)), ((0, 2.6), (-1, 0)), ((-2.6, 0), (0, -1))):
        parts.append(cloud_scroll(frame((o[0], o[1], z + 2.75), (u[0], u[1], 0), (0, 0, 1)), 4.0, turns=fdm_pick(1.0, 0.7)))
    zt = z + 5.2
    parts.append(cyl(0, 0, zt - 0.1, 1.0, 0.5, 16))
    parts.append(bowl(0, 0, zt + 0.35, 1.9, 1.4))
    for k in range(5):
        a = 2 * math.pi * k / 5
        parts.append(Manifold.sphere(0.55, 10).translate((0.8 * math.cos(a), 0.8 * math.sin(a), zt + fdm_pick(1.2, 2.0))))
    br = fdm_pick(0.45, 0.55)
    for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1)):            # juniper bundles tied in the middle
        p, q = (sx * 2.4, sy * 1.2, zt + br), (sx * 1.2, sy * 2.4, zt + br)
        parts += [rod(p, q, br * 1.3, 10), cyl(sx * 1.8, sy * 1.8, zt, br * 1.6, br * 2.2, 10)]
    # smoke column: a hull chain of growing puffs winding up from the censer
    pts = []
    n = 14
    for i in range(n + 1):
        t = i / n
        r = 0.9 + 1.3 * t
        pts.append(((1.0 * t + 0.2) * math.sin(4.2 * t * math.pi), (1.0 * t + 0.2) * math.cos(4.2 * t * math.pi),
                    zt + 1.4 + t * 21.0, r))
    sp = Manifold.sphere(1.0, config.seg(16))
    for (x0, y0, z0, r0), (x1, y1, z1, r1) in zip(pts[:-1], pts[1:]):
        parts.append(Manifold.batch_hull([sp.scale(r0).translate((x0, y0, z0)), sp.scale(r1).translate((x1, y1, z1))]))
    for i in (4, 8, 11):                                          # side puffs
        x0, y0, z0, r0 = pts[i]
        a = rng.uniform(0, 2 * math.pi)
        parts.append(sp.scale(r0 * 0.7).translate((x0 + r0 * 0.8 * math.cos(a), y0 + r0 * 0.8 * math.sin(a), z0 + 0.4)))
    return U(parts)


def _drum_stand(x, y, yaw):
    """Shaman's frame drum standing in a wooden stand: hide head on the front with a raised border and an
    eagle, knobs round the frame, a cross grip behind; two uprights on feet hold it by pegs over a
    cradle block, and the padded beater lies in front. Built facing -Y, turned by yaw."""
    z = GP
    R_, d_ = 5.0, 1.8
    zc = z + 7.0
    sg = config.seg(48)
    fr = fdm_pick(0.7, 1.0)
    ht = fdm_pick(0.6, 1.0)
    parts = [cyl_y(0, zc, R_, -d_ / 2, d_ / 2, sg) - cyl_y(0, zc, R_ - fr, -d_, d_, sg),
             cyl_y(0, zc, R_ - 0.2, -d_ / 2, -d_ / 2 + ht, sg)]
    parts.append(eagle_relief(frame((0, -d_ / 2, zc + 0.4), (1, 0, 0), (0, 0, 1)), 5.4))
    ring = Manifold.revolve(CrossSection.circle(fdm_pick(0.3, 0.5), 10).translate((R_ - 1.1, 0)), sg)
    parts.append(ring.rotate((90, 0, 0)).translate((0, -d_ / 2, zc)))
    for k in range(10):
        a = 2 * math.pi * (k + 0.5) / 10
        parts.append(Manifold.sphere(0.5, 10).translate((R_ * math.cos(a), 0.0, zc + R_ * math.sin(a))))
    gr = fdm_pick(0.4, 0.55)
    ri_ = R_ - fr + 0.2
    parts += [rod((-ri_, 0.3, zc), (ri_, 0.3, zc), gr, 10), rod((0, 0.3, zc - ri_), (0, 0.3, zc + ri_), gr, 10),
              Manifold.sphere(gr * 2.0, 12).translate((0, 0.3, zc))]
    ux = R_ + 0.8
    for sx in (-1, 1):
        parts += [box(sx * ux - 0.6, sx * ux + 0.6, -0.6, 0.6, z - 0.1, zc + 1.8),
                  Manifold.sphere(0.85, 12).translate((sx * ux, 0, zc + 2.0)),
                  box(sx * ux - 0.6, sx * ux + 0.6, -2.4, 2.4, z - 0.1, z + 0.9),
                  cyl_x(0, zc, fdm_pick(0.5, 0.6), min(sx * (R_ - 0.4), sx * ux), max(sx * (R_ - 0.4), sx * ux), 12)]
    parts += [box(-ux, ux, -0.5, 0.5, z - 0.1, z + 1.1), box(-1.2, 1.2, -0.7, 0.7, z + 1.0, zc - R_ + 0.4)]
    br = fdm_pick(0.45, 0.55)
    parts += [rod((-2.6, -3.4, z + br - 0.1), (1.6, -4.2, z + br - 0.1), br, 10),
              Manifold.sphere(1.0, 14).scale((1.1, 0.9, 0.75)).translate((2.3, -4.35, z + 0.6))]
    return U(parts).rotate((0, 0, yaw)).translate((x, y, 0))


def _robe_post(x, y, yaw):
    """Shaman's mirror robe on a post with the antlered headdress on top, facing -Y before yaw: a flared
    robe to the floor with a belt, sleeves hanging along its sides, fringe strips at the hem, long
    ribbons down the back and round mirrors with a boss front and back; on top a head form wearing a
    round cap with a brim, a fringe veil over the face and two branching iron antlers."""
    z = GP
    pr = fdm_pick(0.8, 0.9)
    parts = [cyl(0, 0, z - 0.1, pr, 19.4, 16), box(-5.4, 5.4, -0.55, 0.55, z + 15.6, z + 16.6)]
    top, bot = (3.8, 1.2, 15.6, 16.1), (5.0, 2.4, -0.1, 0.4)

    def robe_box(g=0.0):
        return Manifold.batch_hull([box(-top[0] - g, top[0] + g, -top[1] - g, top[1] + g, z + top[2], z + top[3]),
                                    box(-bot[0] - g, bot[0] + g, -bot[1] - g, bot[1] + g, z + bot[2], z + bot[3])])

    def yf(h):                       # front face y and half-width at height h above the floor
        f = (h - 0.4) / 15.2
        return -2.4 + 1.2 * f, 5.0 - 1.2 * f

    parts.append(robe_box())
    parts.append(robe_box(0.35) ^ box(-9, 9, -9, 9, z + 7.6, z + 8.6))                       # belt
    parts.append(cyl(0, 0, z + 15.8, 1.8, 0.9, 16))                                          # collar
    for sx in (-1, 1):                                                                       # sleeves
        parts += [rod((sx * 4.4, 0, z + 15.9), (sx * 4.9, -0.2, z + 8.4), 1.0, 14),
                  Manifold.sphere(1.15, 14).scale((1, 1, 0.6)).translate((sx * 4.9, -0.2, z + 8.4))]
    sw, st = fdm_pick(0.4, 0.5), fdm_pick(0.45, 0.55)
    y0, _ = yf(0.0)
    y4, _ = yf(4.0)
    for xk in np.linspace(-3.9, 3.9, 7):                                                     # hem fringe, front
        parts.append(Manifold.batch_hull([box(xk - sw, xk + sw, y0 - st, y0 + 0.3, z - 0.1, z + 0.3),
                                          box(xk - sw, xk + sw, y4 - st, y4 + 0.3, z + 3.6, z + 4.0)]))
    y8, _ = yf(8.0)
    for xk in np.linspace(-3.4, 3.4, 6):                                                     # back ribbons
        parts.append(Manifold.batch_hull([box(xk - sw, xk + sw, -y0 - 0.3, -y0 + st, z - 0.1, z + 0.3),
                                          box(xk - sw, xk + sw, -y8 - 0.3, -y8 + st, z + 7.4, z + 7.8)]))
    mt = fdm_pick(0.45, 0.6)
    for mx, mh, mr, side in ((0.0, 12.0, 1.4, -1), (-2.3, 9.8, 0.9, -1), (2.3, 9.8, 0.9, -1), (-1.8, 5.4, 0.9, -1),
                             (1.8, 5.4, 0.9, -1), (0.0, 12.0, 1.6, 1), (-2.2, 10.6, 0.9, 1), (2.2, 10.6, 0.9, 1)):
        fy = yf(mh)[0] * -side                    # face y: negative in front, positive at the back
        y_out = fy + side * mt
        parts.append(cyl_y(mx, z + mh, mr, min(fy - side * 0.4, y_out), max(fy - side * 0.4, y_out), 24))
        parts.append(Manifold.sphere(fdm_pick(0.35, 0.5), 10).translate((mx, y_out, z + mh)))
    # headdress: head form, cap with brim, fringe veil and antlers
    s = Manifold.sphere(1.0, config.seg(20))
    zh = z + 18.4
    parts += [s.scale((1.5, 1.5, 1.7)).translate((0, 0, zh)),
              s.scale((1.75, 1.75, 1.3)).translate((0, 0, zh + 0.8)) ^ box(-3, 3, -3, 3, zh + 0.5, zh + 3),
              cyl(0, 0, zh + 0.2, 1.9, 0.6, 24)]
    vw, vt = fdm_pick(0.32, 0.6), fdm_pick(0.6, 1.1)
    for a in np.linspace(-150.0, -30.0, 6):
        c, sn = math.cos(math.radians(a)), math.sin(math.radians(a))
        rr = 2.0
        parts.append(box(-vw, vw, -vt / 2, vt / 2, z + 16.4, zh + 0.5).rotate((0, 0, a + 90)).translate((c * rr, sn * rr, 0)))
    ar = config.r_haft(0.45)
    for sx in (-1, 1):
        beam = [(sx * 0.8, 0.0, zh + 1.8), (sx * 2.2, 0.3, zh + 4.0), (sx * 3.2, 0.5, zh + 6.4), (sx * 3.6, 0.4, zh + 8.2)]
        parts += [rod(p, q, ar, 10) for p, q in zip(beam[:-1], beam[1:])] + [Manifold.sphere(ar, 10).translate(p) for p in beam[1:]]
        for p in beam[1:]:
            q = (p[0] + sx * 0.3, p[1] - 0.9, p[2] + 1.6)
            parts += [rod(p, q, ar, 10), Manifold.sphere(ar, 10).translate(q)]
    return U(parts).rotate((0, 0, yaw)).translate((x, y, 0))


def _doll(a_deg, ri, zc):
    """Felt spirit doll hung on the lattice at azimuth a_deg: cone body, head with a peaked hat, arms and
    a cord to the lattice head band; its back reaches into the felt wall."""
    rd = ri - 0.65
    br = fdm_pick(0.35, 0.5)
    parts = [cyl(0, 0, -1.8, 0.95, 2.6, 16, r2=0.55), Manifold.sphere(0.7, 14).translate((0, 0, 1.4)),
             Manifold.cylinder(1.1, 0.75, fdm_pick(0.15, 0.4), 12).translate((0, 0, 1.9)), cyl(0, 0, 1.75, 0.85, 0.35, 16)]
    for sy in (-1, 1):
        parts.append(rod((-0.1, sy * 0.5, 0.4), (-0.3, sy * 1.3, -0.7), br, 8))
    parts.append(rod((0.1, 0, 2.6), (0.6, 0, 4.2), br, 8))
    c, s = math.cos(math.radians(a_deg)), math.sin(math.radians(a_deg))
    return U(parts).rotate((0, 0, a_deg)).translate((rd * c, rd * s, zc))


@make_room(("base", "roof"))
def shaman_tent(seed=182):
    rng = np.random.default_rng(seed)
    hp = G
    cy = 2.6                                     # tent centre moved back to leave room at the door
    R, hw, dw, dh = 19.6, 33.5, 12.0, 30.2
    ri, zt = R - T, GP + hw
    wall, _ = tent_wall(R, hw, dw, dh, rng, seams=6, bands=(0.22, 0.52, 0.82))
    z = GP

    def aim(px, py):
        return math.degrees(math.atan2(-px, py))     # yaw that turns a -Y front toward the tent centre

    inside = [_smoke_altar(z, rng),
              _drum_stand(-8.6, 6.9, aim(-8.6, 6.9)),
              _robe_post(8.6, 6.9, aim(8.6, 6.9)),
              chest(0, 13.0, z, 7.0, 3.4, 4.4, motif="cloud"),
              offering_bowl(-1.6, 13.0, z + 4.85, 0.9, 0.7), offering_bowl(1.4, 13.2, z + 4.85, 0.8, 0.7),
              bedroll(-13.0, -4.0, z - 0.25, 7.0, r=1.3, ang=90.0),                  # sunk: not tangent to the floor
              felt_rug(-4.0, 4.0, -13.0, -4.6, z)]
    inside += [_doll(a, ri, zt - 6.0) for a in (65.0, 80.0, 100.0, 115.0, 205.0, 335.0)]
    tent = U([wall] + inside).translate((0, cy, 0))
    yp = cy - R - 4.4
    outside = [_spirit_post(-10.4, yp, 20.0, rng), _spirit_post(10.4, yp, 20.0, rng)]
    keep = U([cyl(0, cy, -1, R + 1.0, 60, config.seg(64)), box(-dw / 2 - 2.5, dw / 2 + 2.5, -G, cy - R + 2, -1, 60),
              cyl(-10.4, yp, -1, 3.4, 60, 16), cyl(10.4, yp, -1, 3.4, 60, 16)])
    plate = grass_plate(hp, hp, rng, keep, tufts=14, stones=3,
                        trampled=[(0.0, -22.4, 5.4, 2.2), (-20.5, 19.5, 3.0, 3.0)],
                        prints=[(17.0, -24.0, 24.0, -17.0), (-24.0, 12.0, -17.5, 24.0)])
    base = _clip(U([plate, tent] + outside), hp)
    prof = roof_profile(ri, zt, 5.2, (56.0, 45.0))
    roof, _, _ = felt_roof(ri, R, zt, prof, t=2.0, eave=1.4, ropes=8, poles=20, scrolls=6)
    return {"base": base, "roof": _clip(roof.translate((0, cy, 0)), hp)}


# ================================================================== #183 Chieftain's Burial Mound
RM, HM = 31.0, 23.0          # mound foot radius and height above the plate
ZC = 11.0                    # top of the chamber walls: the lower mound's recess floor and the top's underside
CX, CY = 14.0, 9.5           # chamber clear half-sizes
LR = 1.0                     # lining log radius
FZ = GP + 0.5                # chamber floor (plank top)
TY, TW = -3.0, 2.8           # robber's tunnel centre line (y) and half-width


def _zm(r):
    """Mound surface height at radius r."""
    return GP + HM * max(0.0, 1.0 - (r / RM) ** 2)


R1 = RM * math.sqrt(1.0 - (ZC + 2.4 - GP) / HM)   # radius of the recess (top rim 2.4 mm tall)


def _mound_profile(r_a, r_b, n=40):
    return [(r_a + (r_b - r_a) * i / n, _zm(r_a + (r_b - r_a) * i / n)) for i in range(n + 1)]


def _lining():
    """Log lining of the chamber: four courses of round logs on each wall, crossing at the corners, a
    wall plate on top and a post in each corner. The logs sink 0.3 mm into the pit wall and the floor
    and overlap each other by 0.15 mm, so no face touches another tangentially and no void is sealed
    behind them."""
    parts = []
    xo, yo = CX + 2 * LR - 0.3, CY + 2 * LR - 0.3
    for k in range(4):
        zc = FZ + LR - 0.3 + 1.85 * LR * k
        for sy in (-1, 1):
            parts.append(cyl_x(sy * yo, zc, LR, -xo - LR - 0.3, xo + LR + 0.3, config.seg(16)))
        for sx in (-1, 1):
            parts.append(cyl_y(sx * xo, zc, LR, -yo - LR - 0.3, yo + LR + 0.3, config.seg(16)))
    P, Q = CX + 2 * LR, CY + 2 * LR
    parts.append(box(-P - 0.1, P + 0.1, -Q - 0.1, Q + 0.1, ZC - 1.4, ZC) - box(-CX + 0.2, CX - 0.2, -CY + 0.2, CY - 0.2, 0, 20))
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(cyl(sx * (CX - 0.3), sy * (CY - 0.3), FZ - 0.1, 1.1, ZC - FZ - 0.05, 12))
    return U(parts)


def _floor():
    m = box(-CX - 2 * LR - 0.1, CX + 2 * LR + 0.1, -CY - 2 * LR - 0.1, CY + 2 * LR + 0.1, GP - 0.1, FZ)
    if not config.FDM:
        m = m - U([box(-CX, CX, y - 0.15, y + 0.15, FZ - 0.25, FZ + 1) for y in np.arange(-CY + 2.4, CY - 1.0, 2.4)])
    return m


def _coffin(cy_):
    """Coffin hewn from a trunk (oval section), its top sawn flat and hollowed to a trough with upright
    sides and a flat floor, three iron straps and a cloud scroll on each end; returns (coffin, inner
    floor z)."""
    L = 13.0
    r, zc = fdm_pick(3.0, 3.2), FZ + 2.6
    ztop = FZ + 3.6
    f1 = FZ + 1.0

    def trunk(rr, x0, x1):
        return cyl_x(0.0, 0.0, rr, x0, x1, config.seg(40)).scale((1.0, 1.25, 1.0)).translate((0, cy_, zc))

    clip = box(-L - 1, L + 1, cy_ - 5, cy_ + 5, FZ - 0.1, ztop)
    inner = box(-L + 1.0, L - 1.0, cy_ - 2.4, cy_ + 2.4, f1, ztop + 1)
    parts = [(trunk(r, -L, L) ^ clip) - inner]
    for xs in (-8.0, 0.0, 8.0):
        parts.append((trunk(r + 0.3, xs - 0.4, xs + 0.4) ^ clip) - inner)
    for sx in (-1, 1):
        parts.append(cloud_scroll(frame((sx * L, cy_, FZ + 1.6), (0, sx, 0), (0, 0, 1)), 3.6, turns=fdm_pick(1.0, 0.7)))
    return U(parts), f1


def _skeleton(cy_, f1):
    """The chief lying in the coffin, head toward -X: skull with jaw and eye sockets (resin), spine,
    five rib pairs and a sternum, pelvis, arms along the sides and legs, a gold torc at the neck and a
    sword laid on the chest."""
    br = fdm_pick(0.42, 0.55)
    zb = f1 + 0.3
    s = Manifold.sphere(1.0, config.seg(16))
    parts = [s.scale((1.45, 1.25, 1.1)).translate((-10.0, cy_, f1 + 1.0)),
             s.scale((0.8, 0.9, 0.55)).translate((-11.0, cy_, f1 + 0.5))]
    if not config.FDM:
        parts[0] = parts[0] - U([s.scale(0.38).translate((-10.9, cy_ + sy * 0.5, f1 + 1.8)) for sy in (-1, 1)])
    parts.append(rod((-8.8, cy_, zb), (-0.6, cy_, zb), br, 10))
    for x, rr in ((-7.4, 1.35), (-6.3, 1.5), (-5.2, 1.55), (-4.1, 1.45), (-3.0, 1.25)):
        arc = Manifold.revolve(CrossSection.circle(br, 8).translate((rr, 0)), config.seg(20), 180.0)
        parts.append(arc.rotate((90, 0, 0)).rotate((0, 0, 90)).scale((1, 1, 0.75)).translate((x, cy_, zb)))
    parts.append(rod((-7.6, cy_, zb + 1.3), (-4.2, cy_, zb + 1.2), br, 10))
    parts.append(Manifold.batch_hull([s.scale((0.9, 0.8, 0.5)).translate((-0.6, cy_ + sy * 0.9, zb + 0.2)) for sy in (-1, 1)]))
    for sy in (-1, 1):
        sh, el, wr = (-7.9, cy_ + sy * 1.45, zb + 0.1), (-3.6, cy_ + sy * 1.5, zb + 0.1), (0.2, cy_ + sy * 1.1, zb + 0.1)
        hip, kn, an = (0.0, cy_ + sy * 0.8, zb + 0.1), (4.8, cy_ + sy * 0.8, zb + 0.1), (9.4, cy_ + sy * 0.7, zb + 0.1)
        for a, b in ((sh, el), (el, wr), (hip, kn), (kn, an)):
            parts.append(rod(a, b, br, 10))
        parts += [s.scale(br * 1.35).translate(p) for p in (sh, el, kn)]
        parts.append(Manifold.batch_hull([s.scale((0.4, 0.45, 0.3)).translate(an),
                                          s.scale((0.5, 0.55, 0.3)).translate((10.6, an[1], zb))]))
    torc = Manifold.revolve(CrossSection.circle(fdm_pick(0.35, 0.5), 10).translate((1.25, 0)), config.seg(24))
    parts.append(torc.rotate((0, 90, 0)).translate((-8.7, cy_, f1 + 0.7)))
    parts += [s.scale(0.55).translate((-8.7, cy_ + sy * 0.5, f1 + 1.9)) for sy in (-1, 1)]
    # sword on the chest: blade from the sternum to the knees, cross guard, grip and pommel
    bt = fdm_pick(0.6, 1.0)
    za, zb_ = zb + 1.85, zb + 0.6
    blade = Manifold.batch_hull([box(-5.6, -5.5, cy_ - 0.5, cy_ + 0.5, za - bt / 2, za + bt / 2),
                                 box(4.8, 4.9, cy_ - fdm_pick(0.2, 0.5), cy_ + fdm_pick(0.2, 0.5), zb_ - bt / 2, zb_ + bt / 2)])
    parts += [blade, box(-6.0, -5.5, cy_ - 1.3, cy_ + 1.3, za - 0.45, za + 0.45),
              rod((-8.0, cy_, za + 0.2), (-6.0, cy_, za), 0.5, 10), Manifold.sphere(0.75, 12).translate((-8.2, cy_, za + 0.2))]
    return U(parts)


def _cauldron(x, y, z):
    """Bronze cauldron on a hollow conical foot with two upright loop handles."""
    sg = config.seg(32)
    parts = [cyl(x, y, z - 0.1, 1.4, 1.6, sg, r2=0.8)]
    body = Manifold.sphere(1.0, sg).scale((2.2, 2.2, 1.9)).translate((x, y, z + 3.0)) ^ box(x - 3, x + 3, y - 3, y + 3, z, z + 4.2)
    if not config.FDM:
        body = body - (Manifold.sphere(1.0, sg).scale((1.7, 1.7, 1.5)).translate((x, y, z + 3.2)) ^ box(x - 3, x + 3, y - 3, y + 3, z + 2.2, z + 6))
    parts.append(body)
    parts.append(cyl(x, y, z + 3.9, 2.0, 0.4, sg) - cyl(x, y, z + 3.0, fdm_pick(1.7, 1.2), 2, sg))
    hr = fdm_pick(0.4, 0.55)
    for sx in (-1, 1):
        h = Manifold.revolve(CrossSection.circle(hr, 8).translate((0.9, 0)), 16, 180.0).rotate((90, 0, 0))
        parts.append(h.translate((x + sx * 1.3, y, z + 4.1)))
    return U(parts)


def _spear(foot, top):
    foot, top = np.asarray(foot, float), np.asarray(top, float)
    d = (top - foot) / np.linalg.norm(top - foot)
    r = config.r_haft(0.45)
    tip = top + d * 2.4
    s = Manifold.sphere(1.0, 10)
    blade = Manifold.batch_hull([s.scale(0.75).translate(tuple(top + d * 0.6)), s.scale(fdm_pick(0.2, 0.5)).translate(tuple(tip))])
    return U([rod(foot, top, r, 10), blade, Manifold.sphere(r * 1.4, 10).translate(tuple(top))])


def _heap(x, y, z, rx, ry, h, rng, n=6):
    """Lumpy earth heap with clods and pebbles."""
    sp = Manifold.sphere(1.0, config.seg(24))
    parts = [sp.scale((rx, ry, h)).translate((x, y, z - 0.1)) ^ box(x - rx - 1, x + rx + 1, y - ry - 1, y + ry + 1, z - 0.1, z + h + 1)]
    for _ in range(n):
        a = rng.uniform(0, 2 * math.pi)
        f = rng.uniform(0.3, 0.8)
        px, py = x + rx * f * math.cos(a), y + ry * f * math.sin(a)
        pz = z - 0.1 + h * math.sqrt(max(0.0, 1 - f * f)) - 0.4
        parts.append(_rock(px, py, pz, rng.uniform(0.9, 1.3), rng, flat=0.8))
    return U(parts)


def _spade(x, y, z, yaw, tilt=22.0):
    """Spade stuck in the ground at (x, y, z): blade buried 1.6 mm, haft and a T grip."""
    t = fdm_pick(0.6, 1.0)
    hr = config.r_haft(fdm_pick(0.45, 0.6))
    parts = [box(-1.1, 1.1, -t / 2, t / 2, -1.6, 2.0), cyl(0, 0, 1.8, hr, 9.0, 10), box(-1.2, 1.2, -0.5, 0.5, 10.6, 11.6)]
    return U(parts).rotate((tilt, 0, 0)).rotate((0, 0, yaw)).translate((x, y, z))


def _standing_stone(x, y, h, yaw, rng):
    """Rough standing stone h mm high with a slight lean, set 0.6 mm into the plate."""
    s = Manifold.sphere(1.0, config.seg(20))
    lean = rng.uniform(-0.7, 0.7, 2)
    a, b = rng.uniform(2.0, 2.4), rng.uniform(1.3, 1.6)
    secs = [s.scale((a * k, b * k, 1.4)).translate((lean[0] * f, lean[1] * f, GP - 0.6 + 1.4 + f * (h - 2.8)))
            for f, k in ((0.0, 1.0), (0.45, 0.92), (0.85, 0.75))]
    secs.append(s.scale((a * 0.5, b * 0.55, 1.0)).translate((lean[0], lean[1], GP + h - 1.5)))
    return Manifold.batch_hull(secs).rotate((0, 0, yaw)).translate((x, y, 0))


def burial_mound(seed=183):
    rng = np.random.default_rng(seed)
    hp = 1.5 * G
    z = GP
    sg = config.seg(128)
    g = lip_gap()
    # lower mound: grass bank from the foot to the recess rim, a 1 mm land, the recess floor at ZC
    land = R1 + 1.0
    prof = [(0.0, z - 0.1), (RM, z - 0.1)] + _mound_profile(RM, land)[1:] + [(R1, _zm(land)), (R1, ZC), (0.0, ZC)]
    lower = Manifold.revolve(CrossSection([prof]), sg)
    # chamber pit, robber's tunnel (arched, under the recess floor) and the open trench outside
    pit = box(-CX - 2 * LR, CX + 2 * LR, -CY - 2 * LR, CY + 2 * LR, FZ - 0.05, ZC + 5)
    x_t0, x_m = CX - 0.5, 24.0
    tunnel = U([box(x_t0, x_m + 0.6, TY - TW, TY + TW, z, z + 3.8), cyl_x(TY, z + 3.8, TW, x_t0, x_m + 0.6, config.seg(32))])
    trench = Manifold.batch_hull([box(x_m, 33.0, TY - TW - 0.2, TY + TW + 0.2, z, z + 0.1),
                                  box(x_m, 33.0, TY - TW - 1.4, TY + TW + 1.4, ZC + 2, ZC + 2.1)])
    lower = lower - pit
    lower = U([lower, _lining(), _floor()]) - tunnel - trench
    # kerb of small stones at the mound foot, gapped at the trench
    kerb = []
    for k in range(40):
        a = 2 * math.pi * (k + 0.5) / 40
        px, py = (RM - 0.4) * math.cos(a), (RM - 0.4) * math.sin(a)
        if px > 20 and abs(py - TY) < TW + 3.0:
            continue
        kerb.append(_rock(px, py, z + 0.3, rng.uniform(1.0, 1.3), rng, flat=0.8))
    # tunnel mouth: two props and a lintel, an earth slump half blocking it; spoil heaps outside
    pr = fdm_pick(0.75, 0.8)
    mouth = [cyl(x_m + 0.5, TY + sy * (TW + 0.5), z - 0.1, pr, 7.6, 12) for sy in (-1, 1)]
    mouth.append(cyl_y(x_m + 0.4, z + 7.9, 0.85, TY - TW - 1.6, TY + TW + 1.6, 12))
    mouth.append(_heap(x_m + 1.8, TY, z, 2.2, TW + 0.2, 3.0, rng, n=3))
    spoil = [_heap(33.0, -10.0, z, 3.6, 3.0, 4.0, rng), _heap(32.5, 5.2, z, 3.0, 2.6, 3.0, rng),
             _spade(33.6, -9.6, z + 3.4, 70.0), basket(30.0, 9.8, z - 0.1, 1.6, 1.8)]
    # inside the chamber
    cy_ = 3.6
    coffin, f1 = _coffin(cy_)
    goods = [coffin, _skeleton(cy_, f1)]
    lid = box(-12.8, -3.6, -5.0, -0.6, FZ - 0.1, FZ + 1.2)
    if not config.FDM:
        lid = lid - U([box(-12.2, -4.2, y - 0.15, y + 0.15, FZ + 0.95, FZ + 2) for y in (-3.6, -2.0)])
    lid = lid - Manifold.batch_hull([box(-3.6, -3.5, -5.1, -5.0, FZ - 1, FZ + 3), box(-5.0, -4.9, -2.9, -2.8, FZ - 1, FZ + 3),
                                     box(-3.6, -3.5, -0.6, -0.5, FZ - 1, FZ + 3)])
    goods += [lid, horse_skull(-8.6, -2.8, FZ + 1.15, L=4.4, yaw=0.0),
              saddle(-9.4, -7.35, FZ, ang=0.0, s_=0.55),
              _cauldron(-1.6, -6.8, FZ),
              bowl(-1.2, -1.8, FZ, 0.9, 0.8), bowl(1.4, -2.6, FZ, 0.8, 0.7),
              chest(4.6, -6.8, FZ, 6.0, 3.4, 3.8, motif="horse"),
              bow((4.6, -6.6, FZ + 3.8 + 0.5 + fdm_pick(0.45, 0.55) * 0.6), (1, 0, 0), (0, 1, 0), L=6.6),   # sunk: not tangent to the lid
              quiver(9.4, -7.4, FZ, L=6.0, lean=(14.0, 0.0, 0.0)),
              horse_skull(11.8, -8.2, FZ, L=4.4, yaw=180.0),
              _spear((-12.4, -7.8, FZ - 0.1), (-13.4, -5.2, ZC - 3.4)), _spear((-12.2, -5.6, FZ - 0.1), (-13.4, -3.0, ZC - 3.8)),
              _heap(12.6, TY, FZ, 2.4, 2.8, 2.0, rng, n=3),
              rod((13.4, TY - 2.6, FZ + 1.9), (10.2, TY + 1.4, FZ + 0.6), LR * 0.9, 12)]
    # ring of standing stones: a carved stele at the front, a toppled stone where the trench comes out
    stones = []
    RS = 34.6
    for k in range(12):
        az = -90.0 + 30.0 * k
        if abs(((az + 180) % 360) - 180) < 1:
            continue
        a = math.radians(az)
        px, py = RS * math.cos(a), RS * math.sin(a)
        if k == 0:
            stones.append(_stele(px, py, z, 5.4, 2.0, 16.0, rng))
            stones += [offering_bowl(px - 4.0, py - 0.6, z, 0.9, 0.7), offering_bowl(px + 3.9, py - 0.3, z, 0.8, 0.6)]
        else:
            stones.append(_standing_stone(px, py, float(rng.uniform(9.0, 13.0)), az + 90.0, rng))
    top_ = Manifold.sphere(1.0, config.seg(20)).scale((1.6, 4.4, 1.2))
    stones.append(Manifold.batch_hull([top_.translate((35.6, -2.8, z + 0.6)), top_.scale((0.85, 0.9, 0.9)).translate((35.4, -1.2, z + 0.7))]))
    # grass: plate, bank tufts
    keep = U([cyl(0, 0, -1, RM + 1.4, 60, 64), box(x_m - 1, 38.1, TY - 6.0, TY + 6.0, -1, 60),
              cyl(33.0, -10.0, -1, 4.6, 60, 24), cyl(32.5, 5.2, -1, 3.8, 60, 24), cyl(30.0, 9.8, -1, 2.4, 60, 16)]
             + [cyl(RS * math.cos(math.radians(-90 + 30 * k)), RS * math.sin(math.radians(-90 + 30 * k)), -1, 3.2, 60, 16)
                for k in range(12)] + [box(-5.2, 5.2, -38.1, -31.0, -1, 60)])
    plate = grass_plate(hp, hp, rng, keep, tufts=26, stones=5,
                        trampled=[(36.0, -1.0, 2.0, 4.0)],
                        prints=[(-36.0, -27.0, -27.0, -36.0), (26.0, 36.0, 36.0, 26.0), (-36.0, 27.0, -28.0, 35.5)])

    def zf(x, y):
        return _zm(math.hypot(x, y))

    def on_bank(x, y):
        r = math.hypot(x, y)
        return land + 0.6 < r < RM - 2.0 and not (x > 20 and abs(y - TY) < TW + 2.6)

    bank_tufts = _surface_tufts(56, on_bank, zf, rng, (-RM, RM, -RM, RM))
    for k in range(8):                                                   # stones sunk in the bank
        a = math.radians(22.5 + 45 * k + rng.uniform(-12, 12))
        rr = rng.uniform(land + 1.5, RM - 3.0)
        px, py = rr * math.cos(a), rr * math.sin(a)
        if not (px > 20 and abs(py - TY) < TW + 3.0):
            bank_tufts.append(_rock(px, py, _zm(rr) - 0.25, rng.uniform(1.1, 1.5), rng, flat=0.6))
    # packed stone layer on the recess floor round the chamber mouth; the top has matching pockets
    packed, pockets = [], []
    cen = []
    for _ in range(900):
        px, py = rng.uniform(-R1, R1), rng.uniform(-R1, R1)
        rx, ry, ang = rng.uniform(1.3, 1.8), rng.uniform(1.0, 1.4), rng.uniform(0, 180)
        if math.hypot(px, py) + rx > R1 - 1.2:
            continue
        if abs(px) < CX + 2 * LR + 0.9 + rx and abs(py) < CY + 2 * LR + 0.9 + rx:
            continue
        if any(math.hypot(px - qx, py - qy) < 3.0 for qx, qy in cen):
            continue
        cen.append((px, py))
        hz = fdm_pick(0.6, 0.7)
        packed.append(Manifold.sphere(1.0, config.seg(16)).scale((rx, ry, hz)).rotate((0, 0, ang)).translate((px, py, ZC)))
        pockets.append(Manifold.sphere(1.0, config.seg(16)).scale((rx + g, ry + g, hz + g)).rotate((0, 0, ang)).translate((px, py, ZC)))
    bank_tufts += packed
    base = _clip(U([plate, lower] + kerb + mouth + spoil + goods + stones + bank_tufts), hp)
    # mound top: solid dome on a flat underside, rim 2.4 mm tall seated in the recess, grass tufts,
    # a few sunk stones and a carved marker stone on the crown
    rt = R1 - g
    tprof = [(0.0, ZC), (rt, ZC)] + _mound_profile(rt, 0.0)
    top = Manifold.revolve(CrossSection([tprof]), sg)
    ztop = _zm(0.0)
    marker = _stele(0.0, 0.6, ztop - 0.4, 3.6, 1.6, 7.6, rng, motifs=("eagle",))
    sunk = []
    for k in range(6):
        a = math.radians(30 + 60 * k + rng.uniform(-15, 15))
        rr = rng.uniform(8.0, 17.0)
        px, py = rr * math.cos(a), rr * math.sin(a)
        sunk.append(_rock(px, py, _zm(rr) - 0.2, rng.uniform(1.1, 1.5), rng, flat=0.6))
    tkeep = box(-3.4, 3.4, -1.4, 2.6, 0, 60)
    top_tufts = _surface_tufts(46, lambda x, y: math.hypot(x, y) < rt - 1.4, zf, rng, (-rt, rt, -rt, rt), keep=tkeep)
    top = U([top, marker] + sunk + top_tufts) - U(pockets)
    return {"base": base, "top": _clip(top, hp)}


STEPPE_SPIRIT = {
    "steppe_sky_shrine": ("Sky Cairn Shrine", (1, 1), sky_shrine),
    "steppe_shaman_tent": ("Sky Shaman's Tent", (2, 2), shaman_tent),
    "steppe_burial_mound": ("Chieftain's Burial Mound", (3, 3), burial_mound),
}

shaman_tent.open_view = (("roof",),)
shaman_tent.open_el = 72.0
burial_mound.open_view = (("top",),)
burial_mound.open_el = 62.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_spirit.py",
#  "items": [
#   {"id": "village:steppe_burial_mound", "name": "Chieftain's Burial Mound", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/steppe_burial_mound.jpg", "function": "burial_mound",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_shaman_tent", "name": "Sky Shaman's Tent", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_shaman_tent.jpg", "function": "shaman_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_sky_shrine", "name": "Sky Cairn Shrine", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/steppe_sky_shrine.jpg", "function": "sky_shrine",
#    "tags": {
#     "environment": ["grassland", "temple"],
#     "set": ["steppe"]}}
#  ]}
# ///
