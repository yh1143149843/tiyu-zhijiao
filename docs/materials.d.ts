export interface Lesson {
  title: string;
  level: string;
  edition: string;
  goal: string;
  setup: string;
  warmup: string;
  practice: string;
  challenge: string;
  safety: string;
  check: string;
  task: string;
  reflection: string;
}

export const levels: string[];
export const lessons: Lesson[];
export function sections(lesson: Lesson, kind: string): { title: string; body: string }[];
