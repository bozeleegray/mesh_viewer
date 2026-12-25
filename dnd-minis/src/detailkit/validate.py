"""Mesh validation: status, watertight, single body, minimum wall thickness, footprint, size."""
import numpy as np
import trimesh
from manifold3d import Error

from . import config

TRI_LIMITS = {"S": (150_000, 500_000), "M": (150_000, 500_000), "L": (300_000, 900_000),
              "building": (2_000, 900_000), "prop": (200, 500_000)}

# Second look at a thin fraction near the tolerance (#1410). A model that is exactly at a 1% tolerance has a chance
# of about 1 in 1,000 to give less than 0.3% or more than 2% in 1,500 samples (Poisson, mean 15). The standard
# error at 1% is 0.26% with 1,500 samples and 0.06% with 30,000.
NEAR_LIMIT = (0.3, 2.0)         # times the tolerance
REFINED_SAMPLES = 30_000


def to_trimesh(m):
    mesh = m.to_mesh()
    v = np.asarray(mesh.vert_properties)[:, :3].astype(np.float64)
    f = np.asarray(mesh.tri_verts).astype(np.int64)
    return trimesh.Trimesh(vertices=v, faces=f, process=False)


def wall_thickness(m, tm, n=1500, seed=0, reach=20.0, cone=25.0, k=6, skip_below_z=None):
    """Shape-diameter thickness: for random surface samples, the median length of k + 1 inward
    rays (one along the inward normal, k spread on a cone of half-angle `cone` degrees).
    The median ignores rays that only graze an adjacent relief step or groove corner, while a
    genuinely thin plate or rod gives short rays in every direction. Uses Manifold's ray cast.
    skip_below_z: sample only the surface above this height (the engraved text on the base underside
    is relief on a solid base, not free-standing walls); n samples are still returned, so the count
    on the figure does not depend on the area below (#350)."""
    if skip_below_z is None:
        pts, fi = trimesh.sample.sample_surface(tm, n, seed=seed)
    else:
        # Sample only faces that reach above skip_below_z, oversample, then keep the first n points
        # above it, so the sample count and its spread over the figure do not depend on how much
        # area lies below (the engraving changes that area; #350).
        fidx = np.nonzero(tm.vertices[tm.faces][:, :, 2].max(axis=1) >= skip_below_z)[0]
        sub = trimesh.Trimesh(vertices=tm.vertices, faces=tm.faces[fidx], process=False)
        pts, sfi = trimesh.sample.sample_surface(sub, 2 * n, seed=seed)
        keep = np.nonzero(pts[:, 2] >= skip_below_z)[0][:n]
        pts, fi = pts[keep], fidx[sfi[keep]]
    nrm = tm.face_normals[fi]
    c, s_ = np.cos(np.radians(cone)), np.sin(np.radians(cone))
    d0 = -nrm
    a = np.cross(d0, np.where(np.abs(d0[:, :1]) < 0.9, [[1.0, 0, 0]], [[0, 1.0, 0]]))
    a /= np.linalg.norm(a, axis=1, keepdims=True)
    b = np.cross(d0, a)
    dirs = [d0] + [c * d0 + s_ * (np.cos(t) * a + np.sin(t) * b) for t in np.linspace(0, 2 * np.pi, k, endpoint=False)]
    o = pts - nrm * 1e-3
    ends = o[:, None] + np.stack(dirs, axis=1) * reach      # (samples, k + 1, 3); a ray without a hit counts as `reach`
    hit = ends.copy()
    for i, (start, rays) in enumerate(zip(o.tolist(), ends.tolist())):
        for j, end in enumerate(rays):
            hits = m.ray_cast(start, end)
            if hits:
                hit[i, j] = hits[0].position
    return np.median(np.linalg.norm(hit - o[:, None], axis=2), axis=1)


def thin_fraction(m, tm, limit, tolerance, n=1500, skip_below_z=None, share=1.0):
    """(thin fraction, thickness samples): the fraction of `share` of the surface that is thinner than `limit` mm.
    n random samples settle a model that is far from the tolerance. Near it, the answer would depend on
    where they land (0.6-2.0% for one piece over 20 seeds, against a limit of 1%), so the model is measured
    again with REFINED_SAMPLES (#1410)."""
    th = wall_thickness(m, tm, n=n, skip_below_z=skip_below_z)
    thin = share * float(np.mean(th < limit)) if len(th) else 1.0
    if NEAR_LIMIT[0] * tolerance <= thin <= NEAR_LIMIT[1] * tolerance:
        th = wall_thickness(m, tm, n=REFINED_SAMPLES, skip_below_z=skip_below_z)
        thin = share * float(np.mean(th < limit))
    return thin, th


def surface_split(tm, z):
    """(area of faces whose centroid is at or above z, downward-projected area of faces below z).
    Below z only downward-facing area is counted, projected onto the XY plane: engraving the
    underside adds vertical groove walls and moves floors up, neither of which changes it."""
    cz = tm.triangles_center[:, 2]
    up = cz >= z
    a = tm.area_faces
    nz = tm.face_normals[:, 2]
    return float(a[up].sum()), float((a[~up] * np.clip(-nz[~up], 0.0, None)).sum())


def validate(m, footprint_radius=None, size_class="M", min_feature=None, thin_tolerance=0.01,
             footprint_box=None, skip_below_z=None, plain=None):
    """Returns (ok, report dict). footprint_radius: max XY distance from the origin.
    footprint_box: (xmin, xmax, ymin, ymax) alternative for square footprints.
    plain: the same model before its key was engraved. Wall thickness is then measured on it, so that the
    engraving does not move the random samples and tip a model that is close to the tolerance; every other
    check is made on m.
    Draft quality is a preview, not a print file: as the triangle range is not enforced there, the
    thin-sample tolerance is doubled, because coarser voxels and circle segments put more samples on
    facet corners and groove lips (#83). Print quality keeps the full limit."""
    mf = config.min_feature() if min_feature is None else min_feature
    st = m.status()
    rep = {"status": getattr(st, "name", str(st)), "tris": m.num_tri()}
    parts = m.decompose()
    rep["bodies"] = len(parts)
    tm = to_trimesh(m)
    rep["watertight"] = bool(tm.is_watertight)
    rep["stl_mb"] = round((84 + 50 * len(tm.faces)) / 1e6, 1)
    v = tm.vertices
    if footprint_radius is not None:
        rep["footprint_r"] = round(float(np.sqrt(v[:, 0] ** 2 + v[:, 1] ** 2).max()), 2)
    if footprint_box is not None:
        rep["footprint_xy"] = [round(float(x), 2) for x in (v[:, 0].min(), v[:, 0].max(), v[:, 1].min(), v[:, 1].max())]
    tol = thin_tolerance * (2.0 if config.QUALITY == "draft" else 1.0)
    if plain is not None:
        thin, th = thin_fraction(plain, to_trimesh(plain), 0.9 * mf, tol)
    elif skip_below_z is None:
        thin, th = thin_fraction(m, tm, 0.9 * mf, tol)
    else:
        # Fixed sample count on the figure, so the engraving cannot change it (#350). The thin
        # fraction is then taken over the whole surface, with the base underside counted as solid:
        # its downward-projected area equals the base disc whether engraved or not. That keeps the
        # pre-engraving meaning of the tolerance (underside in the denominator).
        a_fig, a_under = surface_split(tm, skip_below_z)
        share = a_fig / (a_fig + a_under)
        thin, th = thin_fraction(m, tm, 0.9 * mf, tol, n=3000, skip_below_z=skip_below_z, share=share)
        rep["thin_frac_figure"] = round(float(np.mean(th < 0.9 * mf)), 4) if len(th) else 1.0
    rep["thick_p1"] = round(float(np.percentile(th, 1)), 2) if len(th) else 0.0
    rep["thin_frac"] = round(thin, 4)
    rep["thin_samples"] = len(th)
    lo, hi = tm.bounds
    rep["size"] = [round(float(x), 1) for x in hi - lo]
    lo_t, hi_t = TRI_LIMITS[size_class]
    checks = {
        "status": st == Error.NoError,
        "watertight": rep["watertight"],
        "single_body": rep["bodies"] == 1,
        "thickness": thin <= tol,
        "tri_range": config.QUALITY == "draft" or lo_t <= rep["tris"] <= hi_t,
        "stl_size": rep["stl_mb"] <= 50.0,
    }
    if footprint_radius is not None:
        checks["footprint"] = rep["footprint_r"] <= footprint_radius + 0.05
    if footprint_box is not None:
        x0, x1, y0, y1 = footprint_box
        fx = rep["footprint_xy"]
        checks["footprint"] = fx[0] >= x0 - 0.05 and fx[1] <= x1 + 0.05 and fx[2] >= y0 - 0.05 and fx[3] <= y1 + 0.05
    rep["checks"] = checks
    return all(checks.values()), rep
