"""Masonry and wall-style kit (#142) for vkit wall shells, beyond vkit's stone / clapboard /
half-timber.

Face-local frame as in vkit: x = along the face, y = depth into the wall (0 = outer surface), z = up;
every texture stands proud toward -y and reaches 0.3 mm into the wall so it fuses with the shell.

  ashlar_texture         dressed ashlar in regular courses with quoins; drafted=True gives every
                         block a raised boss inside a lower drafted margin (resin).
  rubble_texture         whitewashed rubble: rounded stones in rough courses, soft low relief
                         (moved from coast_kit, the Coastal Fishing Village walls).
  drystone_texture       unmortared dry-stone: the same stones, prouder, in less regular courses with
                         open joints.
  mudbrick_texture       rounded adobe render: soft render swellings plus patches of coursed brick
                         where the render has fallen (brick_patches, moved from desert_kit).
  ice_block_texture      cut ice blocks in level courses, each block pillowed (bevelled on all sides).
  log_texture, log_walls horizontal round logs running past the corners, courses offset half a pitch
                         on the side faces so the ends interleave as saddle-notched corners (moved
                         from swamp / arctic_logs).
  plaster_timber_texture white plaster panels between exposed posts, sill, tie beam and head beam,
                         without braces (the Japan-Inspired Village frame).
  shoji_panel            latticed sliding screen slid open on its rail along the outer face (moved
                         from jp_teahouse); lattice_screen fills a window opening (from jp_farmhouse).
  masonry_walls          a vkit wall shell faced in any of the styles above, openings cut and dressed.

Units mm, Z up, front = -Y."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import FLOOR, T, D, U, box, cyl_x, face_len, on_face, opening_cut, opening_dress, shell, stone_texture

STYLES = ("ashlar", "rubble", "drystone", "mudbrick", "ice", "log", "plaster")


# ------------------------------------------------------------------ ashlar
def _courses(L, z0, z1, rng, course, length, q, parity):
    """Block rectangles (xa, xb, za, zb, quoin) of a coursed face with q-mm quoin zones at the ends."""
    out = []
    z, row = z0, 0
    while z < z1 - 0.8:
        ch = min(rng.uniform(*course), z1 - z)
        if z1 - z - ch < course[0] * 0.6:   # no sliver course at the top
            ch = z1 - z
        x = -L / 2 + q - rng.uniform(0, length[0])
        while x < L / 2 - q:
            ln = rng.uniform(*length)
            xa, xb = max(x, -L / 2 + q), min(x + ln, L / 2 - q)
            if xb - xa > fdm_pick(1.2, 2.0):    # FDM: no block end narrower than 1.45 mm after its joints
                out.append((xa, xb, z, z + ch, False))
            x += ln
        if q > 0:
            for s in (-1, 1):
                ln = q if (row + parity + (s > 0)) % 2 == 0 else q * 0.6
                out.append((L / 2 - ln, L / 2 + 0.5, z, z + ch, True) if s > 0 else (-L / 2 - 0.5, -L / 2 + ln, z, z + ch, True))
        z += ch
        row += 1
    return out


def ashlar_texture(L, z0, z1, rng, parity=0, quoins=True, drafted=True, course=None, length=(6.0, 8.5)):
    """Dressed ashlar. Joints 0.3 mm (0.55 mm FDM); blocks 0.15 mm proud (quoins 0.5 mm); FDM courses
    are 4.0-4.4 mm. drafted (resin only): each block carries a boss 0.25 mm prouder inside a drafted
    margin 0.6 mm wide. FDM keeps plain blocks: a 0.25 mm step reads as a thin feature and is below
    what a 0.4 mm nozzle resolves."""
    course = course or fdm_pick((3.4, 3.6), (4.0, 4.4))
    gap = fdm_pick(0.3, 0.55)
    m = 0.6
    out = []
    for xa, xb, za, zb, quoin in _courses(L, z0, z1, rng, course, length, 5.2 if quoins else 0.0, parity):
        lo = -0.5 if quoin else -0.15
        xa_, xb_ = xa + (gap / 2 if xa > -L / 2 else 0.0), xb - (gap / 2 if xb < L / 2 else 0.0)
        blk = box(xa_, xb_, lo, 0.3, za + gap / 2, zb - gap / 2)
        bmin = 1.0                                # smallest boss
        if drafted and not config.FDM and xb_ - xa_ > 2 * m + bmin and zb - za - gap > 2 * m + bmin:
            blk = blk + box(xa_ + m, xb_ - m, lo - 0.25, 0.0, za + gap / 2 + m, zb - gap / 2 - m)
        out.append(blk)
    return U(out)


# ------------------------------------------------------------------ rubble, dry-stone
def rubble_texture(L, z0, z1, rng, proud=0.45, course=(2.8, 4.2), length=(3.2, 6.5), margin=0.2):
    """Whitewashed rubble walling in face-local coords (u along the face, y < 0 outward): irregular
    rounded stones in rough courses, each a flattened hull of four jittered spheres standing at most
    `proud` mm off the face. The limewash is shown by the soft, low relief and the shallow joints.
    margin: half the joint between neighbouring stones."""
    stones = []
    s = Manifold.sphere(1.0, config.seg(12))
    z = z0 + 0.2
    row = 0
    while z < z1 - 1.0:
        ch = min(rng.uniform(*course), z1 - z)
        u = -L / 2 + 0.2 - (rng.uniform(0, 3.0) if row % 2 else 0.0)
        while u < L / 2 - 0.4:
            ln = rng.uniform(*length)
            ua, ub = max(u, -L / 2 + 0.2), min(u + ln, L / 2 - 0.2)
            if ub - ua > 1.6:
                cu, cz = (ua + ub) / 2, z + ch / 2
                hu, hz = (ub - ua) / 2 - margin, ch / 2 - margin
                pts = []
                for su in (-1, 1):
                    for sz in (-1, 1):
                        ru, rz = hu * rng.uniform(0.35, 0.55), hz * rng.uniform(0.35, 0.55)
                        pts.append(s.scale((ru, proud + 0.3, rz)).translate(
                            (cu + su * (hu - ru) * rng.uniform(0.8, 1.0), 0.3, cz + sz * (hz - rz) * rng.uniform(0.8, 1.0))))
                stones.append(Manifold.batch_hull(pts) ^ box(-L / 2, L / 2, -proud - 0.1, 0.3, z0, z1))
            u += ln
        z += ch
        row += 1
    return U(stones)


def drystone_texture(L, z0, z1, rng):
    """Unmortared dry-stone walling: rubble stones 0.75 mm proud, courses 2.2-4.8 mm and stones
    2.6-7.5 mm long, with open joints (0.7 mm resin, 1.1 mm FDM)."""
    return rubble_texture(L, z0, z1, rng, proud=0.75, course=(2.2, 4.8), length=(2.6, 7.5), margin=fdm_pick(0.35, 0.55))


# ------------------------------------------------------------------ mud brick / adobe
def brick_patches(L, z0, z1, rng, n=3, avoid=()):
    """Face-local patches of coursed mud brick where the plaster has fallen away (proud 0.25-0.45 mm).
    avoid: face-local rectangles (u0, u1, za, zb) kept clear."""
    if L < 14 or z1 - z0 < 8:
        return Manifold()
    tex = stone_texture(L, z0, z1, rng, course=(2.0, 2.5), length=(3.8, 5.2), gap=fdm_pick(0.4, 0.5),
                        proud=(0.25, 0.45), quoins=False)
    blobs = []
    for _ in range(n * 12):
        if len(blobs) >= n:
            break
        w, h = rng.uniform(6.0, 11.0), rng.uniform(4.0, 7.0)
        if L / 2 - w / 2 - 3 <= -L / 2 + w / 2 + 3 or z1 - h - 3 <= z0 + 3:
            continue
        u = rng.uniform(-L / 2 + w / 2 + 3, L / 2 - w / 2 - 3)
        z = rng.uniform(z0 + 3, z1 - h - 3)
        if any(u + w / 2 + 1 > a and u - w / 2 - 1 < b and z + h + 3 > c and z - 3 < d for a, b, c, d in avoid):
            continue
        blobs.append(U([box(u - w / 2, u + w / 2, -2, 1, z, z + h),
                        box(u - w / 2 + rng.uniform(1, 3), u + w / 2 - rng.uniform(0.5, 2), -2, 1, z + h - 0.1, z + h + rng.uniform(1.5, 2.6)),
                        box(u - w / 2 + rng.uniform(0.5, 2), u + w / 2 - rng.uniform(1, 3), -2, 1, z - rng.uniform(1.5, 2.4), z + 0.1)]))
    return tex ^ U(blobs) if blobs else Manifold()


def mudbrick_texture(L, z0, z1, rng, patches=2, swell=6, avoid=()):
    """Rounded adobe render: `swell` low render swellings (flattened ellipsoids, at most 0.35 mm
    proud, 6-12 mm wide) and `patches` patches of exposed coursed brick (brick_patches)."""
    s = Manifold.sphere(1.0, config.seg(24))
    parts = []
    for _ in range(swell):
        rx, rz = rng.uniform(3.0, 6.0), rng.uniform(2.0, 4.0)
        if L / 2 - rx - 0.5 <= -L / 2 + rx + 0.5 or z1 - rz - 0.5 <= z0 + rz + 0.5:
            continue
        u = rng.uniform(-L / 2 + rx + 0.5, L / 2 - rx - 0.5)
        z = rng.uniform(z0 + rz + 0.5, z1 - rz - 0.5)
        parts.append(s.scale((rx, 0.65, rz)).translate((u, 0.3, z)) ^ box(-L / 2, L / 2, -0.5, 0.3, z0, z1))
    parts.append(brick_patches(L, z0, z1, rng, n=patches, avoid=avoid))
    return U(parts)


# ------------------------------------------------------------------ ice blocks
def ice_block_texture(L, z0, z1, rng, course=(4.6, 5.6), length=(7.0, 10.5), proud=0.5):
    """Cut ice blocks in level, staggered courses; every block is a pillow, bevelled 0.4 mm on all
    four edges from the joint (0.35 mm resin, 0.6 mm FDM) to its face `proud` mm off the wall."""
    gap = fdm_pick(0.35, 0.6)
    b = 0.4
    out = []
    for xa, xb, za, zb, _ in _courses(L, z0, z1, rng, course, length, 0.0, 0):
        xa_, xb_ = xa + (gap / 2 if xa > -L / 2 else 0.0), xb - (gap / 2 if xb < L / 2 else 0.0)
        za_, zb_ = za + gap / 2, zb - gap / 2
        if xb_ - xa_ < 2 * b + 1.0:
            continue
        out.append(Manifold.batch_hull([box(xa_, xb_, -0.01, 0.3, za_, zb_),
                                        box(xa_ + b, xb_ - b, -proud, 0.3, za_ + b, zb_ - b)]))
    return U(out)


# ------------------------------------------------------------------ logs
def log_texture(L, z0, z1, ext, offset, r=1.3, pitch=2.5):
    """Horizontal log courses in face-local coordinates (x along the face, y < 0 outward), each
    log running `ext` mm past both corners (corner notching); offset shifts the courses by half a
    pitch on alternate faces so the log ends interleave at the corners."""
    parts = []
    z = z0 + r + offset
    while z + r <= z1 + 0.01:
        parts.append(cyl_x(0.4, z, r, -L / 2 - ext, L / 2 + ext, config.seg(20)))
        z += pitch
    return U(parts)


def log_walls(w, d, hw, r=1.3, pitch=2.5, ext=1.6, t=T):
    """Open-topped log shell w x d, walls 0..hw (no floor): a t-thick frame faced with horizontal
    round-log courses that run ext past every corner, courses on the side faces offset half a pitch
    so the log ends interleave at the corners (saddle-notched look)."""
    frame = box(-w / 2, w / 2, -d / 2, d / 2, 0, hw) - box(-w / 2 + t, w / 2 - t, -d / 2 + t, d / 2 - t, -1, hw + 1)
    logs = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        off = 0.0 if face in ("front", "back") else pitch / 2
        logs.append(on_face(log_texture(L, 0.0, hw - 1.0, ext, off, r=r, pitch=pitch), face, w, d))
    return U([frame] + logs)


# ------------------------------------------------------------------ plaster and timber, screens
def plaster_timber_texture(L, z0, z1, cuts=(), post_pitch=10.0, bw=None, proud=0.6, ends=True, tie=0.55):
    """White plaster panels between exposed timbers: corner posts (ends), posts every post_pitch mm,
    a sill at z0, a head beam at z1 and a tie beam at the fraction `tie` of the height; no braces.
    Timbers are bw wide (1.6 mm resin, 1.8 mm FDM) and `proud` mm off the flat plaster. cuts: opening
    cutters (face-local); the frame is cleared 1.2 mm round each."""
    bw = bw or fdm_pick(1.6, 1.8)
    t = []
    if ends:
        t += [box(-L / 2 - 0.4, -L / 2 + 2.0, -proud, 0.3, z0, z1), box(L / 2 - 2.0, L / 2 + 0.4, -proud, 0.3, z0, z1)]
    zt = z0 + (z1 - z0) * tie
    t += [box(-L / 2, L / 2, -proud, 0.3, z0, z0 + bw), box(-L / 2, L / 2, -proud, 0.3, z1 - bw, z1),
          box(-L / 2, L / 2, -proud, 0.3, zt - bw / 2, zt + bw / 2)]
    n = max(1, int(round(L / post_pitch)))
    for k in range(1, n):
        x = -L / 2 + k * L / n
        t.append(box(x - bw / 2, x + bw / 2, -proud, 0.3, z0, z1))
    grown = []
    for c in cuts:
        x0, y0, cz0, x1, y1, cz1 = c.bounding_box()
        grown.append(box(x0 - 1.2, x1 + 1.2, -5, 5, cz0 - 1.2, cz1 + 1.2))
    return D(U(t), grown)


def shoji_panel(x0, x1, z0, z1, rail=13.0):
    """Face-local sliding lattice screen slid open along the outer wall face, with its rail above
    running `rail` mm past x0. The paper panes are shallow pockets between proud lattice bars (no
    through holes); the bottom 4 mm is a solid kick panel."""
    y0 = fdm_pick(-1.2, -1.5)
    panel = box(x0, x1, y0, 0.05, z0, z1)
    fr = fdm_min(1.2, 1.4)                                   # outer frame
    bw = fdm_min(0.6, 1.0)                                   # lattice bar
    dep = fdm_pick(0.4, 0.5)
    pockets = []
    cols = max(2, int(round((x1 - x0 - 2 * fr) / 2.8)))
    rows = max(3, int(round((z1 - z0 - 2 * fr - 4.0) / 3.4)))
    pw = (x1 - x0 - 2 * fr - (cols - 1) * bw) / cols
    ph = (z1 - z0 - 2 * fr - 4.0 - (rows - 1) * bw) / rows
    for i in range(cols):
        for j in range(rows):
            px = x0 + fr + i * (pw + bw)
            pz = z0 + fr + 4.0 + j * (ph + bw)
            pockets.append(box(px, px + pw, y0 - 0.1, y0 + dep, pz, pz + ph))
    rail_ = box(x0 - rail, x1 + 0.5, y0 - 0.6, 0.05, z1 + 0.3, z1 + 1.8)
    return U([D(panel, pockets), rail_])


def lattice_screen(u, z0, w, h, t=T):
    """Face-local square lattice filling a window opening at mid-depth of the wall (bars 0.6 mm,
    1.0 mm FDM, at 2.0 mm pitch, 2.6 mm FDM)."""
    bw = fdm_min(0.6, 1.0)
    pitch = fdm_pick(2.0, 2.6)
    y0, y1 = t * 0.3, t * 0.3 + fdm_min(0.8, 1.1)
    bars = []
    for x in np.arange(u - w / 2 + pitch, u + w / 2 - pitch / 3, pitch):
        bars.append(box(x - bw / 2, x + bw / 2, y0, y1, z0 - 0.1, z0 + h + 0.1))
    for z in np.arange(z0 + pitch, z0 + h - pitch / 3, pitch):
        bars.append(box(u - w / 2 - 0.1, u + w / 2 + 0.1, y0, y1, z - bw / 2, z + bw / 2))
    return U(bars)


# ------------------------------------------------------------------ walls
def face_texture(style, L, z0, z1, rng, cuts=(), parity=0, **kw):
    """Face-local texture of one wall face in `style` (see STYLES), cleared round the opening cutters."""
    if style == "ashlar":
        tex = ashlar_texture(L, z0, z1, rng, parity=parity, **kw)
    elif style == "rubble":
        tex = rubble_texture(L, z0, z1, rng, **kw)
    elif style == "drystone":
        tex = drystone_texture(L, z0, z1, rng)
    elif style == "mudbrick":
        tex = mudbrick_texture(L, z0, z1, rng, **kw)
    elif style == "ice":
        tex = ice_block_texture(L, z0, z1, rng, **kw)
    elif style == "log":
        return D(log_texture(L, z0, z1 - 1.0, kw.get("ext", 1.6), 0.0 if parity % 2 == 0 else kw.get("pitch", 2.5) / 2,
                             r=kw.get("r", 1.3), pitch=kw.get("pitch", 2.5)), list(cuts))
    elif style == "plaster":
        return plaster_timber_texture(L, z0, z1, cuts, **kw)
    else:
        raise ValueError(style)
    grown = []
    for c in cuts:
        x0, y0, cz0, x1, y1, cz1 = c.bounding_box()
        grown.append(box(x0 - 1.2, x1 + 1.2, y0, y1, cz0 - 1.2, cz1 + 1.2))
    return D(tex, grown)


def masonry_walls(w, d, hw, faces, style, rng, t=T, floor=FLOOR, chamfer=0.0, **kw):
    """vkit wall shell of outer size w x d and height hw faced in `style` on all four faces, with the
    openings of `faces` ({face: [opening dicts]}) cut and dressed (stone dressing for the masonry
    styles, timber for 'log' and 'plaster'). Extra keywords go to the face texture."""
    if style not in STYLES:
        raise ValueError(style)
    s = shell(w, d, hw, t, floor, chamfer)
    dress = "timber" if style in ("log", "plaster") else "stone"
    cuts, adds = [], []
    for i, face in enumerate(("front", "right", "back", "left")):
        ops = faces.get(face, [])
        L = face_len(face, w, d)
        lc = [opening_cut(o, t) for o in ops]
        adds.append(on_face(face_texture(style, L, 0.0, hw, rng, lc, parity=i, **kw), face, w, d))
        adds += [on_face(opening_dress(o, dress, t), face, w, d) for o in ops]
        cuts += [on_face(c, face, w, d) for c in lc]
    return U([D(s, cuts)] + adds)
