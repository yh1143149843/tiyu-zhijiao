import PptxGenJS from "pptxgenjs";
import JSZip from "jszip";

/** Export the same artwork used by the preview as editable slide objects. */
export async function exportPptx(slides: string[], { fade = false } = {}) {
  const deck = new PptxGenJS();
  deck.layout = "LAYOUT_WIDE";
  const parse = new DOMParser();
  const units = 96;
  for (const svg of slides) {
    const root = parse.parseFromString(svg, "image/svg+xml").documentElement;
    if (root.localName !== "svg" || root.namespaceURI !== "http://www.w3.org/2000/svg") {
      throw new Error("课件预览格式无效，无法导出。");
    }
    const slide = deck.addSlide();
    for (const element of Array.from(root.children)) {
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
  if (!fade) return Array.from(new Uint8Array(buffer));

  // PresentationML orders the transition after cSld/clrMapOvr, before any timing/extLst.
  // Generate this with the bundled exporter so no Python runtime is needed to enable it.
  const zip = await JSZip.loadAsync(buffer);
  const namespace = "http://schemas.openxmlformats.org/presentationml/2006/main";
  const serialize = new XMLSerializer();
  for (let i = 1; i <= slides.length; i++) {
    const path = `ppt/slides/slide${i}.xml`;
    const file = zip.file(path);
    if (!file) throw new Error(`无法读取课件第 ${i} 页。`);
    const doc = parse.parseFromString(await file.async("string"), "application/xml");
    if (doc.documentElement.namespaceURI !== namespace || doc.documentElement.localName !== "sld") {
      throw new Error(`第 ${i} 页的课件格式无效。`);
    }
    const transition = doc.createElementNS(namespace, "p:transition");
    transition.setAttribute("spd", "med");
    transition.appendChild(doc.createElementNS(namespace, "p:fade"));
    const next = Array.from(doc.documentElement.children).find(child =>
      child.namespaceURI === namespace && ["timing", "extLst"].includes(child.localName));
    doc.documentElement.insertBefore(transition, next ?? null);
    // Serialize the root only: parsing may retain the original XML declaration.
    zip.file(path, '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>' + serialize.serializeToString(doc.documentElement));
  }
  return Array.from(await zip.generateAsync({ type: "uint8array", compression: "DEFLATE" }));
}
