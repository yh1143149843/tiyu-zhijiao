import type { ScheduleBlank, ScheduleCellPayload } from "../types";

interface Word { text: string; x: number; y: number; height: number }
export interface PhotoGrid { preview?:string; words: Word[]; vertical: number[]; horizontal: number[] }

function textLines(words: Word[]): string[] {
  const rows: Word[][] = [];
  for (const word of [...words].sort((a, b) => a.y - b.y)) {
    const row = rows[rows.length - 1];
    if (row && word.y - row[0].y < Math.max(4, word.height * .55)) row.push(word);
    else rows.push([word]);
  }
  return rows.map(row => row.sort((a, b) => a.x - b.x).map(word => word.text).join(""));
}

export function recognizeGrid(grid: PhotoGrid) {
  let columns = grid.vertical.filter((x, i, all) => !i || x - all[i - 1] > 12);
  let rows = grid.horizontal.filter((y, i, all) => !i || y - all[i - 1] > 10);
  const cells: ScheduleCellPayload[] = [];
  const blanks: ScheduleBlank[] = [];
  const headers = grid.words.filter(w=>/^(周|星期|礼拜)[一二三四五六日天]$/.test(w.text)).sort((a,b)=>a.x-b.x);
  const labels = grid.words.filter(w=>/^(第?[一二三四五六七八九十\d]+节|上午|中午|下午|早训|午训)$/.test(w.text)
    && (!headers.length || w.x<headers[0].x)).sort((a,b)=>a.y-b.y);
  if(headers.length>=5 && headers.length<=7){
    const step=(headers.at(-1)!.x-headers[0].x)/(headers.length-1);
    columns=Array.from({length:headers.length+1},(_,i)=>headers[0].x+(i-.5)*step);
    const top=headers[0].y;
    const headRow=rows.findIndex((v,i)=>v<top && rows[i+1]>top);
    if(headRow>=0) rows=rows.slice(headRow);
    if(labels.length && (headRow<0 || rows.length<labels.length+2 || labels.some(l=>l.y>rows.at(-1)!))){
      const centers=[top,...labels.map(l=>l.y).filter(y=>y>top)];
      rows=[0,...centers.slice(1).map((v,i)=>(centers[i]+v)/2),Infinity];
    }
  } else {
    if(columns.length<6 || columns.length>10)return {cells,blanks};
    if(columns.length>=7 && (columns.length===7 || columns.length===9 ||
      columns[1]-columns[0]<(columns[2]-columns[1])*.7)) columns.shift();
  }
  if(columns.length<6 || columns.length>8 || rows.length<3)return {cells,blanks};
  const times:Record<number,string>={};
  let period = 0;
  for (let row = 1; row < rows.length - 1; row++) {
    const words = grid.words.filter(word => word.y > rows[row] && word.y < rows[row + 1]);
    const label = textLines(words.filter(word => word.x < columns[0])).join("");
    const right = words.filter(word => word.x > columns[0]);
    const time=label.normalize("NFKC").replace(/\s/g,"").match(/(\d{1,2}:\d{2})[~～—–一-](\d{1,2}:\d{2})/);
    const slot=time ? time[1]+"—"+time[2] : "";
    const interval = /间隔|休息|课间|午餐|眼操/.test(label) || (!label.match(/节|上午|中午|下午/) && right.some(w=>/课间|眼操|眼保健操|午餐/.test(w.text)));
    if (interval) {
      const text = textLines(right).join(" ");
      if (text) blanks.push({ after: period, text: text+(slot?"（"+slot+"）":"") });
      continue;
    }
    const extra=/上午|中午|下午|早训|午训/.test(label);
    const number = label.replace(/\d{1,2}[:：].*$/,"").replace(/[一二三四五六七八九十]/g,c=>String(" 一二三四五六七八九十".indexOf(c))).match(/(?:第)?(\d+)节?/);
    const start=cells.length;
    if(!extra) period = number ? Number(number[1]) : period + 1;
    if(!extra && slot)times[period]=slot;
    for (let col = 0; col < columns.length - 1; col++) {
      const lines = textLines(right.filter(word => word.x > columns[col] && word.x < columns[col + 1]))
        .filter(line => /[\p{L}\p{N}]/u.test(line));
      if (!lines.length) continue;
      const details = lines.map(line => line.normalize("NFKC").replace(/^\((.*班)\)$/,"$1"));
      const isClassLine = (line: string) => /班$/.test(line) || /^.{0,6}[级級]\d{0,3}[班皿]?$/.test(line);
      const range = /^([01]?\d|2[0-3])[:.,、]?(\d{2})[. ]*(?:—|–|-|一|~)[. ]*([01]?\d|2[0-3])[:.,、]?(\d{2})$/;
      const subject = details.find(line => !isClassLine(line) && !range.test(line) && !/^\d[\d:：、.,一—]*(?:[\p{L}][\d:：、.,一—]+){0,3}$/u.test(line)) ?? "";
      const className = details.find(isClassLine) ?? "";
      const note = details.filter(line => line !== subject && line !== className).map(line => {
        const time = line.match(range);
        return time && Number(time[2]) < 60 && Number(time[4]) < 60
          ? `${time[1]}:${time[2]}—${time[3]}:${time[4]}` : line;
      }).join(" ");
      cells.push({ day_of_week: col + 1, period:extra?Math.max(period,1):period, subject, class_name: className, location: "", note:note||slot });
    }
    if(extra) blanks.push({after:period,text:label,cells:cells.splice(start)});
  }
  if(blanks.length && Object.keys(times).length)blanks[0].periodTimes=times;
  return { cells, blanks };
}
