import PptxGenJS from "pptxgenjs";
import JSZip from "jszip";

/** Export the same artwork used by the preview as editable slide objects. */
export async function exportPptx(slides: string[], fade = false, notes: string[] = []) {
  const deck = new PptxGenJS();
  deck.layout = "LAYOUT_WIDE";
  const parse = new DOMParser();
  const units = 96;
  for (const [index,svg] of slides.entries()) {
    const slide = deck.addSlide();
    if (notes[index]) slide.addNotes(notes[index]);
    for (const element of Array.from(parse.parseFromString(svg, "image/svg+xml").documentElement.children)) {
      const number = (name: string) => Number(element.getAttribute(name));
      const x = number("x") / units;
      const y = number("y") / units;
      const color = element.getAttribute("fill")?.slice(1) ?? "000000";
      if (element.localName === "rect") {
        slide.addShape(deck.ShapeType.rect, {
          x, y, w: number("width") / units, h: number("height") / units,
          fill: { color }, line: { transparency: 100 },
        });
      } else if (element.localName === "text") {
        const size = number("font-size");
        slide.addText(element.textContent ?? "", {
          x, y: y - size / units, w: (1280 - number("x")) / units, h: size * 1.3 / units,
          color, fontSize: size * 0.75, fontFace: element.getAttribute("font-family") ?? "Microsoft YaHei",
          bold: element.getAttribute("font-weight") === "bold",
          margin: 0, valign: "middle", wrap: false, lang: "zh-CN",
        });
      }
    }
  }
  const buffer = await deck.write({ outputType: "arraybuffer", compression: true }) as ArrayBuffer;
  if (fade) {
    const archive = await JSZip.loadAsync(buffer);
    for (const slide of archive.file(/^ppt\/slides\/slide\d+\.xml$/)) {
      const xml = await slide.async("text");
      archive.file(slide.name, xml.replace("</p:sld>", '<p:transition spd="med"><p:fade/></p:transition></p:sld>'));
    }
    return Array.from(await archive.generateAsync({ type: "uint8array", compression: "DEFLATE" }));
  }
  return Array.from(new Uint8Array(buffer));
}
