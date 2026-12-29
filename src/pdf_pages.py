"""Draws the PDFs of a battle map as pictures for the map window (map_view.rs).

    python pdf_pages.py FOLDER

FOLDER holds <key>.pdf, <key>_player_sheet.pdf and <key>_dm_sheet.pdf from build_maps.py. Every page becomes
FOLDER/<number>-<title>.jpg, with the layers that are on when the PDF is opened. Uses pypdfium2, else Poppler's pdftoppm."""
import glob
import os
import shutil
import subprocess
import sys

MAP_DPI, SHEET_DPI = 120, 200      # a map square is 1 inch
KINDS = [("_player_sheet", "Player sheet", SHEET_DPI), ("_dm_sheet", "DM sheet", SHEET_DPI), ("", "Map", MAP_DPI)]


def pages(path, dpi, stem):
    """Pictures of the pages, in order, as Pillow images."""
    try:
        import pypdfium2
    except ImportError:
        if not shutil.which("pdftoppm"):
            sys.exit("the package pypdfium2 is missing; set up Python again to add it")
        from PIL import Image
        subprocess.run(["pdftoppm", "-r", str(dpi), "-png", path, stem], check=True)
        for f in sorted(glob.glob(glob.escape(stem) + "-*.png")):
            with Image.open(f) as im:
                yield im.convert("RGB")
            os.remove(f)
        return
    pdf = pypdfium2.PdfDocument(path)
    for page in pdf:
        yield page.render(scale=dpi / 72).to_pil().convert("RGB")


def main(folder):
    from PIL import Image
    Image.MAX_IMAGE_PIXELS = None  # our own files, and large
    found = []
    for path in glob.glob(os.path.join(glob.escape(folder), "*.pdf")):
        name = os.path.splitext(os.path.basename(path))[0]
        kind = next(k for k in KINDS if name.endswith(k[0]))
        found.append(((kind[1] != "Map", kind[1] != "Player sheet", name), path, kind))
    n = 0
    for _, path, (_, title, dpi) in sorted(found):
        for i, im in enumerate(pages(path, dpi, os.path.join(folder, "page"))):
            label = title if i == 0 else "%s %d" % (title, i + 1)
            im.save(os.path.join(folder, "%02d-%s.jpg" % (n, label)), quality=90, subsampling=0)
            print("page: %s, %d x %d" % (label, *im.size))
            n += 1


main(sys.argv[1])
