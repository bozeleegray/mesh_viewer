"""Global build mode: quality (draft | print) and print target (resin | FDM)."""
QUALITY = "print"
FDM = False
# Exit status of the build programs if every file was written but a printability check failed. Any other status but 0 means
# that the build stopped, and files may be missing (src/engine.rs). Python itself uses 1, argparse 2.
CHECKS_FAILED = 3


def set_mode(quality="print", fdm=False):
    global QUALITY, FDM
    if quality not in ("draft", "print"):
        raise ValueError("quality must be 'draft' or 'print'")
    QUALITY, FDM = quality, bool(fdm)


def vox(h):
    """Voxel edge (mm) for a print-quality value h."""
    return h * (2.5 if QUALITY == "draft" else 1.0)


def seg(n):
    """Circular segment count for CSG primitives."""
    return max(16, n // 4) if QUALITY == "draft" else n


def min_feature():
    """Smallest allowed feature size (mm): 0.6 resin, 1.0 FDM."""
    return 1.0 if FDM else 0.6


def r_feature(r):
    """Radius of a thin feature, clamped to the print target's minimum."""
    return max(r, min_feature() / 2.0)


def r_haft(r):
    """Radius of a haft, tail, leg tip or web strand: >= 0.9 mm resin, >= 1.0 mm FDM."""
    return max(r, (1.0 if FDM else 0.9) / 2.0)


def fdm_min(x, m=1.1):
    """Dimension of a thin plate, rib, ridge or land: unchanged on resin, at least m (mm) in FDM mode."""
    return max(x, m) if FDM else x


def fdm_pick(resin, fdm):
    """Value for the current print target."""
    return fdm if FDM else resin
