"""Compose one race x class figure.

Order of the build (each step may be a no-op for a kit):
 1. stance: the class's proportion-free stance solved for the race (`Hero.solve`)
 2. headgear choice: the class's first preference the race's head can wear
 3. class setup (garment primitives, weapon extents), class body ops (torso, limbs, footwear),
    race body ops (muscle, shell, wing roots), race head ops
 4. field: body ops, race feet (paws/hooves/talons, if any), class outfit passes (`dress`),
    class headgear parts that go under the head (a mail coif), race extras (tail, wings, skin),
    head ops, race head detail (fur, scales, hair), class headgear, class hands and weapons
 5. clip at the base top, mesh, add the textured base and the class's base props
"""
import numpy as np

from detailkit import config, rustmodel
from detailkit.bases import textured_base
from detailkit.sdf import Field

from heroes.core import Hero


def apply_ops(f, ops, pad=None):
    for op, q, k in ops:
        if pad is not None:
            q.pad = max(q.pad, pad)
        f.apply(q, op, k)


def build(race, cls, seed=1):
    """Build race x class. Returns (Manifold, Hero)."""
    hero = Hero(race, cls, seed)
    if race.RUST:
        if not cls.RUST:
            raise ValueError(f"{race.KEY} is modeled in Rust, {cls.KEY} is not: port the class first (dnd-models/README.md)")
        return rustmodel.build(rustmodel.hero_key(race, cls), hero.info), hero  # the seed follows from the key
    hero.solve(cls.stance(hero))
    hero.cover = cls.pick_headgear(hero)
    cls.setup(hero)
    ops, det = cls.body_ops(hero)
    ops = ops + race.body_ops(hero)
    hb, hd, P = race.head(hero, hero.cover)
    hero.P = P
    big = cls.prims(hero)
    allops = ops + det + hb + hd + big
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.6, np.max(his, 0) + 1.6
    for p in hero.extents:
        lo = np.minimum(lo, np.asarray(p, float) - 1.6)
        hi = np.maximum(hi, np.asarray(p, float) + 1.6)
    lo[:2] = np.minimum(lo[:2], -hero.R_top)
    hi[:2] = np.maximum(hi[:2], hero.R_top)
    lo[2] = hero.H - 1.0
    # voxel size follows the body scale: the same detail on Small figures (above the 150k triangle floor),
    # and large figures stay under the 500k ceiling
    f = Field(lo, hi, config.vox(0.125 * min(1.2, max(0.75, hero.s / 1.02))))
    hero.field = f
    apply_ops(f, ops, pad=2.5)
    apply_ops(f, det)
    if race.FEET:
        race.feet(f, hero)
    cls.dress(f, hero)
    cls.headgear_under(f, hero, P)
    race.extras(f, hero)
    apply_ops(f, hb, pad=0.5)
    apply_ops(f, hd)
    race.head_detail(f, hero, P, hero.cover)
    cls.headgear(f, hero, P)
    cls.hands(f, hero)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (hero.H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m = f.to_manifold()
    hero.info["crown"] = float(hero.J["crown"][2] - hero.H)
    base, _ = textured_base(hero.D, race.BASE or cls.BASE, seed=seed)
    out = base + m
    props = cls.base_props(hero)
    if props is not None:
        out = out + props
    hero.field = None
    return out, hero
