"""Convert a local PDF using pypdfium2, pdfplumber and Office format writers."""
import io
import sys
from pathlib import Path


def render(page):
    return page.render(scale=2).to_pil()


def image_stream(page):
    stream = io.BytesIO()
    render(page).save(stream, "PNG")
    stream.seek(0)
    return stream


def main():
    source, target, kind = sys.argv[1:]
    destination = Path(target)
    if kind == "xlsx":
        import pdfplumber
        from openpyxl import Workbook

        with pdfplumber.open(source) as pdf:
            book = Workbook()
            book.remove(book.active)
            for index, page in enumerate(pdf.pages, 1):
                sheet = book.create_sheet(f"Page {index}")
                for table in page.extract_tables():
                    for row in table:
                        sheet.append([str(cell or "") for cell in row])
                        for cell in sheet[sheet.max_row]:
                            cell.data_type = "s"
                    sheet.append([])
                if sheet.max_row == 1 and sheet["A1"].value is None:
                    sheet["A1"] = "Text fallback (no table detected)"
                    for line in (page.extract_text() or "").splitlines():
                        sheet.append([line])
                        sheet.cell(sheet.max_row, 1).data_type = "s"
            if not book.worksheets:
                raise ValueError("PDF has no pages")
            book.save(destination)
        return

    import pypdfium2 as pdfium
    with pdfium.PdfDocument(source) as pdf:
        if kind == "png":
            for index, page in enumerate(pdf, 1):
                render(page).save(destination / f"{Path(source).stem}-{index:03d}.png")
        elif kind == "docx":
            from docx import Document
            from docx.shared import Inches

            doc = Document()
            for index, page in enumerate(pdf):
                if index:
                    doc.add_page_break()
                text_page = page.get_textpage()
                try:
                    content = text_page.get_text_bounded().strip()
                finally:
                    text_page.close()
                if content:
                    for line in content.splitlines():
                        doc.add_paragraph(line)
                else:
                    doc.add_picture(image_stream(page), width=Inches(5.7))
            doc.save(destination)
        elif kind == "pptx":
            from pptx import Presentation

            deck = Presentation()
            for page in pdf:
                slide = deck.slides.add_slide(deck.slide_layouts[6])
                w, h = page.get_size()
                scale = min(deck.slide_width / w, deck.slide_height / h)
                width, height = int(w * scale), int(h * scale)
                slide.shapes.add_picture(image_stream(page), (deck.slide_width - width) // 2,
                                         (deck.slide_height - height) // 2,
                                         width=width, height=height)
            deck.save(destination)


if __name__ == "__main__":
    main()
