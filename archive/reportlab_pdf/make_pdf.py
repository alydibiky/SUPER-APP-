"""Archived 2026-12-06: the first PDF maker (ReportLab, no Arabic). Replaced by the browser-engine
maker (PDF-U1, pdf_html.py). To bring it back: paste make_pdf into app/sidecar/files/maker.py
and point MAKERS["pdf"] at it."""

def make_pdf(spec, path, template):
    if any(ARABIC.search(t) for t in all_texts(spec)) or spec.get("rtl"):
        # Arabic in a PDF needs letter shaping and right-to-left order: waiting for Ali's choice
        raise Refused("arabic_pdf")
    from reportlab.lib import colors
    from reportlab.lib.pagesizes import A4
    from reportlab.lib.styles import getSampleStyleSheet
    from reportlab.platypus import ListFlowable, ListItem, Paragraph, SimpleDocTemplate, Spacer, Table, TableStyle
    from xml.sax.saxutils import escape
    st = getSampleStyleSheet()
    story, books = [], []
    if spec.get("title"):
        story.append(Paragraph(escape(str(spec["title"])[:300]), st["Title"]))
    for b in spec.get("blocks") or []:
        if "h1" in b:
            story.append(Paragraph(escape(str(b["h1"])[:300]), st["Heading1"]))
        elif "h2" in b:
            story.append(Paragraph(escape(str(b["h2"])[:300]), st["Heading2"]))
        elif "p" in b:
            story.append(Paragraph(escape(str(b["p"])), st["BodyText"]))
        elif "bullets" in b:
            story.append(ListFlowable([ListItem(Paragraph(escape(str(x)), st["BodyText"])) for x in b["bullets"][:500]], bulletType="bullet"))
        elif "table" in b:
            rows = b["table"].get("rows") or []
            if not rows:
                continue
            book = table_book(rows, f"Table{len(books) + 1}")
            books.append(book)
            sheet = list(book.sheets)[0]
            ncol = max(len(r) for r in rows)
            data = [[cell_text(book, sheet, r, c, *(cell_raw(row[c - 1]) if c <= len(row) else (None, {}))) for c in range(1, ncol + 1)] for r, row in enumerate(rows, 1)]
            t = Table(data, repeatRows=1)
            t.setStyle(TableStyle([("GRID", (0, 0), (-1, -1), 0.5, colors.grey), ("FONTNAME", (0, 0), (-1, 0), "Helvetica-Bold"),
                                   ("VALIGN", (0, 0), (-1, -1), "TOP")]))
            story.append(t)
        story.append(Spacer(1, 6))
    SimpleDocTemplate(path, pagesize=A4, title=str(spec.get("title") or "")[:200]).build(story or [Spacer(1, 1)])
    return merge_books(books)


