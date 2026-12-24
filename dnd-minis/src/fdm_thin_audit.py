"""Thin-feature audit for FDM printing (FlashForge AD5X, 0.4 mm nozzle).

    python fdm_thin_audit.py ../stl/detail/*_fdm.stl [--json out.json] [--voxel 0.08]

Each STL is voxelized slice by slice and morphologically opened with a ball. Material removed by the
opening is thinner than the ball diameter. Removed voxels are grouped into connected components and a
component is reported as a feature when it protrudes more than PROTRUDE mm from the opened body
(surface relief and rounded edges protrude less and only lose cosmetic detail).

Two levels:
  unprintable  thinner than 0.4 mm (nozzle diameter): the slicer drops it.
  fragile      thinner than 0.8 mm (two line widths): one wobbly line, breaks off easily.
"""
import argparse
import json
import os
import sys

import numpy as np
import trimesh
from manifold3d import Manifold, Mesh
from scipy import ndimage

# Ball diameters carry a 10% allowance below the nominal 0.4 / 0.8 mm so that features of exactly one or
# two line widths are not flagged by voxel discretization.
LEVELS = {"unprintable": 0.36, "fragile": 0.72}
PROTRUDE = 1.0      # mm a thin component must stick out of the opened body to count
MIN_VOL = 0.15      # mm^3 minimum component volume
MAX_VOX = 1.5e8    # voxel budget per model
SKIP_Z = 0.8        # mm: engraved base underside is ignored


def ball(r_vox):
    r = int(np.ceil(r_vox))
    g = np.mgrid[-r:r + 1, -r:r + 1, -r:r + 1]
    return (g ** 2).sum(0) <= r_vox ** 2 + 1e-9


def voxelize(tm, h):
    """Boolean grid (z, y, x) of voxel h and its origin. Each layer is a Manifold.slice filled even-odd by
    scanlines (the same voxels as filling trimesh sections with skimage polygons, 30-45 times faster)."""
    lo = tm.bounds[0] - 3 * h
    hi = tm.bounds[1] + 3 * h
    nx, ny, nz = np.ceil((hi - lo) / h).astype(int) + 1
    vol = np.zeros((nz, ny, nx), bool)
    zs = lo[2] + (np.arange(nz) + 0.5) * h + 0.0137 * h  # off the grid of flat faces
    m = Manifold(Mesh(np.ascontiguousarray(tm.vertices, np.float32), np.ascontiguousarray(tm.faces, np.uint32)))
    if m.is_empty():
        raise ValueError("audit needs a manifold STL")
    for k in np.nonzero((zs > tm.bounds[0][2]) & (zs < tm.bounds[1][2]))[0]:
        polys = [np.asarray(p) for p in m.slice(float(zs[k])).to_polygons()]
        if not polys:
            continue
        p = np.concatenate(polys)
        q = np.concatenate([np.roll(c, -1, 0) for c in polys])
        (c0, r0), (c1, r1) = [((e - lo[:2]) / h - 0.5).T for e in (p, q)]
        first = np.ceil(np.minimum(r0, r1)).astype(int)            # rows each edge crosses (half open)
        n = np.ceil(np.maximum(r0, r1)).astype(int) - first
        i = np.repeat(np.arange(len(n)), n)
        r = first[i] + np.arange(len(i)) - np.repeat(np.cumsum(n) - n, n)
        c = np.ceil(c0[i] + (r - r0[i]) * (c1[i] - c0[i]) / (r1[i] - r0[i])).astype(int)
        flips = np.zeros((ny, nx), np.int32)
        np.add.at(flips, (r, c), 1)
        vol[k] = np.cumsum(flips, 1) & 1
    return vol, lo


def openings(vol, radii, chunk=24):
    """Morphological openings with balls of the given voxel radii (Euclidean distance transforms),
    processed in z chunks. The inner distance transform is shared by all radii.
    Returns, per radius, (opened, prot): prot holds, for voxels removed by the opening, their distance
    from the opened body in voxels. For a Euclidean ball the distance to the opened set (the eroded set
    dilated by r) is the distance to the eroded set minus r."""
    m = int(np.ceil(max(radii))) * 2 + 2
    outs = [(np.zeros_like(vol), np.zeros(vol.shape, np.float16)) for _ in radii]
    nz = vol.shape[0]
    for z0 in range(0, nz, chunk):
        a, b = max(0, z0 - m), min(nz, z0 + chunk + m)
        n = min(chunk, nz - z0)
        sub = vol[a:b]
        if not sub.any():
            continue
        D = ndimage.distance_transform_edt(np.pad(sub, 1))
        inside = np.pad(sub, 1)
        for (out, prot), r in zip(outs, radii):
            de = ndimage.distance_transform_edt(~(D > r))
            o = de <= r
            pr = np.where(inside & ~o, de - r, 0.0)
            out[z0:z0 + n] = o[1:-1, 1:-1, 1:-1][z0 - a:z0 - a + n]
            prot[z0:z0 + n] = pr[1:-1, 1:-1, 1:-1][z0 - a:z0 - a + n]
        del D
    return outs


def audit(path, h):
    tm = trimesh.load(path, force="mesh")
    vol, lo = voxelize(tm, h)
    res = {"file": os.path.basename(path), "voxel": round(float(h), 3), "size": [round(float(x), 1) for x in tm.extents]}
    skip = int(np.ceil((tm.bounds[0][2] + SKIP_Z - lo[2]) / h))
    ops = openings(vol, [d / 2 / h for d in LEVELS.values()])
    for (name, d), (op, prot) in zip(LEVELS.items(), ops):
        thin = vol & ~op
        del op
        thin[:skip] = False
        lab, n = ndimage.label(thin, structure=np.ones((3, 3, 3)))
        del thin
        feats = []
        if n:
            ids = np.arange(1, n + 1)
            cnt = np.bincount(lab.ravel(), minlength=n + 1)[1:]
            pmax = np.asarray(ndimage.maximum(prot, lab, ids), float) * h
            keep = ids[(cnt * h ** 3 >= MIN_VOL) & (pmax >= PROTRUDE)]
            idx = ndimage.find_objects(lab)
            for i in keep:
                sl = idx[i - 1]
                comp = lab[sl] == i
                if min(comp.shape) < 2:  # single-slice slivers are slicing artifacts
                    continue
                zz, yy, xx = np.nonzero(comp)
                c = lo + (np.array([xx.mean() + sl[2].start, yy.mean() + sl[1].start, zz.mean() + sl[0].start]) + 0.5) * h
                ext = (np.array([np.ptp(xx), np.ptp(yy), np.ptp(zz)]) + 1) * h
                feats.append({"center": [round(float(x), 1) for x in c], "extent": [round(float(x), 1) for x in ext],
                              "volume": round(float(cnt[i - 1] * h ** 3), 2), "protrusion": round(float(pmax[i - 1]), 2)})
        del lab, prot
        feats.sort(key=lambda f: -f["volume"])
        res[name] = feats
    return res


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("files", nargs="+")
    ap.add_argument("--voxel", type=float, default=0.08)
    ap.add_argument("--json")
    a = ap.parse_args(argv)
    out = []
    for f in a.files:
        tm_ext = trimesh.load(f, force="mesh").extents
        h = a.voxel if max(tm_ext) < 60 else max(a.voxel, 0.1)
        # cap the grid at MAX_VOX voxels (memory); large building pieces get a coarser grid
        h = max(h, (float(np.prod(tm_ext + 0.6)) / MAX_VOX) ** (1 / 3))
        r = audit(f, h)
        out.append(r)
        print(f"{r['file']}: unprintable {len(r['unprintable'])}, fragile {len(r['fragile'])}", flush=True)
        if a.json:
            with open(a.json, "w") as fh:
                json.dump(out, fh, indent=1)
    return 0


if __name__ == "__main__":
    sys.exit(main())
