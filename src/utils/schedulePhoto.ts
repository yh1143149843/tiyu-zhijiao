import type { ScheduleBlank, ScheduleCellPayload } from "../types";

interface Word { text: string; x: number; y: number; height: number }
export interface PhotoGrid { words: Word[]; vertical: number[]; horizontal: number[] }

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
  const columns = grid.vertical.filter((x, i, all) => !i || x - all[i - 1] > 12);
  const rows = grid.horizontal.filter((y, i, all) => !i || y - all[i - 1] > 10);
  const cells: ScheduleCellPayload[] = [];
  const blanks: ScheduleBlank[] = [];
  if (columns.length < 6 || columns.length > 9 || rows.length < 3) return { cells, blanks };
  // The first detected vertical line can be the outer border or the left edge of Monday.
  if (columns.length >= 7 && columns[1] - columns[0] < (columns[2] - columns[1]) * .7) columns.shift();
  if (columns.length < 6 || columns.length > 8) return { cells, blanks };
  let period = 0;
  for (let row = 1; row < rows.length - 1; row++) {
    const words = grid.words.filter(word => word.y > rows[row] && word.y < rows[row + 1]);
    const label = textLines(words.filter(word => word.x < columns[0])).join("");
    const right = words.filter(word => word.x > columns[0]);
    const interval = /间隔|休息|课间|午餐|眼操/.test(label);
    if (interval) {
      const text = textLines(right).join(" ");
      if (text && period) blanks.push({ after: period, text });
      continue;
    }
    const number = label.match(/(?:第)?(\d+)节?/);
    period = number ? Number(number[1]) : period + 1;
    for (let col = 0; col < columns.length - 1; col++) {
      const lines = textLines(right.filter(word => word.x > columns[col] && word.x < columns[col + 1]))
        .filter(line => /[\p{L}\p{N}]/u.test(line));
      if (!lines.length) continue;
      const details = lines.map(line => line.normalize("NFKC"));
      const isClassLine = (line: string) => /^.{0,6}[级級]\d{0,3}[班皿]?$/.test(line);
      const range = /^([01]?\d|2[0-3])[:.,、]?(\d{2})[. ]*(?:—|–|-|一|~)[. ]*([01]?\d|2[0-3])[:.,、]?(\d{2})$/;
      const subject = details.find(line => !isClassLine(line) && !range.test(line) && !/^\d[\d:：、.,一—]*(?:[\p{L}][\d:：、.,一—]+){0,3}$/u.test(line)) ?? "";
      const className = details.find(isClassLine) ?? "";
      const note = details.filter(line => line !== subject && line !== className).map(line => {
        const time = line.match(range);
        return time && Number(time[2]) < 60 && Number(time[4]) < 60
          ? `${time[1]}:${time[2]}—${time[3]}:${time[4]}` : line;
      }).join(" ");
      cells.push({ day_of_week: col + 1, period, subject, class_name: className, location: "", note });
    }
  }
  return { cells, blanks };
}
