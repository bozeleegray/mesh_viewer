"""Map YAML loading and the cell model (terrain raster, trees, blocked and
difficult squares), plus the dnd-minis roster/prop registries read straight
from the dnd-minis sources (so sizes are never hard-coded here)."""
import math
import os
import re
from collections import deque

import yaml

from maplib import organic as O
from maplib.grid import (COLS, ROWS, cell, cell_name, neighbours8, path_cells, region_cells, ring_cells,
                         rng_for)

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)                         # dnd-maps/
REPO = os.path.dirname(ROOT)
MINIS = os.path.join(REPO, "dnd-minis", "src")
MAPS_DIR = os.path.join(ROOT, "maps")

# Terrain kinds: colour key, low-ink hatch style, movement rules.
TERRAIN = {
    "forest_floor": dict(fill="forest_floor", hatch=None, difficult=False, blocked=False, smooth=False),
    "grass": dict(fill="grass", hatch=None, difficult=False, blocked=False, smooth=True),
    "trail": dict(fill="dirt", hatch="dots", difficult=False, blocked=False, smooth=True),
    "road": dict(fill="dirt", hatch="dots", difficult=False, blocked=False, smooth=False),
    "cobbles": dict(fill="stone", hatch="cross", difficult=False, blocked=False, smooth=False),
    "ridge_top": dict(fill="ridge_top", hatch=None, difficult=False, blocked=False, smooth=False),
    "bank": dict(fill="bank", hatch="hachure", difficult=True, blocked=False, smooth=False),
    "stream": dict(fill="water_shallow", hatch="waves", difficult=True, blocked=False, smooth=True),
    "water_shallow": dict(fill="water_shallow", hatch="waves", difficult=True, blocked=False, smooth=True),
    "water_deep": dict(fill="water_deep", hatch="waves2", difficult=True, blocked=False, smooth=True,
                       swim=True),
    "undergrowth": dict(fill="undergrowth", hatch="dots", difficult=True, blocked=False, smooth=True),
    "mud": dict(fill="mud", hatch="dots", difficult=True, blocked=False, smooth=True),
    "sand": dict(fill="sand", hatch=None, difficult=False, blocked=False, smooth=True),
    "snow": dict(fill="snow", hatch=None, difficult=False, blocked=False, smooth=True),
    "stone_floor": dict(fill="stone", hatch=None, difficult=False, blocked=False, smooth=False),
    "rock_wall": dict(fill="stone_dark", hatch="cross", difficult=False, blocked=True, smooth=False),
    "chasm": dict(fill="ink", hatch="cross", difficult=False, blocked=True, smooth=False),
    # village kinds (#402)
    "field": dict(fill="field", hatch="diag", difficult=False, blocked=False, smooth=False),
    "hedge": dict(fill="canopy_dark", hatch="dots", difficult=False, blocked=True, smooth=False),
    "palisade": dict(fill="wood_dark", hatch="cross", difficult=False, blocked=True, smooth=False),
    # waist-high stakes (#44): half cover, difficult to cross, no block to movement or sight
    "stakes": dict(fill="wood", hatch="cross", difficult=True, blocked=False, smooth=False),
    # ruin kinds (#46): standing wall (three-quarters cover, blocks), broken wall (half cover,
    # difficult to climb over, figures can stand on it) and rubble. `sight`: casts shadows on layer 07.
    "wall_high": dict(fill="stone", hatch="cross", difficult=False, blocked=True, smooth=False, sight=True),
    "wall_low": dict(fill="stone_dark", hatch="diag", difficult=True, blocked=False, smooth=False),
    "rubble": dict(fill="stone_dark", hatch="dots", difficult=True, blocked=False, smooth=True),
    # river kinds (#417): reed beds are difficult and lightly obscure; gravel bars are normal ground
    "reeds": dict(fill="reed", hatch="dots", difficult=True, blocked=False, smooth=True),
    "gravel": dict(fill="gravel", hatch="dots", difficult=False, blocked=False, smooth=True),
    # coast kinds (#421): rock pools and weed-slick boulders on the beach are difficult
    "rock_pool": dict(fill="water_shallow", hatch="waves", difficult=True, blocked=False, smooth=True),
    "beach_rocks": dict(fill="stone", hatch="dots", difficult=True, blocked=False, smooth=True),
    # reef: rocks awash in the surf (difficult); kelp: deep water, swim, lightly obscured (#914)
    "reef": dict(fill="stone", hatch="dots", difficult=True, blocked=False, smooth=True),
    "kelp": dict(fill="water_deep", hatch="waves2", difficult=True, blocked=False, smooth=True, swim=True),
    # infernal kinds (#1447): lava blocks movement unless a bridge or causeway spans it; the citadel wall also blocks sight
    "ash": dict(fill="ash", hatch=None, difficult=False, blocked=False, smooth=True),
    "ash_drift": dict(fill="ash", hatch="dots", difficult=True, blocked=False, smooth=True),
    "basalt": dict(fill="basalt", hatch=None, difficult=False, blocked=False, smooth=False),
    "lava": dict(fill="lava", hatch="waves2", difficult=False, blocked=True, smooth=True),
    "citadel_wall": dict(fill="basalt_dark", hatch="cross", difficult=False, blocked=True, smooth=False, sight=True),
    # mountain and desert kinds (#39, #47): loose stone, loose snow and quicksand are difficult
    "scree": dict(fill="stone_dark", hatch="dots", difficult=True, blocked=False, smooth=True),
    "loose_snow": dict(fill="snow", hatch=None, difficult=True, blocked=False, smooth=True),
    "quicksand": dict(fill="mud", hatch="dots", difficult=True, blocked=False, smooth=True),
    # kinds of the capital, Japan and jungle villages (#33, #34, #1634): box-edged flower beds and flooded rice are difficult
    "court": dict(fill="gravel", hatch=None, difficult=False, blocked=False, smooth=False),
    "flowerbed": dict(fill="canopy_light", hatch="dots", difficult=True, blocked=False, smooth=False),
    "paddy": dict(fill="reed", hatch="diag", difficult=True, blocked=False, smooth=False),
    # village kinds of the arctic and desert sets (#32, #36): thin ice is a hazard, dunes are difficult, walls block sight
    "sea_ice": dict(fill="ice", hatch=None, difficult=False, blocked=False, smooth=True),
    "thin_ice": dict(fill="ice", hatch="cross", difficult=False, blocked=False, smooth=True),
    "ice_wall": dict(fill="ice", hatch="cross", difficult=False, blocked=True, smooth=False, sight=True),
    "packed_earth": dict(fill="dirt", hatch=None, difficult=False, blocked=False, smooth=True),
    "dune": dict(fill="sand", hatch="dots", difficult=True, blocked=False, smooth=True),
    "town_wall": dict(fill="dirt_dark", hatch="cross", difficult=False, blocked=True, smooth=False, sight=True),
    # village kinds of the mountain, swamp and forest sets (#31, #37, #38)
    "alpine": dict(fill="alpine", hatch=None, difficult=False, blocked=False, smooth=True),
    "cliff_band": dict(fill="stone_dark", hatch="cross", difficult=False, blocked=True, smooth=False),
    "crag": dict(fill="stone_dark", hatch="cross", difficult=True, blocked=False, smooth=True),
    "hot_spring": dict(fill="water_shallow", hatch="waves", difficult=True, blocked=False, smooth=True),
    "murk": dict(fill="water_murk", hatch=None, difficult=True, blocked=False, smooth=True),
    "deep_murk": dict(fill="water_murk_deep", hatch="waves2", difficult=True, blocked=False, smooth=True, swim=True),
    "islet": dict(fill="islet", hatch=None, difficult=False, blocked=False, smooth=True),
    "moss_floor": dict(fill="moss_floor", hatch=None, difficult=False, blocked=False, smooth=True),
    "root_tangle": dict(fill="trunk", hatch="dots", difficult=True, blocked=False, smooth=True),
    "rock_step": dict(fill="stone_dark", hatch="cross", difficult=False, blocked=True, smooth=False),
    # underground kinds (#40, #42): dripstone fields (half cover), slick pool rims, spongy fungus mat,
    # firm lichen paths and the spore field (a hazard on spongy ground)
    "stalagmites": dict(fill="stone", hatch="dots", difficult=True, blocked=False, smooth=False),
    "wet_rock": dict(fill="stone_dark", hatch="dots", difficult=True, blocked=False, smooth=False),
    "sponge": dict(fill="fungus_glow", hatch="dots", difficult=True, blocked=False, smooth=True),
    "lichen": dict(fill="moss", hatch=None, difficult=False, blocked=False, smooth=True),
    "spore_field": dict(fill="fungus_glow", hatch="dots", difficult=True, blocked=False, smooth=True),
}


# Art-only edge noise (squares) for natural kinds drawn from cell data; built
# kinds stay crisp. The rules raster never uses this noise.
ORGANIC = {
    "grass": 0.35, "trail": 0.16, "road": 0.12, "stream": 0.22, "water_shallow": 0.25, "water_deep": 0.25,
    "undergrowth": 0.35, "mud": 0.3, "sand": 0.3, "snow": 0.3, "bank": 0.18, "ridge_top": 0.2,
    "forest_floor": 0.3, "field": 0.04, "hedge": 0.08, "reeds": 0.3, "gravel": 0.25,
    "ash_drift": 0.3, "lava": 0.16, "basalt": 0.0, "citadel_wall": 0.0,
    "court": 0.03, "flowerbed": 0.0, "paddy": 0.06,
    "rubble": 0.3, "rock_pool": 0.2, "beach_rocks": 0.25, "reef": 0.3, "kelp": 0.3,
    "scree": 0.3, "loose_snow": 0.18, "quicksand": 0.15,
    "sea_ice": 0.25, "thin_ice": 0.2, "packed_earth": 0.25, "dune": 0.15, "ice_wall": 0.0, "town_wall": 0.0,
    "crag": 0.12, "hot_spring": 0.1, "islet": 0.0, "root_tangle": 0.2, "cliff_band": 0.0, "rock_step": 0.0,
}


# ------------------------------------------------------------ registries
_ROSTER_RE = re.compile(r'^\s+"(\w+)":\s*\(\s*"(\w+)",\s*"[^"]*",\s*"([TSMLH])"', re.M)
_PROP_RE = re.compile(r'^\s+"(\w+)":\s*\(\s*"[^"]*",\s*\((\d+),\s*(\d+)\)', re.M)
_BASES_RE = re.compile(r'^BASES\s*=\s*(\{[^}]*\})', re.M)
_META_DIAM_RE = re.compile(r'^META\s*=\s*\{[^}]*"diam":\s*([\d.]+)', re.M)


def roster():
    """{key: base diameter mm} for every figure in dnd-minis src/catalog.py
    (build_detail.py adds detail builds of the same keys, sizes from ROSTER)."""
    src = open(os.path.join(MINIS, "catalog.py")).read()
    bases = eval(_BASES_RE.search(open(os.path.join(MINIS, "minilib.py")).read()).group(1))
    out = {k: bases[size] for k, cat, size in _ROSTER_RE.findall(src)}
    detail = open(os.path.join(MINIS, "build_detail.py")).read()
    for k, mod in re.findall(r'"(\w+)":\s*"detailed\.(\w+)"', detail):
        if k in out:
            continue
        # detail-only key: base size from the model's META (diam in mm), else unknown
        p = os.path.join(MINIS, "detailed", mod + ".py")
        m = _META_DIAM_RE.search(open(p).read()) if os.path.exists(p) else None
        out[k] = float(m.group(1)) if m else None
    return out


def props():
    """{key: (w, h)} footprints from dnd-minis src/village/props.py."""
    src = open(os.path.join(MINIS, "village", "props.py")).read()
    return {k: (int(w), int(h)) for k, w, h in _PROP_RE.findall(src)}


def footprints():
    """{key: {'w', 'h', 'issue'}} building sizes from the village set issues."""
    p = os.path.join(ROOT, "footprints.yaml")
    return (yaml.safe_load(open(p)) or {}) if os.path.exists(p) else {}


# ------------------------------------------------------------ model
def _cells_of(spec):
    """Cells of a terrain/feature spec: rect, rects, ring, path, cells."""
    out = set()
    if "rect" in spec:
        out |= region_cells(spec["rect"])
    for r in spec.get("rects", []):
        out |= region_cells(r)
    if "ring" in spec:
        out |= ring_cells(spec["ring"])
    if "path" in spec:
        out |= path_cells(spec["path"], int(spec.get("width", 1)))
    for c in spec.get("cells", []):
        out.add(cell(c))
    if "minus" in spec:
        for r in spec["minus"]:
            out -= region_cells(r)
    return out


def building_nw(b):
    """North-west square of a building entry {key, issue, col, row, w, h, rot}."""
    return cell("%s%d" % (b["col"], int(b["row"])))


def _geom_of(spec, named):
    """Smooth geometry (grid units) for natural area specs, else None:
    curve (spline path with width), poly (closed spline outline), blob(s),
    band_of (band of `width` squares inside a named area), line (straight
    wall segments with `width`), outline (straight-sided polygon), arc (ring sector or disc)."""
    g = _geom_raw(spec, named)
    if g is not None and spec.get("within"):
        g = O.fix(g.intersection(named[spec["within"]]))
    return g


def _geom_raw(spec, named):
    if "curve" in spec:
        return O.curve_polygon(spec["curve"], float(spec.get("width", 2)))
    if "poly" in spec:
        return O.poly_outline(spec["poly"])
    if "blob" in spec or "blobs" in spec:
        bl = spec.get("blobs") or [spec["blob"]]
        rng = rng_for(str(bl), "blob")
        return O.union([O.poly_outline(O.blob_points(b["center"], b["radius"], rng, 9, b.get("irregular", 0.2)))
                        for b in bl])
    if "line" in spec:
        return O.wall_band(spec["line"], float(spec.get("width", 1.45)))
    if "outline" in spec:
        return O.fix(O.Polygon(spec["outline"]))
    if "arc" in spec:
        a = spec["arc"]
        return O.arc_band(a["center"], a["radii"], a.get("from", 0), a.get("to", 360))
    if "band_of" in spec:
        g = named[spec["band_of"]]
        if g is None:
            raise ValueError("band_of %r: that area has no natural geometry" % spec["band_of"])
        return O.fix(g.difference(g.buffer(-float(spec.get("width", 1)))))
    return None


class MapModel:
    def __init__(self, data):
        self.d = data
        self.key = data["key"]
        self.base = data.get("base", "grass")
        self.kind = {(c, r): self.base for c in range(COLS) for r in range(ROWS)}
        self.areas = []            # (kind, cells, spec) in draw order
        self.geom = {}             # area index -> smooth shapely geometry (natural specs only)
        self.named_geom = {}
        for spec in data.get("terrain", []):
            if spec["kind"] not in TERRAIN:
                raise ValueError("unknown terrain kind %r" % spec["kind"])
            g = _geom_of(spec, self.named_geom)
            cs = O.cells_in(g) if g is not None else _cells_of(spec)
            if g is not None:
                self.geom[len(self.areas)] = g
            if spec.get("name"):
                self.named_geom[spec["name"]] = g
            self.areas.append((spec["kind"], cs, spec))
            for c in cs:
                self.kind[c] = spec["kind"]
        # overlaps of later water on earlier paths are fords
        self.ford = set()
        kinds_seen = {}
        for kind, cs, spec in self.areas:
            if TERRAIN[kind]["fill"].startswith("water"):
                for c in cs:
                    if kinds_seen.get(c) in ("trail", "road"):
                        self.ford.add(c)
            for c in cs:
                kinds_seen[c] = kind
        self.features = data.get("features", [])
        self.feature_cells = {}
        for f in self.features:
            self.feature_cells[f["name"]] = _cells_of(f)
        self.encounters = data.get("encounters", [])
        self.party = data.get("party", [])
        self.secrets = data.get("secrets", [])
        self.buildings = data.get("buildings", [])
        self.callouts = data.get("beginner", {}).get("callouts", [])
        self._place_trees()

    # ---------------------------------------------------- trees
    def protected(self):
        """Squares that must stay free of trees (markers, features, clear list)."""
        out = set()
        rost = roster()
        for e in self.encounters:
            c0 = cell(e["at"])
            n = 2 if (rost.get(e["key"]) or 25) >= 50 else 1
            n = 3 if (rost.get(e["key"]) or 25) >= 75 else n
            out |= {(c0[0] + i, c0[1] + j) for i in range(n) for j in range(n)}
        for p in self.party:
            out.add(cell(p["at"]))
        for s in self.secrets:
            for c in s.get("cells", [s.get("at")]):
                if c:
                    out.add(cell(c))
        for cs in self.feature_cells.values():
            out |= cs
        for c in self.d.get("trees", {}).get("clear", []):
            out |= region_cells(c)
        for b in self.buildings:
            out |= self.building_cells(b, door_clear=True)
        return out

    def _place_trees(self):
        t = self.d.get("trees", {})
        self.free_trees = None
        if t.get("placement") == "free":
            return self._place_trees_free(t)
        dens = t.get("density", {})
        rng = rng_for(self.key, "trees")
        prot = self.protected()
        clump = O.Noise2D(rng_for(self.key, "clumps"), scale=t.get("clump_scale", 5.0), octaves=2)
        trees = {}
        for c in t.get("fixed", []):
            trees[cell(c)] = "fixed"
        cand = [(c, r) for r in range(ROWS) for c in range(COLS)]
        rng.shuffle(cand)
        for cr in cand:
            k = self.kind[cr]
            p = dens.get(k, 0.0)
            if p <= 0 or cr in prot or cr in trees:
                continue
            if any(n in trees for n in neighbours8(*cr)):
                continue
            # clumps and glades: density modulated by low-frequency noise
            p *= max(0.2, min(1.5, 0.45 + 1.4 * (clump(cr[0] + 0.5, cr[1] + 0.5) - 0.3)))
            if rng.random() < p:
                trees[cr] = "rand"
        share = t.get("conifer_share", 0.0)
        cone = O.Noise2D(rng_for(self.key, "conifers"), scale=7.0, octaves=1)
        self.trees = {}
        self.tree_style = {}       # cell -> (canopy radius in squares, dx, dy)
        open_kinds = {k for k, v in dens.items() if v > 0}
        for cr in sorted(trees):
            local = share * 2.0 * cone(cr[0] + 0.5, cr[1] + 0.5)
            self.trees[cr] = "conifer" if rng.random() < local else "broadleaf"
            edge = any(self.kind.get(n, self.base) not in open_kinds for n in neighbours8(*cr))
            r = rng.uniform(0.45, 0.6) if edge else rng.choice([rng.uniform(0.6, 0.78), rng.uniform(0.72, 0.95)])
            self.tree_style[cr] = (r, rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2))

    def _place_trees_free(self, t):
        """Trees at free (off-grid) positions: dart throwing with a spacing
        that scales with crown size, density by terrain kind modulated by
        low-frequency noise (groves and glades). Crowns overlap into woods;
        for the rules a tree blocks only the square holding its trunk."""
        dens = t.get("density", {})
        rng = rng_for(self.key, "freetrees")
        prot = self.protected()
        for it in self.d.get("dressing", []):       # set pieces keep their square free of trunks
            at = it["at"]
            prot.add((int(at[0]), int(at[1])) if isinstance(at, list) else cell(at))
        clump = O.Noise2D(rng_for(self.key, "clumps"), scale=t.get("clump_scale", 5.0), octaves=2)
        cone = O.Noise2D(rng_for(self.key, "conifers"), scale=7.0, octaves=1)
        share = t.get("conifer_share", 0.0)
        spacing = float(t.get("spacing", 0.78))
        rmin, rmax = t.get("radius", [0.75, 1.35])
        pts = []                       # (x, y, R, kind)
        for x, y in t.get("fixed_at", []):
            pts.append((float(x), float(y), rng.uniform(rmin, rmax) * 1.1, "broadleaf"))
        bucket = {}

        def near(x, y, R):
            for i in range(int(x) - 3, int(x) + 4):
                for j in range(int(y) - 3, int(y) + 4):
                    for (qx, qy, qR) in bucket.get((i, j), ()):
                        if (qx - x) ** 2 + (qy - y) ** 2 < (spacing * (R + qR)) ** 2:
                            return True
            return False

        for (x, y, R, _) in pts:
            bucket.setdefault((int(x), int(y)), []).append((x, y, R))

        def prot_dist(x, y):
            """Distance from (x, y) to the nearest protected square (<= 2.5)."""
            best = 2.5
            for i in range(int(x) - 2, int(x) + 3):
                for j in range(int(y) - 2, int(y) + 3):
                    if (i, j) in prot:
                        dx = max(i - x, 0, x - (i + 1))
                        dy = max(j - y, 0, y - (j + 1))
                        best = min(best, math.hypot(dx, dy))
            return best

        tries = int(COLS * ROWS * float(t.get("tries", 7)))
        for _ in range(tries):
            x, y = rng.uniform(-0.9, COLS + 0.9), rng.uniform(-0.9, ROWS + 0.9)
            cr = (min(COLS - 1, max(0, int(x))), min(ROWS - 1, max(0, int(y))))
            p = dens.get(self.kind[cr], 0.0)
            if p <= 0:
                continue
            inside = 0 <= x < COLS and 0 <= y < ROWS
            if inside and (int(x), int(y)) in prot:
                continue
            p *= max(0.0, min(1.6, 0.35 + 1.6 * (clump(x, y) - 0.3)))
            if rng.random() > p:
                continue
            R = rng.uniform(rmin, rmax) if rng.random() < 0.7 else rng.uniform(rmin * 0.6, rmin)
            # keep crowns off markers, features and clear areas
            R = min(R, prot_dist(x, y) + 0.2)
            # crowns over open kinds stay small (edge trees)
            if any(dens.get(self.kind.get((cr[0] + dx, cr[1] + dy), self.base), 0) <= 0
                   for dx in (-1, 0, 1) for dy in (-1, 0, 1)):
                R = min(R, rng.uniform(0.55, 0.85))
            if R < 0.38 or near(x, y, R):
                continue
            kind = "conifer" if rng.random() < share * 2.0 * cone(x, y) else "broadleaf"
            pts.append((x, y, R, kind))
            bucket.setdefault((int(x), int(y)), []).append((x, y, R))
        self.free_trees = [(x, y, R, k, i) for i, (x, y, R, k) in enumerate(pts)]
        self.trees = {}
        self.tree_style = {}
        for x, y, R, k, i in self.free_trees:
            if 0 <= x < COLS and 0 <= y < ROWS:
                self.trees[(int(x), int(y))] = k

    # ---------------------------------------------------- buildings
    def building_cells(self, b, door_clear=False):
        c0, r0 = building_nw(b)
        w, h = (b["h"], b["w"]) if b.get("rot", 0) == 90 else (b["w"], b["h"])
        out = {(c0 + i, r0 + j) for i in range(w) for j in range(h)}
        if door_clear:
            out |= self.door_squares(b)
        return out

    def door_squares(self, b):
        c0, r0 = building_nw(b)
        w, h = (b["h"], b["w"]) if b.get("rot", 0) == 90 else (b["w"], b["h"])
        out = set()
        for d in b.get("doors", []):
            side, off = d["side"], int(d.get("offset", 0))
            out.add({"n": (c0 + off, r0 - 1), "s": (c0 + off, r0 + h), "w": (c0 - 1, r0 + off),
                     "e": (c0 + w, r0 + off)}[side])
        return out

    # ---------------------------------------------------- movement raster
    def blocked(self):
        out = set(self.trees)
        for (c, k) in self.kind.items():
            if TERRAIN[k]["blocked"]:
                out.add(c)
        for f in self.features:
            if f.get("blocks"):
                out |= self.feature_cells[f["name"]]
        for b in self.buildings:
            out |= self.building_cells(b)
        for f in self.features:      # bridges re-open water squares they span
            if f.get("passable"):
                out -= self.feature_cells[f["name"]]
        for f in self.features:      # solid parts inside a passable footprint (masts, #914)
            out |= {cell(c) for c in f.get("solid", [])}
        return out

    def difficult(self):
        out = {c for c, k in self.kind.items() if TERRAIN[k]["difficult"]}
        for f in self.features:
            if f.get("difficult"):
                out |= self.feature_cells[f["name"]]
            if f.get("passable"):
                out -= self.feature_cells[f["name"]]
        return out - self.blocked()

    def route_ok(self, cells, start, end, width):
        """True if a width x width base can travel start -> end inside `cells`
        without touching a blocked square (configuration-space BFS)."""
        free = set(cells) - self.blocked()
        ok = {(c, r) for (c, r) in free
              if all((c + i, r + j) in free for i in range(width) for j in range(width))}
        s, e = cell(start), cell(end)
        s_opts = [p for p in ok if s[0] - width < p[0] <= s[0] and s[1] - width < p[1] <= s[1]]
        e_opts = {p for p in ok if e[0] - width < p[0] <= e[0] and e[1] - width < p[1] <= e[1]}
        if not s_opts or not e_opts:
            return False
        seen = set(s_opts)
        q = deque(s_opts)
        while q:
            c, r = q.popleft()
            if (c, r) in e_opts:
                return True
            for n in ((c + 1, r), (c - 1, r), (c, r + 1), (c, r - 1)):
                if n in ok and n not in seen:
                    seen.add(n)
                    q.append(n)
        return False

    def route_cells(self, rt):
        if "kinds" in rt:
            cs = {c for c, k in self.kind.items() if k in rt["kinds"]}
            if set(rt["kinds"]) & {"trail", "road"}:
                cs |= self.ford          # fords keep a trail or road continuous
            for name in rt.get("features", []):
                cs |= self.feature_cells[name]
            return cs
        return _cells_of(rt)


def load(key):
    p = os.path.join(MAPS_DIR, key + ".yaml")
    with open(p) as f:
        data = yaml.safe_load(f)
    if data.get("key") != key:
        raise ValueError("%s: key field %r does not match file name" % (p, data.get("key")))
    return MapModel(data)


def all_keys():
    return sorted(os.path.splitext(f)[0] for f in os.listdir(MAPS_DIR) if f.endswith(".yaml"))
