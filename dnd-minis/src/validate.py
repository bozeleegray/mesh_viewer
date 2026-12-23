"""Print-readiness validation for generated miniature meshes.

Checks manifold status, single body, watertightness, base footprint, triangle
budget / STL size, and wall thickness (inward ray casts from surface samples).

Note: sample points near sharp edges (blade edges, ear tips) legitimately
measure thin, which is why a fraction threshold (default 3%) is used instead
of a hard minimum thickness. The bottom 0.6 mm (engraved base underside) is excluded.
"""
import argparse
import os
import sys

import numpy as np
import trimesh
import manifold3d


def manifold_from_trimesh(tm):
    mesh = manifold3d.Mesh(
        vert_properties=np.ascontiguousarray(tm.vertices, np.float32),
        tri_verts=np.ascontiguousarray(tm.faces, np.uint32))
    mesh.merge()
    return manifold3d.Manifold(mesh)


def to_trimesh(m):
    mesh = m.to_mesh()
    vertices = np.asarray(mesh.vert_properties)[:, :3]
    faces = np.asarray(mesh.tri_verts)
    return trimesh.Trimesh(vertices, faces, process=True)


def wall_thickness(m, tm, n_samples=3000, seed=0, max_depth=10.0):
    pts, fidx = trimesh.sample.sample_surface(tm, n_samples, seed=seed)
    normals = tm.face_normals[fidx]
    out = np.full(len(pts), max_depth, dtype=float)
    for i in range(len(pts)):
        origin = pts[i] - normals[i] * 1e-4
        end = pts[i] - normals[i] * max_depth
        hits = m.ray_cast(tuple(float(v) for v in origin),
                          tuple(float(v) for v in end))
        for h in hits:
            d = float(np.linalg.norm(np.asarray(h.position) - pts[i]))
            # Count only the opposite wall (exit normal roughly along the ray). Hits on the flanks of
            # surface relief (fur ridges, mail rings, rivets) are detail on a thicker wall, not the wall.
            if d > 1e-3 and float(np.dot(np.asarray(h.normal), normals[i])) < -0.5:
                out[i] = d
                break
    return out


def validate(m, base_d, min_wall=0.6, n_samples=3000, thin_frac_max=0.03,
             seed=0, footprint_tol=0.05, max_stl_mb=50.0, tri_range=None):
    failures = []
    st = m.status()
    status = getattr(st, "name", str(st))  # str() is "Error.NoError" before manifold3d 4, "No error" from 4
    status_ok = status == "NoError" or str(st).endswith("NoError")
    if not status_ok:
        failures.append(f"status {status}")
    empty = m.is_empty()

    try:
        bodies = len(m.decompose())
    except Exception:
        bodies = 0
    if bodies != 1:
        failures.append(f"bodies {bodies}")

    tm = to_trimesh(m)
    tris = int(len(tm.faces))
    watertight = bool(tm.is_watertight)
    winding = bool(tm.is_winding_consistent)
    volume = float(tm.volume) if len(tm.faces) else 0.0
    if not (watertight and winding and volume > 0):
        failures.append("not watertight")

    stl_mb = (84 + 50 * tris) / 1e6
    footprint_r = float(np.max(np.hypot(tm.vertices[:, 0], tm.vertices[:, 1]))) \
        if len(tm.vertices) else 0.0
    base_r = base_d / 2
    if footprint_r > base_r + footprint_tol:
        failures.append(f"footprint r={footprint_r:.2f} > base r={base_r:.2f}")

    if status_ok and not empty:
        th = wall_thickness(m, tm, n_samples=n_samples, seed=seed)
        wall_p01 = float(np.percentile(th, 1))
        # Samples within the engraving depth of the underside are the name relief (0.45 mm deep
        # grooves cut into the solid base), not walls; they are excluded from the thin fraction.
        pts, _ = trimesh.sample.sample_surface(tm, n_samples, seed=seed)
        keep = pts[:, 2] > tm.bounds[0][2] + 0.6
        thin_frac = float(np.mean(th[keep] < min_wall * 0.999))
    else:
        wall_p01, thin_frac = 0.0, 1.0
    if thin_frac > thin_frac_max:
        failures.append(f"thin walls: {thin_frac*100:.1f}% below {min_wall} mm")

    if stl_mb > max_stl_mb:
        failures.append(f"stl {stl_mb:.1f} MB")
    if tri_range is not None and not (tri_range[0] <= tris <= tri_range[1]):
        failures.append(f"tris {tris} outside [{tri_range[0]}, {tri_range[1]}]")

    return dict(ok=not failures, status=status, bodies=bodies,
                watertight=watertight, winding=winding, volume_mm3=volume,
                tris=tris, stl_mb=stl_mb, footprint_r=footprint_r,
                base_r=base_r, wall_p01=wall_p01, thin_frac=thin_frac,
                failures=failures)


def main():
    from catalog import ROSTER, OUT
    from minilib import BASES

    ap = argparse.ArgumentParser()
    ap.add_argument("--fdm", action="store_true")
    ap.add_argument("--tri-check", action="store_true")
    ap.add_argument("keys", nargs="*")
    args = ap.parse_args()
    keys = args.keys or list(ROSTER.keys())
    min_wall = 1.0 if args.fdm else 0.6

    n_pass = 0
    for key in keys:
        category, _name, size, _builder = ROSTER[key]
        path = os.path.join(OUT, category, key + ("_fdm" if args.fdm else "") + ".stl")  # catalog writes <key>_fdm.stl
        if not os.path.exists(path):
            print(f"{key:28s} FAIL  missing STL")
            continue
        tm = trimesh.load(path, force="mesh", process=True)
        m = manifold_from_trimesh(tm)
        tri_range = None
        if args.tri_check:
            tri_range = (300000, 900000) if size in ("L", "H") else (150000, 500000)
        r = validate(m, BASES[size], min_wall=min_wall, tri_range=tri_range)
        n_pass += r["ok"]
        print(f"{key:28s} {'OK  ' if r['ok'] else 'FAIL'}  tris={r['tris']:7d}  "
              f"r={r['footprint_r']:6.2f}/{r['base_r']:6.2f}  "
              f"p01={r['wall_p01']:5.2f}  thin={r['thin_frac']*100:5.1f}%  "
              f"{'; '.join(r['failures'])}")
    print(f"{n_pass}/{len(keys)} passed")
    sys.exit(0 if n_pass == len(keys) else 1)


if __name__ == "__main__":
    main()
