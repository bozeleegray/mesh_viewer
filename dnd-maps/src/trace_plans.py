"""Vector plans of dnd-minis buildings, cut from the finished models (#32, #35, #36).

    python trace_plans.py <folder> <key> ...        # writes <folder>/<key>.json

Runs as its own process, because dnd-minis has its own module names. Each model is built at draft quality and
sliced horizontally; `modelplan.py` draws the slices. JSON: size (squares), floor (mm), lifted (pieces taken off to see the ground floor), parts {name: {levels:
[[z, [ring, ...]], ...]}}; rings are flat integer lists x0, y0, x1, y1, ... in 0.1 mm, x along the front and
y from the back wall (0) to the front, even-odd filled."""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
MINIS = os.path.join(os.path.dirname(os.path.dirname(HERE)), "dnd-minis", "src")
G = 25.4


def floor_height(meshes):
    """Height of the largest upward-facing level surface below 12 mm: the floor or the ground plate."""
    import numpy as np
    hist = {}
    for v, f in meshes:
        a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
        n = np.cross(b - a, c - a)
        area = np.linalg.norm(n, axis=1) / 2
        z = (a[:, 2] + b[:, 2] + c[:, 2]) / 3
        ok = (n[:, 2] > 1.98 * area * 0.99) & (z < 12) & (z > 0.5)
        for zz, aa in zip(np.round(z[ok] / 0.2).astype(int), area[ok]):
            hist[int(zz)] = hist.get(int(zz), 0.0) + float(aa)
    return max(sorted(hist), key=lambda k: hist[k]) * 0.2 if hist else 2.0


def rings(m, z, w, h):
    from shapely.geometry import Polygon
    out = []
    for p in m.slice(z).to_polygons():
        q = Polygon([(x + w * G / 2, h * G / 2 - y) for x, y in p])
        if len(p) < 3 or q.area < 0.12:
            continue
        q = q.simplify(0.12)
        if q.geom_type == "Polygon" and not q.is_empty:
            out.append([int(round(c * 10)) for xy in list(q.exterior.coords)[:-1] for c in xy])
    return out


def trace(key):
    import numpy as np
    from village.buildings import BUILDINGS
    _, (w, h), fn = BUILDINGS[key][:3]
    parts = fn()
    meshes = []
    for m in parts.values():
        me = m.to_mesh()
        meshes.append((np.asarray(me.vert_properties)[:, :3], np.asarray(me.tri_verts)))
    fl = floor_height(meshes)
    lifted = max(getattr(fn, "open_view", ()) or ((),), key=len)          # the pieces that open the ground floor
    out = {"size": [w, h], "floor": round(fl, 2), "lifted": list(lifted), "parts": {}}
    for pn, m in parts.items():
        z0, z1 = m.bounding_box()[2], m.bounding_box()[5]
        zs = [z for z in (0.6, fl - 0.2, fl + 0.45) if z0 < z < z1]
        z = max(fl + 1.3, z0 + 0.3)
        while z < z1:
            zs.append(z)
            z += 1.0 if z < fl + 18 else 1.5
        zs.append(z1 - 0.12)
        out["parts"][pn] = {"levels": [[round(z, 2), rings(m, z, w, h)] for z in sorted(set(zs))]}
    return out


def main(out, keys):
    sys.path.insert(0, MINIS)
    from detailkit import config
    config.set_mode("draft", False)
    os.makedirs(out, exist_ok=True)
    for k in keys:
        tmp = os.path.join(out, "%s.%d.tmp" % (k, os.getpid()))
        with open(tmp, "w") as f:
            json.dump(trace(k), f, separators=(",", ":"))
        os.replace(tmp, os.path.join(out, k + ".json"))            # two map builds may run at once


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
