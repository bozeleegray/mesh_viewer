"""Registry of the Royal Capital (#33), Japan-Inspired Village (#34) and Jungle Temple City (#1634) art: one module per
setting with RENDERS, LOWINK, FEATURES, PROPS and LEGEND; what they share is in artkit.py.

A new setting needs one module with these tables and its name in MODULES."""
import capital
import infernal as I
import japan
import jungle
import natural as N
import artkit as A
from maplib.grid import rng_for
from maplib.palette import C

MODULES = (capital, japan, jungle)
RENDERS, LOWINK, FEATURES, PROPS, CROWNS = {}, {}, dict(A.FEATURES), {}, {}
for _m in MODULES:
    RENDERS.update(_m.RENDERS)
    LOWINK.update(_m.LOWINK)
    FEATURES.update(_m.FEATURES)
    PROPS.update({k: I._prop(fn) for k, fn in _m.PROPS.items()})
    CROWNS.update(getattr(_m, "CROWNS", {}))


def draw_area(cv, ctx, kind, g, spec, idx, lowink):
    r = spec["render"]
    if lowink:
        from layers import _hatch
        N.stroke_geom(cv, ctx, g, C["lowink_line"], 1.0)
        if r in LOWINK:
            _hatch(cv, ctx, N.gpath(cv, ctx, g), LOWINK[r], C["lowink_hatch"], lw=0.5, geom=g)
        return
    RENDERS[r](cv, ctx, g, spec, rng_for(ctx.m.key, "settings%d" % idx))


def draw_feature(cv, ctx, f):
    FEATURES[f["type"]](cv, ctx, f, rng_for(ctx.m.key, f["name"]))


def crown_style(m):
    """Drawing function of the woods for `trees: {style: ...}`, or None."""
    return CROWNS.get(m.d.get("trees", {}).get("style"))


def legend_items(cv, ctx, sq):
    s = ctx.s
    have = {"render": {sp.get("render") for _, _, sp in ctx.m.areas}, "feature": {f["type"] for f in ctx.m.features},
            "prop": {it["prop"] for it in ctx.m.d.get("dressing", [])}}
    out = []
    for m in MODULES:
        for what, name, label, col, rim in m.LEGEND:
            if name not in have[what]:
                continue

            def draw(x, y, col=col, rim=rim):
                sq(cv, x, y, s, col)
                if rim is not None:
                    cv.setFillColor(rim)
                    cv.rect(x - 0.14 * s, y - 0.14 * s, 0.28 * s, 0.28 * s, fill=1, stroke=0)
            out.append((label, draw))
    trees = [f for f in ctx.m.features if f["type"] == "planted"]
    if trees:
        style = trees[0].get("style", "lime")

        def tree(x, y):
            class At:
                def P(self, gx, gy):
                    return x + gx * s, y - gy * s
            At.s = s
            A.tree(cv, At(), 0, 0, 0.3, rng_for("legend", style), style, False)
        out.append(("Planted tree: half cover (+2 AC)", tree))
    return out
