"""Layered-PDF assembly: each layer is drawn by ReportLab as its own one-page
PDF of the full sheet, turned into a Form XObject with pikepdf, and placed
on one page inside an /OC marked-content block bound to its own OCG."""
import io

import pikepdf
from pikepdf import Array, Dictionary, Name, String
from reportlab.pdfgen import canvas

from layers import FUNCS, Ctx, layers_for


def render_layer(num, sheet, model):
    buf = io.BytesIO()
    cv = canvas.Canvas(buf, pagesize=(sheet.W, sheet.H), invariant=1, pageCompression=1)
    cv.setTitle("layer %02d" % num)
    FUNCS[num](cv, Ctx(sheet, model))
    cv.showPage()
    cv.save()
    return buf.getvalue()


def paint_order(num):
    """Interiors (22) are painted straight after the footprints (04), so that roofs, grid, labels, building keys
    and DM markers stay visible on top of them. The layer panel keeps the order of the table."""
    return 4.5 if num == 22 else num


def compose(sheet, model, out_path):
    dst = pikepdf.new()
    dst.add_blank_page(page_size=(sheet.W, sheet.H))
    page = dst.pages[0]
    xobjs = Dictionary()
    props = Dictionary()
    ocgs, on, off, no_print_ocgs = [], [], [], []
    content = []
    keep = []                         # keep source PDFs open until save
    for num, name, default_on, no_print in layers_for(model):
        src = pikepdf.open(io.BytesIO(render_layer(num, sheet, model)))
        keep.append(src)
        form = src.pages[0].as_form_xobject()
        fx = dst.copy_foreign(form)
        ocg_d = Dictionary(Type=Name.OCG, Name=String(name))
        if no_print:   # only DM layers carry print usage: never printed by default
            ocg_d.Usage = Dictionary(Print=Dictionary(PrintState=Name.OFF))
        ocg = dst.make_indirect(ocg_d)
        ocgs.append(ocg)
        (on if default_on else off).append(ocg)
        if no_print:
            no_print_ocgs.append(ocg)
        xobjs[Name("/Fx%d" % num)] = fx
        props[Name("/OC%d" % num)] = ocg
        content.append((paint_order(num), "/OC /OC%d BDC q /Fx%d Do Q EMC" % (num, num)))
    page.Resources = Dictionary(XObject=xobjs, Properties=props)
    page.Contents = dst.make_stream(("\n".join(c for _, c in sorted(content)) + "\n").encode())
    dst.Root.OCProperties = Dictionary(
        OCGs=Array(ocgs),
        D=Dictionary(
            Name=String("Default"),
            BaseState=Name.ON,
            Order=Array(ocgs),
            ON=Array(on),
            OFF=Array(off),
            RBGroups=Array([Array([ocgs[0], ocgs[1]])]),
            AS=Array([
                Dictionary(Event=Name.Print, Category=Array([Name.Print]), OCGs=Array(no_print_ocgs)),
            ]),
        ),
    )
    dst.Root.PageMode = Name.UseOC
    dst.docinfo[Name.Title] = String(model.d["title"])
    dst.docinfo[Name.Subject] = String("dnd-maps layered battle map (%s)" % model.key)
    dst.save(out_path, deterministic_id=True, compress_streams=True,
             object_stream_mode=pikepdf.ObjectStreamMode.generate)
    for s in keep:
        s.close()


def set_visibility(src_path, dst_path, on_names):
    """Copy of a layered PDF with exactly the named layers ON (for previews)."""
    with pikepdf.open(src_path) as pdf:
        D = pdf.Root.OCProperties.D
        ocgs = list(pdf.Root.OCProperties.OCGs)
        D.ON = Array([o for o in ocgs if str(o.Name) in on_names])
        D.OFF = Array([o for o in ocgs if str(o.Name) not in on_names])
        if "/AS" in D:
            del D["/AS"]
        for o in ocgs:
            if "/Usage" in o:
                del o["/Usage"]
        pdf.save(dst_path, deterministic_id=True)
