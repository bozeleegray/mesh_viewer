"""Find a TrueType font on Linux, macOS or Windows.

The models were designed with DejaVu Sans, which most Linux systems have but macOS and Windows
do not. Each lookup tries DejaVu first (so output on machines that have it is unchanged), then
the closest sans-serif the OS ships: Arial on macOS and Windows, Liberation Sans on Linux.
Put DejaVuSans.ttf / DejaVuSans-Bold.ttf in a `fonts` folder next to `src/` to use DejaVu anywhere.
"""
import functools
import os

from PIL import ImageFont

_HERE = os.path.dirname(os.path.abspath(__file__))
_LOCAL = os.path.join(_HERE, "..", "..", "fonts")

_CANDIDATES = {
    True: [
        "DejaVuSans-Bold.ttf",
        os.path.join(_LOCAL, "DejaVuSans-Bold.ttf"),
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
        "/Library/Fonts/Arial Bold.ttf",
        "C:/Windows/Fonts/arialbd.ttf",
        "Arial Bold.ttf",
        "arialbd.ttf",
    ],
    False: [
        "DejaVuSans.ttf",
        os.path.join(_LOCAL, "DejaVuSans.ttf"),
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/Library/Fonts/Arial.ttf",
        "C:/Windows/Fonts/arial.ttf",
        "Arial.ttf",
        "arial.ttf",
    ],
}


@functools.lru_cache(maxsize=None)
def font_path(bold=False):
    """First candidate PIL can open (bare names are looked up in the OS font folders)."""
    for p in _CANDIDATES[bold]:
        try:
            ImageFont.truetype(p, 12)
            return p
        except OSError:
            pass
    raise OSError(f"no usable {'bold ' if bold else ''}sans-serif font found; tried: "
                  + ", ".join(_CANDIDATES[bold]))


def truetype(px, bold=False):
    """A real outline font. Raises OSError if none is installed (engraving needs one)."""
    return ImageFont.truetype(font_path(bold), px)


def label_font(px, bold=False):
    """For preview labels: a real font if there is one, else PIL's built-in bitmap font."""
    try:
        return truetype(px, bold)
    except OSError:
        return ImageFont.load_default()
