"""CSG kit for village buildings: wall shells, face-local textures (stone, clapboard,
timber framing), openings with dressing, gable / lean-to roofs with shingle or thatch rows.

Face-local frame: x = along the face (left to right seen from outside), y = depth into
the wall (0 = outer surface, t = inner surface), z = up. Units mm, Z up, front = -Y.
"""
import math

import numpy as np
from manifold3d import CrossSection, Manifold, Mesh64, OpType
from scipy.sparse import coo_matrix
from scipy.sparse.csgraph import connected_components

from detailkit import config

G = 25.4          # grid square
T = 2.4           # wall thickness
FLOOR = 2.0       # floor slab thickness
CLEAR = 0.3       # fit clearance per side for lips
DRESS = 1.0       # room under a removable roof for wall dressing standing this far proud of the shell (#1649)
CYC = np.array([[0, 0, 1], [1, 0, 0], [0, 1, 0]], float)  # (a, b, e) -> (e, a, b)


# ------------------------------------------------------------------ basics
def shells(m):
    """[(signed volume, faces)] of every connected surface of m, and its vertices. A solid's outer surface has a
    positive volume; a closed cavity inside it is a surface of its own with a negative one."""
    mesh = m.to_mesh64()
    v, f = np.asarray(mesh.vert_properties)[:, :3], np.asarray(mesh.tri_verts).astype(np.int64)
    if not len(f):
        return [], v
    i, j = np.concatenate([f[:, 0], f[:, 1]]), np.concatenate([f[:, 1], f[:, 2]])
    n, lab = connected_components(coo_matrix((np.ones(len(i), np.int8), (i, j)), shape=(len(v), len(v))), directed=False)
    lab = lab[f[:, 0]]
    # volumes from the middle of the piece, so that a small cavity far from the origin keeps its digits
    a, b, c = (v[f[:, k]] - v.mean(axis=0) for k in range(3))
    vol = np.bincount(lab, np.einsum("ij,ij->i", a, np.cross(b, c)) / 6.0, minlength=n)
    order = np.argsort(lab, kind="stable")
    cuts = np.cumsum(np.bincount(lab, minlength=n))[:-1]
    return [(float(vol[k]), f[g]) for k, g in enumerate(np.split(order, cuts)) if len(g)], v


def voids(m):
    """Volumes (mm3) of the sealed cavities in m, largest first (#1318). They count as part of the body around them, so
    neither the single-body nor the watertight check sees them, and resin inside one cannot drain."""
    return sorted((-w for w, _ in shells(m)[0] if w < 0), reverse=True)


def fill_voids(m):
    """m with every sealed cavity made solid (#1318). The outer surface stays as it is."""
    parts, v = shells(m)
    if all(w >= 0 for w, _ in parts):
        return m
    out = []
    for w, f in parts:
        if w > 0:
            used, inv = np.unique(f, return_inverse=True)
            out.append(Manifold(Mesh64(vert_properties=np.ascontiguousarray(v[used]),
                                       tri_verts=np.ascontiguousarray(inv.reshape(-1, 3).astype(np.uint64)))))
    return U(out)      # a loose part inside a cavity joins the solid around it


def clean(m, min_vol=0.5):
    """Drop zero-volume slivers that coplanar booleans can leave behind."""
    parts = m.decompose()
    if len(parts) <= 1:
        return m
    keep = [p for p in parts if abs(p.volume()) > min_vol]
    return U(keep) if keep else m


def shared_edges(m):
    """End points (n, 2, 3) of the edges that more than two faces share once equal vertices are merged, as every
    program that reads the STL does: there two parts, or two hollows, meet exactly along a line (#1279)."""
    mesh = m.to_mesh()
    v, inv = np.unique(np.asarray(mesh.vert_properties)[:, :3].astype(np.float32), axis=0, return_inverse=True)
    f = inv.reshape(-1)[np.asarray(mesh.tri_verts).astype(np.int64)]
    e = np.sort(np.concatenate([f[:, [0, 1]], f[:, [1, 2]], f[:, [2, 0]]]), axis=1)
    key, n = np.unique(e[:, 0] * len(v) + e[:, 1], return_counts=True)
    key = key[n > 2]
    return v[np.stack([key // len(v), key % len(v)], axis=1)].astype(float)


def weld(m, r=0.15, rounds=4):
    """Overlap the parts of a piece that only touch along a line, by a bead of radius r along each contact (#1279).
    Such a contact is open to a slicer's choice of outlines, and it can print as a gap or as a false layer. A piece in
    several bodies is returned as it is: a bead must not hide a loose part from the single-body check."""
    if len(m.decompose()) > 1:
        return m
    x0, y0, z0, x1, y1, z1 = m.bounding_box()
    for k in range(rounds):
        edges = shared_edges(m)
        if not len(edges):
            break
        # turned at odd angles, and a little larger each round, so that no bead brings a new exact contact
        ball = Manifold.sphere(r * (1 + 0.13 * k), 8).rotate((17.0 + 9 * k, 31.0, 47.0))
        beads = [Manifold.batch_hull([ball.translate(tuple(a)), ball.translate(tuple(b))]) for a, b in edges]
        m = m + (U(beads) ^ box(x0, x1, y0, y1, z0, z1))
    return m


def U(parts):
    parts = [p for p in parts if p is not None and not p.is_empty()]
    if not parts:
        return Manifold()
    return parts[0] if len(parts) == 1 else Manifold.batch_boolean(parts, OpType.Add)


def D(a, parts):
    parts = [p for p in parts if p is not None and not p.is_empty()]
    return a if not parts else a - U(parts)


def box(x0, x1, y0, y1, z0, z1):
    return Manifold.cube((x1 - x0, y1 - y0, z1 - z0)).translate((x0, y0, z0))


def cyl(x, y, z, r, h, seg=None, r2=None):
    return Manifold.cylinder(h, r, r if r2 is None else r2, seg or config.seg(48)).translate((x, y, z))


def cyl_y(cx, cz, r, y0, y1, seg=None):
    """Cylinder with its axis along +Y."""
    return Manifold.cylinder(y1 - y0, r, r, seg or config.seg(48)).rotate((-90, 0, 0)).translate((cx, y0, cz))


def cyl_x(cy, cz, r, x0, x1, seg=None):
    return Manifold.cylinder(x1 - x0, r, r, seg or config.seg(48)).rotate((0, 90, 0)).translate((x0, cy, cz))


def rod(a, b, r, seg=None):
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    d = (b - a) / L
    th = math.degrees(math.acos(max(-1.0, min(1.0, d[2]))))
    ph = math.degrees(math.atan2(d[1], d[0]))
    return Manifold.cylinder(L, r, r, seg or config.seg(24)).rotate((0, th, ph)).translate(tuple(a))


def _ccw(poly):
    pts = [(float(a), float(b)) for a, b in poly]
    area = sum(pts[i][0] * pts[(i + 1) % len(pts)][1] - pts[(i + 1) % len(pts)][0] * pts[i][1] for i in range(len(pts)))
    return pts if area > 0 else pts[::-1]


def prism(poly, e0, e1, A=CYC, O=(0, 0, 0)):
    """Extrude polygon (a, b) over e in [e0, e1]; map (a, b, e) -> O + A @ (a, b, e).
    Default A maps a -> y, b -> z, e -> x (a profile in the YZ plane extruded along X)."""
    m = Manifold.extrude(CrossSection([_ccw(poly)]), float(e1 - e0)).translate((0, 0, float(e0)))
    M = np.hstack([np.asarray(A, float), np.asarray(O, float).reshape(3, 1)])
    return m.transform(M)


def on_face(m, face, w, d):
    if face == "front":
        return m.translate((0, -d / 2, 0))
    if face == "back":
        return m.rotate((0, 0, 180)).translate((0, d / 2, 0))
    if face == "left":
        return m.rotate((0, 0, -90)).translate((-w / 2, 0, 0))
    if face == "right":
        return m.rotate((0, 0, 90)).translate((w / 2, 0, 0))
    raise ValueError(face)


def face_len(face, w, d):
    return w if face in ("front", "back") else d


def bevel_plate(x0, x1, y0, y1, h, bev=0.6):
    """Flat plate with a 45-degree top bevel (prop bases)."""
    lo = box(x0, x1, y0, y1, 0, h - bev)
    top = box(x0 + bev, x1 - bev, y0 + bev, y1 - bev, h - 0.01, h)
    return Manifold.batch_hull([lo, top])


# ------------------------------------------------------------------ shells
def shell(w, d, hw, t=T, floor=FLOOR, chamfer=0.0):
    s = box(-w / 2, w / 2, -d / 2, d / 2, 0, hw) - box(-w / 2 + t, w / 2 - t, -d / 2 + t, d / 2 - t, floor, hw + 1)
    if chamfer > 0:
        a = box(-w / 2 + t, w / 2 - t, -d / 2 + t, d / 2 - t, hw - chamfer, hw - chamfer + 0.01)
        b = box(-w / 2 + t - chamfer - 0.01, w / 2 - t + chamfer + 0.01, -d / 2 + t - chamfer - 0.01,
                d / 2 - t + chamfer + 0.01, hw, hw + 0.01)
        s = s - Manifold.batch_hull([a, b]).translate((0, 0, 0.005))
    return s


def lip_frame(w, d, z_top, depth, t=T, width=1.6, chamfer=0.0):
    """Locating lip that drops inside a wall shell of outer size w x d.
    With chamfer > 0 it widens at 45 degrees into a matching wall-top chamfer."""
    ix, iy = w / 2 - t - CLEAR, d / 2 - t - CLEAR
    f = box(-ix, ix, -iy, iy, z_top - depth, z_top) - box(-ix + width, ix - width, -iy + width, iy - width,
                                                          z_top - depth - 1, z_top + 1)
    if chamfer > 0:
        c = chamfer - CLEAR * 0.7
        a = box(-ix, ix, -iy, iy, z_top - c, z_top - c + 0.01)
        b = box(-ix - c, ix + c, -iy - c, iy + c, z_top - 0.01, z_top)
        ring = Manifold.batch_hull([a, b]) - box(-ix + width, ix - width, -iy + width, iy - width, z_top - 5, z_top + 1)
        f = f + ring
    return f


def floorboards(w, d, z, t=T, pitch=3.0):
    ix, iy = w / 2 - t, d / 2 - t
    return U([box(-ix, ix, y - 0.15, y + 0.15, z - 0.3, z + 0.1) for y in np.arange(-iy + pitch, iy, pitch)])


def floor_flags(w, d, z, rng, t=T, size=5.0):
    ix, iy = w / 2 - t, d / 2 - t
    g = []
    for y in np.arange(-iy + size, iy - 1.0, size):
        g.append(box(-ix, ix, y - 0.2, y + 0.2, z - 0.3, z + 0.1))
        xs = np.arange(-ix + rng.uniform(1, size), ix - 1.0, size)
        g += [box(x - 0.2, x + 0.2, y - size, y, z - 0.3, z + 0.1) for x in xs]
    return U(g)


# ------------------------------------------------------------------ openings
def pointed_shape(u, z0, w, h, y0, y1, grow=0.0, seg=None):
    """Equilateral pointed (Gothic) arch outline in face-local coords: straight jambs up to the
    springing line, then two arcs of radius w centred on the opposite springing points, meeting at
    the apex z0 + h. grow offsets the whole outline outwards (the arcs stay concentric). The arc
    tangent is 30 degrees off vertical at the apex, so the head prints without supports."""
    seg = seg or config.seg(96)
    zs = z0 + h - w * math.sqrt(3) / 2
    g = grow
    jamb = box(u - w / 2 - g, u + w / 2 + g, y0, y1, z0, zs)
    head = (cyl_y(u - w / 2, zs, w + g, y0, y1, seg) ^ cyl_y(u + w / 2, zs, w + g, y0, y1, seg)
            ^ box(u - w / 2 - g, u + w / 2 + g, y0, y1, zs, z0 + h + g + 1))
    return jamb + head


def opening_cut(o, t=T):
    k, u, z0, w, h = o["kind"], o["u"], o["z0"], o["w"], o["h"]
    if k in ("pointed", "pointed_door"):
        return pointed_shape(u, z0, w, h, -3, t + 3)
    if k == "round":
        return cyl_y(u, z0 + h / 2, w / 2, -3, t + 3)
    rect_top = z0 + h - (w / 2 if k in ("arch", "arch_door") else 0)
    c = box(u - w / 2, u + w / 2, -3, t + 3, z0, rect_top)
    if k in ("arch", "arch_door"):
        c = c + cyl_y(u, rect_top, w / 2, -3, t + 3)
    if k == "slit":  # arrow slit splayed on the inside
        c = c + Manifold.batch_hull([box(u - w / 2, u + w / 2, t * 0.4, t * 0.4 + 0.01, z0, z0 + h),
                                     box(u - w * 1.6, u + w * 1.6, t + 0.5, t + 0.51, z0 - 1, z0 + h + 1)])
    return c


def _planks(x0, x1, z0, z1, y0, y1, vertical=True, pitch=2.6, groove=0.3):
    panel = box(x0, x1, y0, y1, z0, z1)
    if vertical:
        g = [box(x - 0.17, x + 0.17, y0 - 0.1, y0 + groove, z0 - 0.1, z1 + 0.1) for x in np.arange(x0 + pitch, x1 - 0.5, pitch)]
    else:
        g = [box(x0 - 0.1, x1 + 0.1, y0 - 0.1, y0 + groove, z - 0.17, z + 0.17) for z in np.arange(z0 + pitch, z1 - 0.5, pitch)]
    return D(panel, g)


def door_leaf(x0, x1, z0, z1, arch=False):
    """Plank door leaf lying open against the outer wall face (y from -1.0 to 0.05; -1.3 in FDM)."""
    y0 = config.fdm_pick(-1.0, -1.3)
    leaf = _planks(x0, x1, z0, z1, y0, 0.05)
    if arch:
        w = x1 - x0
        leaf = leaf ^ (box(x0, x1, -2, 1, z0, z1 - w / 2) + cyl_y((x0 + x1) / 2, z1 - w / 2, w / 2, -2, 1))
    # iron straps: they fill the plank grooves beneath them, so no thin bridge is left over a groove
    straps = [box(x0 + 0.4, x1 - 0.4, y0 - 0.3, -0.6, z, z + config.fdm_min(0.9, 1.1)) for z in (z0 + 4.0, z1 - (x1 - x0) * (0.6 if arch else 0) - 5.0)]
    ring = cyl_y(x0 + 1.4 if x1 > 0 else x1 - 1.4, (z0 + z1) / 2, 0.7, -1.6, -0.9, 16)
    return U([leaf] + straps + [ring])


def opening_dress(o, style, t=T):
    k, u, z0, w, h = o["kind"], o["u"], o["z0"], o["w"], o["h"]
    mf = max(1.0, config.min_feature())
    parts = []
    cut = opening_cut(o, t)
    if k in ("window", "arch", "round"):
        if k == "round":
            cz = z0 + h / 2
            bars = [box(u - mf / 2, u + mf / 2, t / 2 - 0.5, t / 2 + 0.5, z0, z0 + h),
                    box(u - w / 2, u + w / 2, t / 2 - 0.5, t / 2 + 0.5, cz - mf / 2, cz + mf / 2)]
            ring = cyl_y(u, cz, w / 2 + 1.2, -0.5, 0.3) - cyl_y(u, cz, w / 2, -1, 1)
            parts += [U(bars) ^ cut, ring]
        else:
            top = z0 + h - (w / 2 if k == "arch" else 0)
            bars = [box(u - mf / 2, u + mf / 2, t / 2 - 0.5, t / 2 + 0.5, z0, z0 + h),
                    box(u - w / 2, u + w / 2, t / 2 - 0.5, t / 2 + 0.5, z0 + (top - z0) * 0.55 - mf / 2,
                        z0 + (top - z0) * 0.55 + mf / 2)]
            parts.append(U(bars) ^ cut)
            parts.append(box(u - w / 2 - 1.0, u + w / 2 + 1.0, -1.2, 0.5, z0 - 1.0, z0))  # sill
            if style in ("timber", "plank") and k == "window" and o.get("shutters", True):
                sw = w / 2
                sy, sp = config.fdm_pick(-0.9, -1.3), config.fdm_pick(1.8, 2.6)  # shutter face, plank pitch
                parts.append(_planks(u - w / 2 - 0.3 - sw, u - w / 2 - 0.3, z0, z0 + h, sy, 0.05, pitch=sp))
                parts.append(_planks(u + w / 2 + 0.3, u + w / 2 + 0.3 + sw, z0, z0 + h, sy, 0.05, pitch=sp))
    if k in ("pointed", "pointed_door"):
        # timber (or dressed-stone) frame following the arch: jambs and head in one ring
        fw = 1.4 if style != "stone" else 2.0
        ring = pointed_shape(u, z0, w, h, -0.6, 0.3, grow=fw) - pointed_shape(u, z0 - 1, w, h + 1, -1, 1)
        parts.append(ring)
        if k == "pointed":
            parts.append(box(u - mf / 2, u + mf / 2, t / 2 - 0.5, t / 2 + 0.5, z0, z0 + h) ^ cut)  # mullion
            parts.append(box(u - w / 2 - fw - 0.6, u + w / 2 + fw + 0.6, -1.2, 0.5, z0 - 1.0, z0))  # sill
    if k in ("window", "door"):
        if style in ("timber", "plank"):
            parts.append(box(u - w / 2 - 1.6, u + w / 2 + 1.6, -0.6, 0.3, z0 + h, z0 + h + 1.8))  # lintel
            parts.append(box(u - w / 2 - 1.6, u - w / 2, -0.6, 0.3, z0, z0 + h))
            parts.append(box(u + w / 2, u + w / 2 + 1.6, -0.6, 0.3, z0, z0 + h))
        else:  # stone lintel and jambs
            parts.append(box(u - w / 2 - 2.0, u + w / 2 + 2.0, -0.7, 0.3, z0 + h, z0 + h + 2.6))
            for s in (-1, 1):
                for zz in np.arange(z0, z0 + h - 0.1, 3.4):
                    x_in = u + s * w / 2
                    wide = 2.2 if int((zz - z0) / 3.4) % 2 == 0 else 1.4
                    parts.append(box(min(x_in, x_in + s * wide), max(x_in, x_in + s * wide), -0.6, 0.3, zz + 0.2,
                                     min(zz + 3.2, z0 + h)))
    if k in ("arch", "arch_door") and style == "stone":
        top = z0 + h - w / 2
        ring = cyl_y(u, top, w / 2 + 2.0, -0.7, 0.3) - cyl_y(u, top, w / 2, -1, 1) - box(u - w, u + w, -1, 1, top - w, top)
        parts.append(ring)
        for s in (-1, 1):
            parts.append(box(min(u + s * w / 2, u + s * (w / 2 + 2.0)), max(u + s * w / 2, u + s * (w / 2 + 2.0)), -0.7, 0.3, z0, top))
    if o.get("leaf"):
        arch = k == "arch_door"
        lw = w / 2 if o["leaf"] == "both" else w
        sides = ("left", "right") if o["leaf"] == "both" else (o["leaf"],)
        for sd in sides:
            gap = 2.4 if style == "stone" else 1.9
            if sd == "right":
                x0 = u + w / 2 + gap
                parts.append(door_leaf(x0, x0 + lw, z0, z0 + h - (w / 2 - lw / 2 if arch else 0), arch=False))
            else:
                x1 = u - w / 2 - gap
                parts.append(door_leaf(x1 - lw, x1, z0, z0 + h - (w / 2 - lw / 2 if arch else 0), arch=False))
    return U(parts)


# ------------------------------------------------------------------ face textures
def stone_texture(L, z0, z1, rng, parity=0, course=(3.0, 3.8), length=(4.0, 7.5), gap=0.35, proud=(0.15, 0.4),
                  quoins=True, least=0.0):
    """Coursed stones; `least` > 0 merges end stones shorter than that into their neighbors (no slivers)."""
    stones = []
    z = z0
    row = 0
    q = 5.2 if quoins else 0.0
    while z < z1 - 0.8:
        ch = min(rng.uniform(*course), z1 - z)
        if z1 - z - ch < 1.6:  # no sliver course at the top
            ch = z1 - z
        x = -L / 2 + q - rng.uniform(0, length[0])
        while x < L / 2 - q:
            ln = rng.uniform(*length)
            if least:
                ln = max(ln, -L / 2 + q + least - x)
                if L / 2 - q - x - ln < least:
                    ln = L / 2 - q - x
            xa, xb = max(x, -L / 2 + q), min(x + ln, L / 2 - q)
            if xb - xa > 1.2:
                p = rng.uniform(*proud)
                stones.append(box(xa + gap / 2, xb - gap / 2, -p, 0.3, z + gap / 2, z + ch - gap / 2))
            x += ln
        if quoins:
            for s in (-1, 1):
                long_ = (row + parity + (s > 0)) % 2 == 0
                ln = 5.0 if long_ else 3.0
                xa, xb = (L / 2 - ln, L / 2 + 0.5) if s > 0 else (-L / 2 - 0.5, -L / 2 + ln)
                stones.append(box(xa + gap / 2 * (s < 0), xb - gap / 2 * (s > 0), -0.5, 0.3, z + gap / 2, z + ch - gap / 2))
        z += ch
        row += 1
    return U(stones)


def clapboard_texture(L, z0, z1, rng, board=3.0):
    boards = []
    for z in np.arange(z0, z1 - 0.5, board):
        zb = min(z + board, z1)
        poly = [(0.3, z), (-0.32, z), (-0.5, z + 0.3), (-0.12, zb), (0.3, zb)]  # (y, z): thick, bevelled bottom edge
        x = -L / 2 - rng.uniform(0, 8)
        while x < L / 2:
            ln = rng.uniform(10, 22)
            xa, xb = max(x, -L / 2), min(x + ln, L / 2)
            if xb - xa > 1:
                boards.append(prism(poly, xa + 0.15, xb - 0.15))
            x += ln
    # corner boards
    boards += [box(-L / 2 - 0.6, -L / 2 + 1.8, -0.8, 0.3, z0, z1), box(L / 2 - 1.8, L / 2 + 0.6, -0.8, 0.3, z0, z1)]
    return U(boards)


def timber_texture(L, z0, z1, cuts, rng, ends=True):
    """Half-timber framing (beams 0.6 mm proud) with grain grooves; plaster panels stay flat."""
    bw = 1.8
    beams = []
    zm = (z0 + z1) / 2
    if ends:
        beams += [box(-L / 2 - 0.6, -L / 2 + 2.2, -0.6, 0.3, z0, z1), box(L / 2 - 2.2, L / 2 + 0.6, -0.6, 0.3, z0, z1)]
    beams += [box(-L / 2, L / 2, -0.6, 0.3, z0, z0 + bw), box(-L / 2, L / 2, -0.6, 0.3, z1 - bw, z1),
              box(-L / 2, L / 2, -0.6, 0.3, zm - bw / 2, zm + bw / 2)]
    for x in np.arange(-L / 2 + 10.5, L / 2 - 6, 10.5):
        beams.append(box(x - bw / 2, x + bw / 2, -0.6, 0.3, z0, z1))
    # diagonal braces in the end panels, lower and upper storey
    for s in (-1, 1):
        for za, zb in ((z0 + bw, zm - bw / 2), (zm + bw / 2, z1 - bw)):
            xa, xb = s * (L / 2 - 2.2), s * (L / 2 - 10.5 + bw / 2)
            beams.append(_brace(xa, za, xb, zb, bw))
    grain = []
    for b in range(3):  # resin only: in FDM the beam edge left beside a groove would be < 1 mm
        zz = [z0 + 0.6, z1 - 1.2, zm - 0.3][b]
        z_g = zz + rng.uniform(0, 0.4)
        if not config.FDM:
            grain.append(box(-L / 2, L / 2, -0.7, -0.45, z_g, z_g + 0.25))
    frame = D(U(beams), _grow(cuts, 1.6) + grain)
    return frame


def _brace(xa, za, xb, zb, bw):
    L = math.hypot(xb - xa, zb - za)
    ang = math.degrees(math.atan2(zb - za, xb - xa))
    b = box(0, L, -0.6, 0.3, -bw / 2, bw / 2).rotate((0, -ang, 0)).translate((xa, 0, za))
    return b


def _grow(cuts, g):
    out = []
    for c in cuts:
        x0, y0, z0, x1, y1, z1 = c.bounding_box()
        out.append(box(x0 - g, x1 + g, y0, y1, z0 - g, z1 + g))
    return out


def walls(w, d, hw, faces, style, rng, plinth=0.0, chamfer=0.0, t=T, floor=FLOOR):
    """Wall shell with textured faces. faces: {face: [opening dicts]}.
    style: 'stone' | 'plank' | 'timber'; plinth > 0 adds a stone course band below timber/plank."""
    s = shell(w, d, hw, t, floor, chamfer)
    cuts, adds = [], []
    for i, face in enumerate(("front", "right", "back", "left")):
        ops = faces.get(face, [])
        L = face_len(face, w, d)
        lc = [opening_cut(o, t) for o in ops]
        zt = plinth if style != "stone" else 0.0
        tex = []
        if style == "stone":
            tex.append(stone_texture(L, 0, hw, rng, parity=i % 2))
        else:
            if plinth > 0:
                tex.append(stone_texture(L, 0, plinth, rng, parity=i % 2, quoins=False, proud=(0.3, 0.6)))
            if style == "plank":
                tex.append(clapboard_texture(L, zt, hw, rng))
            else:
                tex.append(timber_texture(L, zt, hw, lc, rng))
        t_all = D(U(tex), lc)
        adds.append(on_face(t_all, face, w, d))
        adds += [on_face(opening_dress(o, style, t), face, w, d) for o in ops]
        cuts += [on_face(c, face, w, d) for c in lc]
    return U([D(s, cuts)] + adds)


# ------------------------------------------------------------------ roofs
def roof_rows(length, slope_len, kind, rng, row=None):
    """Shingle / slate / thatch rows in slope-local coords (a = up-slope, b = normal, e = along ridge)."""
    rows, slits = [], []
    if kind == "thatch":
        row = row or 3.4
        prof = lambda r0, r1: [(r0, -0.3), (r1, -0.3), (r1, 0.3), (r0 + 1.0, 1.4), (r0 + 0.3, 1.45), (r0, 1.1)]
    elif kind == "slab":  # heavy stone slabs: deep rows, thick butts
        row = row or 6.0
        prof = lambda r0, r1: [(r0, -0.3), (r1, -0.3), (r1, 0.4), (r0 + 0.7, 1.5), (r0, 1.1)]
    elif kind == "slate":
        row = row or 2.6
        prof = lambda r0, r1: [(r0, -0.3), (r1, -0.3), (r1, 0.25), (r0 + 0.35, 0.8), (r0, 0.5)]
    else:
        row = row or 3.0
        prof = lambda r0, r1: [(r0, -0.3), (r1, -0.3), (r1, 0.3), (r0 + 0.4, 0.9), (r0, 0.6)]
    n = int(slope_len // row)
    for k in range(n + 1):
        r0 = k * row
        r1 = min(r0 + row + 0.8, slope_len)
        if r1 - r0 < row:
            break
        rows.append(prism(prof(r0, r1), -length / 2, length / 2, A=np.eye(3)))
        e = -length / 2 + 1.0 + rng.uniform(0, 2.5)
        if kind == "thatch":  # reed grooves on the butt; FDM: wider, sparser grooves so every reed is >= 1.5 mm
            gw, gap = config.fdm_pick((0.3, (1.05, 1.6)), (0.5, (2.0, 3.0)))
            while e < length / 2 - 0.8:
                slits.append(box(r0 - 0.1, r0 + 1.6, 0.85 + rng.uniform(0, 0.2), 2.0, e, e + gw))
                e += rng.uniform(*gap)
        else:
            wmin, wmax = {"shingle": (2.6, 4.4), "slab": (6.5, 10.0)}.get(kind, (3.4, 5.0))
            hw_ = config.fdm_pick(0.25, 0.4) if kind == "slab" else 0.17
            # FDM slab: the end slate of each row is at least 1.0 mm wide (a 0.6 mm end fin is fragile, #506)
            em = 0.4 if config.FDM and kind == "slab" else 0.0
            e += em
            while e < length / 2 - 1.0 - em:
                slits.append(box(r0 - 0.1, min(r0 + row, slope_len), -0.2, 2.0, e - hw_, e + hw_))
                e += rng.uniform(wmin, wmax)
    return D(U(rows), slits)


def _slope_xf(m, O, X, Dir, N):
    """Map slope-local (a, b, e) -> O + a*Dir + b*N + e*X."""
    A = np.stack([Dir, N, X], 1)
    if np.linalg.det(A) < 0:
        raise ValueError("left-handed slope frame")
    return m.transform(np.hstack([A, np.asarray(O, float).reshape(3, 1)]))


def gable_roof(w, d, hw, rng, pitch=45.0, kind="shingle", oe=2.6, og=2.0, t=T, gable="plank",
               gable_ops=None, chimney=None, lip_depth=3.0, row=None):
    """Removable gable roof, ridge along X, sitting on a w x d shell of height hw.
    gable_ops: openings for the front (-X... see code) gable, in gable-local coords.
    row: roof-row pitch along the slope (default per kind; larger for big stone slabs).
    Returns the roof piece in assembled position."""
    P = math.radians(pitch)
    tp = math.tan(P)
    tv = t / math.cos(P)
    Ye = d / 2 + oe
    zU = lambda y: hw + (d / 2 - abs(y)) * tp
    r_und, r_top = zU(0), zU(0) + tv
    Xe = w / 2 + og
    sf = config.fdm_pick(0.9, 1.4)  # blunt eave: short horizontal soffit instead of a knife edge
    slab = prism([(-Ye, zU(Ye) + sf), (-Ye + sf / tp, zU(Ye) + sf), (0, r_und), (Ye - sf / tp, zU(Ye) + sf),
                  (Ye, zU(Ye) + sf), (Ye, zU(Ye) + tv), (0, r_top), (-Ye, zU(Ye) + tv)], -Xe, Xe)
    under_top = prism([(-Ye, hw - lip_depth - 1), (Ye, hw - lip_depth - 1), (Ye, zU(Ye) + tv), (0, r_top),
                       (-Ye, zU(Ye) + tv)], -Xe, Xe)
    tri = [(-d / 2, hw), (d / 2, hw), (0, r_und + 0.2)]
    parts = [slab]
    for s in (-1, 1):  # gable end walls over the end walls of the shell
        x0, x1 = (w / 2 - t, w / 2) if s > 0 else (-w / 2, -w / 2 + t)
        g = prism(tri, x0, x1)
        parts.append(g)
    # gable texture (outer faces) and openings
    gtex, gcut = [], []
    for s in (-1, 1):
        xo = s * w / 2
        if gable == "plank":
            for y in np.arange(-d / 2 + 2.6, d / 2, 2.6):  # clipped to the gable triangle: no slots through the eaves
                gcut.append(box(xo - 0.3, xo + 0.3, y - 0.17, y + 0.17, hw - 0.1, r_und + 1) ^ prism(tri, xo - 1, xo + 1))
        elif gable == "timber":
            for y in (-d / 4, 0.0, d / 4):
                gtex.append(box(xo - 0.6 * (s < 0) - 0.3 * (s > 0), xo + 0.6 * (s > 0) + 0.3 * (s < 0), y - 0.9, y + 0.9, hw, r_und))
            gtex.append(box(xo - 0.6, xo + 0.6, -d / 2, d / 2, hw, hw + 1.8))
            gtex.append(box(xo - 0.6, xo + 0.6, -d / 2, d / 2, hw + d / 4 * tp - 0.9, hw + d / 4 * tp + 0.9))
            n_t = 5
            gtex[-n_t:] = [g ^ prism(tri, xo - 1, xo + 1) for g in gtex[-n_t:]]
        elif gable == "stone":
            st = stone_texture(d, hw, r_und, rng, quoins=False)
            st = st.rotate((0, 0, -90 if s < 0 else 90)).translate((xo, 0, 0))
            gtex.append(st ^ prism(tri, xo - 1, xo + 1))
    if gable_ops:
        for o in gable_ops:
            loc = opening_cut(o, t)
            dress = opening_dress(o, gable if gable != "plank" else "plank", t)
            # gable-local frame: face the -X end, x along +Y?  Use the front (-X) gable: map via rotate -90
            dress = dress.rotate((0, 0, -90)).translate((-w / 2, 0, 0))
            gcut = [c - dress for c in gcut]                      # the plank grooves do not slit the window trim
            gcut.append(loc.rotate((0, 0, -90)).translate((-w / 2, 0, 0)))
            gtex.append(dress)
    parts += gtex
    # rows on both slopes
    sl = (Ye) / math.cos(P)
    for s in (-1, 1):
        Dir = np.array([0, -s * math.cos(P), math.sin(P)])
        N = np.array([0, s * math.sin(P), math.cos(P)])
        X = np.cross(Dir, N)
        O = np.array([0, s * Ye, zU(Ye) + tv])
        rows = roof_rows(2 * Xe, sl, kind, rng, row=row)
        parts.append(_slope_xf(rows, O, X, Dir, N) ^ box(-Xe, Xe, -Ye, Ye, hw - 6, r_top + 3)
                     ^ _halfspace_y(s, 0.0))
    if kind == "thatch":
        parts.append(cyl_x(0, r_top - 0.2, 3.4, -Xe, Xe))
    else:
        parts.append(cyl_x(0, r_top - 0.2, 2.0, -Xe, Xe))
    # locating lip
    ix, iy = w / 2 - t - CLEAR, d / 2 - t - CLEAR
    rails = [box(-ix, ix, -iy, -iy + 1.6, hw - lip_depth, r_top), box(-ix, ix, iy - 1.6, iy, hw - lip_depth, r_top)]
    for s in (-1, 1):
        rails.append(box(s * ix - 1.6 * (s > 0), s * ix + 1.6 * (s < 0), -iy, iy, hw - lip_depth, hw + 0.2))
        xa, xb = sorted((s * (ix - 1.6), s * (w / 2 - t + 0.1)))
        rails.append(box(xa, xb, -iy, iy, hw, hw + 2.0))  # bridge from the lip up into the gable wall
    parts.append(U(rails) ^ under_top)
    if chimney:
        cx, cy, cw = chimney
        top = r_top + 6.0
        ch = box(cx - cw / 2, cx + cw / 2, cy - cw / 2, cy + cw / 2, hw - lip_depth, top)
        tex = [box(cx - cw / 2 - 0.1, cx + cw / 2 + 0.1, cy - cw / 2 - 0.1, cy + cw / 2 + 0.1, z, z + 0.3) -
               box(cx - cw / 2 + 0.3, cx + cw / 2 - 0.3, cy - cw / 2 + 0.3, cy + cw / 2 - 0.3, z - 1, z + 1)
               for z in np.arange(hw + 1, top - 1, 2.6)]
        cap = box(cx - cw / 2 - 0.6, cx + cw / 2 + 0.6, cy - cw / 2 - 0.6, cy + cw / 2 + 0.6, top, top + 1.2)
        flue = box(cx - cw / 2 + 1.2, cx + cw / 2 - 1.2, cy - cw / 2 + 1.2, cy + cw / 2 - 1.2, top - 3, top + 2)
        parts.append(D(U([D(ch, tex), cap]), [flue]))
    # the underside meets the shell at its outer edge and falls from there: make room for the wall dressing (#1649).
    # A short overhang is cut through to its edge: what would hang outside the step is too thin to print
    xd, yd = (DRESS if o > DRESS + 1.0 else o + 0.1 for o in (og, oe))
    room = box(-w / 2 - xd, w / 2 + xd, d / 2, d / 2 + yd, zU(Ye) - 1, hw)
    gcut += [room, room.mirror((0, 1, 0))]
    roof = D(U(parts), gcut)
    return roof, {"ridge_top": r_top, "ridge_under": r_und}


def _halfspace_y(s, y0):
    big = 500
    return box(-big, big, y0, big, -big, big) if s > 0 else box(-big, big, -big, y0, -big, big)


def vgroove(p, q, n, dep, up=0.8):
    """V-shaped cutter along the surface segment p-q with outward unit normal n: 45-degree flanks,
    2 * dep wide at the surface, apex dep under it (no thin side walls)."""
    p, q, n = np.asarray(p, float), np.asarray(q, float), np.asarray(n, float)
    d = (q - p) / np.linalg.norm(q - p)
    e = np.cross(n, d)
    w = dep + up
    pts = []
    for c in (p, q):
        pts += [tuple(c - n * dep), tuple(c + n * up + e * w), tuple(c + n * up - e * w)]
    return Manifold.hull_points(pts)
