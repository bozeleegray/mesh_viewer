"""Global quality settings (draft vs print, FDM-safe minimum features)."""
Q = {"mode": "print", "fdm": False, "size": "M"}


def set_quality(mode="print", fdm=False):
    Q["mode"] = mode
    Q["fdm"] = fdm


def draft():
    return Q["mode"] == "draft"


def voxel(size=None):
    size = size or Q["size"]
    if draft():
        return 0.3 if size in ("L", "H") else 0.22
    return 0.14 if size in ("L", "H") else 0.085


def seg(n):
    return int(n) if draft() else max(4 * int(n), 48)


def min_feature():
    return 1.0 if Q["fdm"] else 0.6


def fr(r, min_r=0.3):
    """Radius for thin parts."""
    return max(r, 0.5) if Q["fdm"] else max(r, min_r)


def tri_range(size):
    return (300_000, 900_000) if size in ("L", "H") else (150_000, 500_000)


def fit_tris(m, hi, lo=0):
    """Bring the triangle count into [lo, hi]: refine coarse CSG meshes, simplify dense SDF meshes."""
    if m.num_tri() < lo:
        for L in (0.8, 0.55, 0.4, 0.3, 0.22, 0.16):
            r = m.refine_to_length(L)
            if r.num_tri() >= lo:
                m = r
                break
            m = r if L == 0.16 else m
    if m.num_tri() <= hi:
        return m
    s = m
    for tol in (0.004, 0.005, 0.008, 0.01, 0.015, 0.02, 0.025, 0.032, 0.04, 0.05, 0.06):
        s = m.simplify(tol)
        if s.num_tri() <= hi:  # float32 pinches are repaired afterwards by depinch()
            return s
    return s


def pinched(m):
    """Edges that become non-manifold once vertices are welded at float32 precision (as STL readers do)."""
    import numpy as np
    mesh = m.to_mesh()
    v = np.asarray(mesh.vert_properties)[:, :3].astype(np.float32)
    f = np.asarray(mesh.tri_verts)
    _, inv = np.unique(v, axis=0, return_inverse=True)
    ff = inv.reshape(-1)[f]
    e = np.sort(np.concatenate([ff[:, [0, 1]], ff[:, [1, 2]], ff[:, [2, 0]]]), axis=1)
    _, cnt = np.unique(e, axis=0, return_counts=True)
    return int((cnt != 2).sum())


def depinch(m, eps=2e-4):
    """Separate distinct vertices that share float32 coordinates by nudging them `eps` mm toward their
    incident triangles. Topology and triangle count are unchanged, so the mesh stays manifold while
    an STL reader's vertex weld no longer fuses separate sheets into non-manifold edges."""
    import numpy as np
    from manifold3d import Manifold, Mesh
    mg = m.to_mesh()
    v = np.ascontiguousarray(np.asarray(mg.vert_properties, dtype=np.float32)[:, :3]).copy()
    f = np.ascontiguousarray(np.asarray(mg.tri_verts, dtype=np.uint32))
    moved = False
    for _ in range(4):
        _, first, inv, cnt = np.unique(v, axis=0, return_index=True, return_inverse=True, return_counts=True)
        inv = inv.reshape(-1)
        dup = np.where((cnt[inv] > 1) & (first[inv] != np.arange(len(v))))[0]
        if len(dup) == 0:
            break
        moved = True
        fc = v[f].astype(np.float64).mean(1)
        cen = np.zeros((len(v), 3))
        n = np.zeros(len(v))
        np.add.at(cen, f.reshape(-1), np.repeat(fc, 3, axis=0))
        np.add.at(n, f.reshape(-1), 1)
        d = cen[dup] / n[dup, None] - v[dup]
        d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-12
        v[dup] += (d * eps).astype(np.float32)
    if not moved:
        return m
    v = np.ascontiguousarray(v, dtype=np.float32)
    f = np.ascontiguousarray(f, dtype=np.uint32).reshape(-1, 3)
    out = Manifold(Mesh(vert_properties=v, tri_verts=f.copy()))
    return out if out.status().name == "NoError" else m
