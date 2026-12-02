-- 教师课表:星期×节次网格 + 课表附件(图片/Excel/Word 原样保存)
CREATE TABLE IF NOT EXISTS schedule_cells (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  day_of_week INTEGER NOT NULL,
  period INTEGER NOT NULL,
  subject TEXT NOT NULL DEFAULT '',
  class_name TEXT NOT NULL DEFAULT '',
  location TEXT NOT NULL DEFAULT '',
  note TEXT NOT NULL DEFAULT '',
  UNIQUE (day_of_week, period)
);

CREATE TABLE IF NOT EXISTS schedule_files (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  file_name TEXT NOT NULL,
  stored_name TEXT NOT NULL,
  file_type TEXT NOT NULL DEFAULT '',
  uploaded_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);
