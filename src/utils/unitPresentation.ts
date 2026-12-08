export const unitThemes = {
  field: { label:"松绿操场", cover:"16392F", paper:"F5F9F6", accent:"215843", ink:"223A31", strip:"CAE6D4" },
  court: { label:"蓝色球场", cover:"173454", paper:"F3F7FC", accent:"24578D", ink:"1E354D", strip:"CFE0F5" },
  track: { label:"暖橙跑道", cover:"733422", paper:"FFF7F1", accent:"983F25", ink:"4A3029", strip:"F7DBC8" },
};
export type UnitTheme = keyof typeof unitThemes;

function wrapLine(text: string, limit = 68): string[] {
  const lines: string[] = [];
  let line = "", width = 0;
  for (const char of text) {
    const next = char.codePointAt(0)! > 127 ? 2 : 1;
    if (width + next > limit) {
      lines.push(line);
      line = "";
      width = 0;
    }
    line += char;
    width += next;
  }
  if (line) lines.push(line);
  return lines;
}

export function unitOutline(markdown: string) {
  const sections: { heading: string; lines: string[] }[] = [];
  let section = { heading: "教学设计", lines: [] as string[] };
  for (const raw of markdown.split(/\r?\n/)) {
    const line = raw.trim().replace(/\*\*|__/g, "");
    const heading = /^(#{1,6})\s+(.+)$/.exec(line);
    if (heading) {
      if (section.lines.length) sections.push(section);
      section = { heading: heading[2], lines: [] };
    } else if (line && !/^[-*_]{3,}$/.test(line)) {
      section.lines.push(line.replace(/^[-*+]\s+/, "• "));
    }
  }
  if (section.lines.length) sections.push(section);
  return sections;

}

function xml(text: string) {
  return text.replace(/[\u0000-\u0008\u000b\u000c\u000e-\u001f]/g,"").replace(/&/g,"&amp;")
    .replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;");
}

export function createUnitSlides(title: string, markdown: string, theme: UnitTheme, withDiagram: boolean, layout: "cards" | "notes" = "cards"): string[] {
  const palette = unitThemes[theme];
  const sections = unitOutline(markdown);
  if (!sections.length) return [];
  const slides: string[] = [];
  const rect = (x:number,y:number,w:number,h:number,color:string) =>
    `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="#${color}"/>`;
  const text = (value:string,x:number,y:number,size:number,color:string,bold=false) =>
    `<text x="${x}" y="${y}" font-size="${size}" font-family="Microsoft YaHei" fill="#${color}" font-weight="${bold?"bold":"normal"}">${xml(value)}</text>`;
  const add = (body:string,background=palette.paper) => slides.push(
    `<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720" viewBox="0 0 1280 720">${rect(0,0,1280,720,background)}${body}</svg>`
  );
  const heading = (value:string) => rect(0,0,1280,12,palette.accent) +
    wrapLine(value).map((line,index)=>text(line,72,88+36*index,32,palette.accent,true)).join("");
  add(rect(840,0,440,720,palette.accent) + rect(840,113,300,6,palette.strip) +
    rect(840,597,300,6,palette.strip) +
    wrapLine(title,30).slice(0,6).map((line,index)=>text(line,72,192+60*index,46,"FFFFFF",true)).join(""),palette.cover);
  for(let i=0;i<sections.length;i+=8) {
    add(heading(i ? "教学目录（续）" : "教学目录")+sections.slice(i,i+8).map((chapter,index)=>
      text(String(i+index+1).padStart(2,"0"),80,152+62*index,20,palette.accent,true) +
      text(wrapLine(chapter.heading)[0],147,152+62*index,23,palette.ink)
    ).join(""));
  }
  if (withDiagram) {
    const basketball = /篮球|变向换手|换手运球/.test(title + " " + markdown.slice(0, 400));
    const run=!basketball && /快速跑|短跑|50\s*米/.test(title+" "+markdown.slice(0,400));
    const rope=!run && /跳绳/.test(title+" "+markdown.slice(0,400));
    if (basketball) {
      const laneLabels = ["低运球接近", "标志点前降重心", "推拍换手并跨步", "向另一侧加速"];
      add(heading("体前变向换手运球 · 四路分站") +
        laneLabels.map((label, index) => {
          const x = 68 + index * 290;
          return rect(x, 198, 262, 257, palette.strip) +
            text(label, x + 16, 248, 21, palette.ink, true) +
            text(["●  →  →", "→  ◆", "◆  ↗  ●", "●  →  终点"][index], x + 16, 358, 35, palette.accent, true);
        }).join("") +
        text("每条练习路线重复四个步骤，同伴从边线观察并轮换。", 68, 523, 26, palette.ink) +
        text("前一人离开练习区后再出发；返回时走边线。", 68, 578, 23, palette.ink));
    } else {
    const boxes = run ? [[74,230,190,200,"候练区"],[284,230,594,90,"第一道  起点 → 终点"],[284,340,594,90,"第二道  起点 → 终点"],[899,230,300,200,"减速区"]] :
      (rope ? ["无绳节奏","单摇过绳","连续跳绳","同伴观察"] : ["集合与示范","分组练习","等候与观察"]).map((label,index,all)=>[74+index*(1130/all.length),230,1090/all.length,200,label]);
    add(heading(run?"快速跑 · 场地与轮换":rope?"跳绳 · 分组练习站":"体育活动 · 场地分区")+
      boxes.map(([x,y,w,h,label])=>rect(Number(x),Number(y),Number(w),Number(h),palette.strip)+
        text(String(label),Number(x)+20,Number(y)+53,24,palette.ink,true)).join("")+
      text(run?"返回路线 ← 走回起点，避免横穿跑道":"听口令分组轮换，留出安全练习距离。",75,506,26,palette.ink));
    }
  }
  for (const {heading: label,lines} of sections) {
    if (layout === "cards") {
      const phases = lines.filter(line => /^• (准备|基本|结束)部分（\d+分钟）：/.test(line));
      const showLessonFlow = /^第\s*\d+\s*课时/.test(label) && phases.length === 3;
      if (showLessonFlow) {
        add(heading(label) + phases.map((phase, index) => {
          const [stage, ...description] = phase.slice(2).split("：");
          const x = 72 + index * 384;
          return rect(x, 172, 368, 427, palette.strip) + rect(x, 172, 368, 64, palette.accent) +
            text(stage, x + 18, 212, 23, "FFFFFF", true) +
            wrapLine(description.join("："), 30).map((line, row) =>
              text(line, x + 18, 280 + row * 32, 21, palette.ink)
            ).join("");
        }).join(""));
      }
      const cards = lines.filter(line => !showLessonFlow || !phases.includes(line)).flatMap(line => {
        const rows = wrapLine(line.replace(/^•\s*/, ""), 43);
        return Array.from({ length: Math.ceil(rows.length / 4) }, (_, i) => rows.slice(i * 4, i * 4 + 4));
      });
      for (let i = 0; i < cards.length; i += 4) {
        add(heading(label + (showLessonFlow ? " · 目标与评价" : i ? "（续）" : "")) + cards.slice(i, i + 4).map((rows, index) => {
          const x = 72 + (index % 2) * 580;
          const y = 160 + Math.floor(index / 2) * 244;
          return rect(x, y, 550, 218, palette.strip) +
            rect(x, y, 5, 218, palette.accent) +
            text(String(i + index + 1).padStart(2, "0"), x + 20, y + 31, 16, palette.accent, true) +
            rows.map((line, j) => text(line, x + 20, y + 66 + j * 35, 22, palette.ink, j === 0)).join("");
        }).join(""));
      }
      continue;
    }
    const rows=lines.flatMap(line => wrapLine(line));
    for(let i=0;i<rows.length;i+=10) add(heading(label+(i?"（续）":""))+rows.slice(i,i+10).map((line,j)=>
      text(line,75,174+j*48,24,palette.ink)
    ).join(""));
  }
  return slides;
}
