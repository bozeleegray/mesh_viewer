"""Set dressing (#475): worn paths from doors to roads, yard props chosen by
building type, hand-placed set pieces from the map YAML, and ground scatter.

Dressing is decorative: it never blocks a square, and placement keeps it off
footprints, door squares, encounter markers, trees and
features. Hand-placed items may sit on roads only with `on_road: true`.

YAML:
  dressing:
    - {prop: brazier, at: [1.5, 15.5]}               # grid position (x east, y south)
    - {prop: bunting, at: [23, 17], rot: 35, length: 9, on_road: true}
  auto_dressing: true                                  # yard props + paths + scatter
"""
import math
from collections import deque

from reportlab.lib.colors import HexColor

from maplib.grid import cell, rng_for

OPEN_KINDS = {"grass", "forest_floor", "ridge_top", "field", "sand", "snow", "mud"}
ROAD_KINDS = {"road", "cobbles", "trail", "stone_floor"}


def _props():
    out = {}
    import camp
    import infernal
    import chasm
    import landscapes
    import props_nature
    import props_village
    import settings
    import villages
    out.update(props_village.PROPS)
    out.update(props_nature.PROPS)
    out.update(settings.PROPS)
    out.update(camp.PROPS)
    out.update(infernal.PROPS)
    out.update(chasm.PROPS)
    out.update(villages.PROPS)
    out.update(landscapes.PROPS)
    out["barrels"] = _barrels
    return out


def _barrels(cv, x, y, s, rng=None, rot=0.0, **kw):
    import structures
    for dx, dy in ((-0.2, 0.18), (0.2, 0.15), (0.0, -0.2)):
        structures._barrel(cv, x + dx * s, y + dy * s, s, r=0.17)


# yard props per building type: (prop, w, h, kw, where) where = back | side | any
YARD = {
    "home": [("woodpile", 1, 1, {}, "side"), ("kitchen_garden", 2, 1, {"w": 1.7, "h": 0.8}, "back"),
             ("laundry_line", 2, 1, {"length": 1.6}, "any")],
    "hall": [("handcart", 1, 1, {}, "side"), ("barrels", 1, 1, {}, "back"), ("bench", 1, 1, {}, "any")],
    "forge": [("coal_pile", 1, 1, {}, "side"), ("trough", 1, 1, {}, "any"), ("woodpile", 1, 1, {}, "back")],
    "temple": [("gravestone", 1, 1, {"style": 2}, "back"), ("gravestone", 1, 1, {"style": 0}, "back"),
               ("gravestone", 1, 1, {"style": 1}, "back"), ("gravestone", 1, 1, {"style": 0}, "back"),
               ("flower_patch", 1, 1, {"r": 0.4}, "side")],
    "tower": [("archery_target", 1, 1, {}, "any"), ("training_dummy", 1, 1, {}, "any")],
    "barn": [("hay_bale", 1, 1, {}, "side"), ("hay_bale", 1, 1, {}, "side"), ("trough", 1, 1, {}, "any")],
    "mill": [("sacks", 1, 1, {}, "side"), ("sacks", 1, 1, {"n": 3}, "any")],
}
BY_KEY = {   # extra or replacement props for specific keys
    "rustic_apothecary": [("beehives", 1, 1, {}, "back"), ("flower_patch", 1, 1, {"r": 0.4}, "side")],
    "rustic_bakery": [("woodpile", 1, 1, {}, "side"), ("sacks", 1, 1, {}, "back")],
    "rustic_butcher": [("barrels", 1, 1, {}, "side"), ("trough", 1, 1, {}, "back")],
    "rustic_cooper": [("barrels", 1, 1, {}, "side"), ("barrels", 1, 1, {}, "back"), ("lumber_stack", 1, 1, {}, "any")],
    "rustic_pottery": [("jars", 1, 1, {}, "side"), ("jars", 1, 1, {"n": 4}, "back")],
    "rustic_carpenter": [("lumber_stack", 1, 1, {}, "side"), ("lumber_stack", 1, 1, {}, "back"), ("stump", 1, 1, {}, "any")],
    "rustic_brewhouse": [("barrels", 1, 1, {}, "side"), ("sacks", 1, 1, {}, "back")],
    "rustic_tannery": [("drying_rack", 1, 1, {}, "back"), ("tannery_vat", 1, 1, {}, "side"),
                       ("tannery_vat", 1, 1, {}, "any"), ("drying_rack", 1, 1, {}, "any")],
    "rustic_farmyard": [("chickens", 2, 1, {"n": 6}, "any")],
    "rustic_granary": [("sacks", 1, 1, {}, "any")],
    "rustic_stable": [("hay_bale", 1, 1, {}, "side"), ("trough", 1, 1, {}, "any")],
    "general_store": [("produce_crates", 1, 1, {}, "any")],
    "market_stall": [],
    "well": [],
    "rustic_toll_bridge": [],
    "rustic_palisade_gate": [],
    "rustic_windmill": [("sacks", 1, 1, {}, "any")],
    "rustic_farmhouse": [("woodpile", 1, 1, {}, "side"), ("kitchen_garden", 2, 1, {"w": 1.7, "h": 0.8}, "back"),
                         ("laundry_line", 2, 1, {"length": 1.6}, "any")],
}


class Dresser:
    def __init__(self, m):
        import structures
        self.m = m
        self.kind_of = structures._kind
        self.taken = set()
        self.blocked = set(m.blocked())
        self.doors = set()
        for b in m.buildings:
            self.doors |= m.door_squares(b)
        self.markers = set()
        from mapdata import roster
        rost = roster()
        for e in m.encounters:
            c0 = cell(e["at"])
            n = 3 if (rost.get(e["key"]) or 25) >= 75 else 2 if (rost.get(e["key"]) or 25) >= 50 else 1
            self.markers |= {(c0[0] + i, c0[1] + j) for i in range(n) for j in range(n)}
        for p in m.party:
            self.markers.add(cell(p["at"]))
        for sc in m.secrets:
            if sc.get("at"):
                self.markers.add(cell(sc["at"]))
        self.features = set()
        for cs in m.feature_cells.values():
            self.features |= cs
        self.items = []          # (prop, gx, gy, rot, kw)
        self.paths = []          # [(gx, gy), ...]
        self.path_cells = set()

    # ---------------------------------------------------- rules
    def forbidden(self):
        return self.blocked | self.doors | self.markers | self.features

    def free(self, c, on_road=False):
        if not (0 <= c[0] < 46 and 0 <= c[1] < 34):
            return False
        if c in self.forbidden() or c in self.taken:
            return False
        k = self.m.kind.get(c, self.m.base)
        if on_road:
            return True
        return k in OPEN_KINDS and c not in self.path_cells

    # ---------------------------------------------------- paths
    def build_paths(self):
        m = self.m
        road = {c for c, k in m.kind.items() if k in ROAD_KINDS}
        walk = {c for c, k in m.kind.items() if k in OPEN_KINDS or k in ROAD_KINDS}
        walk -= self.blocked
        for b in m.buildings:
            for d in sorted(m.door_squares(b)):
                if d in road or d not in walk or m.kind.get(d) == "sand":
                    continue
                prev = {d: None}
                q = deque([d])
                end = None
                while q:
                    c = q.popleft()
                    if c in road:
                        end = c
                        break
                    for n in ((c[0] + 1, c[1]), (c[0] - 1, c[1]), (c[0], c[1] + 1), (c[0], c[1] - 1)):
                        if n in walk and n not in prev and len(prev) < 4000:
                            prev[n] = c
                            q.append(n)
                if end is None:
                    continue
                chain = []
                c = end
                while c is not None:
                    chain.append(c)
                    c = prev[c]
                chain.reverse()
                if len(chain) > 12:
                    continue
                self.path_cells |= set(chain[:-1])
                self.paths.append([(c[0] + 0.5, c[1] + 0.5) for c in chain])

    # ---------------------------------------------------- yards
    def _ring(self, b, dist):
        m = self.m
        cells = m.building_cells(b)
        xs = [c[0] for c in cells]
        ys = [c[1] for c in cells]
        c0, c1, r0, r1 = min(xs) - dist, max(xs) + dist, min(ys) - dist, max(ys) + dist
        out = {"n": [], "s": [], "e": [], "w": []}
        for c in range(c0, c1 + 1):
            out["n"].append((c, r0))
            out["s"].append((c, r1))
        for r in range(r0 + 1, r1):
            out["w"].append((c0, r))
            out["e"].append((c1, r))
        return out

    def place_yards(self):
        m = self.m
        opposite = {"n": "s", "s": "n", "e": "w", "w": "e"}
        for i, b in enumerate(m.buildings):
            rng = rng_for(m.key, "yard%d" % i)
            key = b["key"]
            plan = BY_KEY.get(key, YARD.get(self.kind_of(key), []))
            doors = b.get("doors", [])
            dside = doors[0]["side"] if doors else "s"
            back = opposite[dside]
            sides = [k for k in "nsew" if k not in (dside, back)]
            for prop, w, h, kw, where in plan:
                order = {"back": [back] + sides, "side": sides + [back], "any": sides + [back]}[where]
                placed = False
                for dist in (1, 2):
                    ring = self._ring(b, dist)
                    for side in order:
                        cands = ring[side][:]
                        rng.shuffle(cands)
                        for c in cands:
                            fit = self._fit(c, w, h, side)
                            if fit:
                                self._take(prop, fit, kw, side, rng)
                                placed = True
                                break
                        if placed:
                            break
                    if placed:
                        break

    def _fit(self, c, w, h, side):
        """Cells for a w x h prop anchored at c, laid along the wall side."""
        if side in ("e", "w"):
            w, h = h, w
        cells = [(c[0] + i, c[1] + j) for i in range(w) for j in range(h)]
        return cells if all(self.free(x) for x in cells) else None

    def _take(self, prop, cells, kw, side, rng, on_road=False):
        self.taken |= set(cells)
        xs = [c[0] for c in cells]
        ys = [c[1] for c in cells]
        gx = (min(xs) + max(xs) + 1) / 2.0
        gy = (min(ys) + max(ys) + 1) / 2.0
        along_x = (max(xs) - min(xs)) >= (max(ys) - min(ys))
        rot = (0 if along_x else 90) + (rng.uniform(-12, 12) if len(cells) == 1 else 0)
        self.items.append((prop, gx, gy, rot, dict(kw)))

    # ---------------------------------------------------- scatter and set pieces
    def scatter(self):
        m = self.m
        rng = rng_for(m.key, "scatter")
        cand = [(c, r) for r in range(34) for c in range(46)]
        rng.shuffle(cand)
        n = 0
        for c in cand:
            if n >= 46:
                break
            if not self.free(c) or m.kind.get(c, m.base) not in ("grass", "forest_floor"):
                continue
            if any((c[0] + i, c[1] + j) in self.taken for i in (-1, 0, 1) for j in (-1, 0, 1)):
                continue
            prop = rng.choice(["flower_patch", "flower_patch", "rocks", "stump", "flower_patch"])
            self.taken.add(c)
            self.items.append((prop, c[0] + 0.5 + rng.uniform(-0.15, 0.15), c[1] + 0.5 + rng.uniform(-0.15, 0.15),
                               rng.uniform(0, 360), {"r": 0.35} if prop == "flower_patch" else {"n": 2}
                               if prop == "rocks" else {}))
            n += 1

    def hand_placed(self):
        for it in self.m.d.get("dressing", []):
            gx, gy = (it["at"] if isinstance(it["at"], list)
                      else (cell(it["at"])[0] + 0.5, cell(it["at"])[1] + 0.5))
            kw = {k: v for k, v in it.items() if k not in ("prop", "at", "rot", "on_road", "over_blocked", "note")}
            kw = {k: (HexColor(v) if isinstance(v, str) and v.startswith("#") else v) for k, v in kw.items()}
            self.items.append((it["prop"], float(gx), float(gy), float(it.get("rot", 0)), kw))
            self.taken.add((int(gx), int(gy)))

    def run(self):
        self.hand_placed()
        if self.m.d.get("auto_dressing"):
            self.build_paths()
            if self.m.d["auto_dressing"] != "paths":     # door paths and scatter only (#35)
                self.place_yards()
            self.scatter()
        return self


def dresser(m):
    if getattr(m, "_dresser", None) is None:
        m._dresser = Dresser(m).run()
    return m._dresser


# ------------------------------------------------------------ drawing
def draw_paths(cv, ctx):
    """Worn dirt tracks from doors to the road (layer 01, before trees)."""
    from reportlab.lib.colors import HexColor
    d = dresser(ctx.m)
    s = ctx.s
    rng = rng_for(ctx.m.key, "paths")
    cv.saveState()
    cv.setLineCap(1)
    cv.setLineJoin(1)
    for pts in d.paths:
        jit = [(x + rng.uniform(-0.12, 0.12), y + rng.uniform(-0.12, 0.12)) for x, y in pts]
        jit[0] = pts[0]
        jit[-1] = pts[-1]
        for lw, col, a in ((0.5, "#8a6a42", 0.25), (0.36, "#b8935f", 0.75), (0.12, "#d2b07c", 0.5)):
            p = cv.beginPath()
            p.moveTo(*ctx.P(*jit[0]))
            for i in range(1, len(jit)):
                if i < len(jit) - 1:
                    mx, my = (jit[i][0] + jit[i + 1][0]) / 2, (jit[i][1] + jit[i + 1][1]) / 2
                    p.curveTo(*ctx.P(*jit[i]), *ctx.P(*jit[i]), *ctx.P(mx, my))
                else:
                    p.lineTo(*ctx.P(*jit[i]))
            cv.setStrokeColor(HexColor(col))
            cv.setStrokeAlpha(a)
            cv.setLineWidth(lw * s)
            cv.drawPath(p, fill=0, stroke=1)
        # worn patch at the door
        cv.setFillColor(HexColor("#b8935f"))
        cv.setFillAlpha(0.45)
        x, y = ctx.P(*pts[0])
        cv.circle(x, y, 0.42 * s, fill=1, stroke=0)
        cv.setStrokeAlpha(1)
        cv.setFillAlpha(1)
    cv.restoreState()


def draw_items(cv, ctx):
    d = dresser(ctx.m)
    props = _props()
    s = ctx.s
    for i, (prop, gx, gy, rot, kw) in enumerate(sorted(d.items, key=lambda t: (t[2], t[1]))):
        fn = props.get(prop)
        if fn is None:
            raise ValueError("dressing: unknown prop %r" % prop)
        rng = rng_for(ctx.m.key, "prop%d%s" % (i, prop))
        fn(cv, *ctx.P(gx, gy), s, rng, rot=rot, **kw)


def check(m):
    """Errors for hand-placed dressing on forbidden squares."""
    d = Dresser(m)
    errs = []
    bad = d.blocked | d.doors | d.markers
    for it in m.d.get("dressing", []):
        gx, gy = (it["at"] if isinstance(it["at"], list)
                  else (cell(it["at"])[0] + 0.5, cell(it["at"])[1] + 0.5))
        c = (int(gx), int(gy))
        k = m.kind.get(c, m.base)
        if c in bad and not it.get("over_blocked"):
            errs.append("dressing %s at %s sits on a blocked, door or marker square" % (it["prop"], it["at"]))
        if k in ROAD_KINDS and not it.get("on_road"):
            errs.append("dressing %s at %s sits on a %s square without on_road" % (it["prop"], it["at"], k))
    return errs
