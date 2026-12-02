-- 教师基本信息 + 获奖情况(照片支持任意格式,以相对文件名 JSON 列表存储)
CREATE TABLE IF NOT EXISTS teacher_profile (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  name TEXT NOT NULL DEFAULT '',
  school TEXT NOT NULL DEFAULT '',
  subject TEXT NOT NULL DEFAULT '',
  phone TEXT NOT NULL DEFAULT '',
  email TEXT NOT NULL DEFAULT '',
  note TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS awards (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  award_date TEXT NOT NULL DEFAULT '',
  title TEXT NOT NULL DEFAULT '',
  level TEXT NOT NULL DEFAULT '',
  photos TEXT NOT NULL DEFAULT '[]',
  created_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);
