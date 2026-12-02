-- 001_init.sql
-- 《体育智教》初始表结构(幂等:可安全重复执行)

CREATE TABLE IF NOT EXISTS classes (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  name       TEXT NOT NULL,                    -- 班名,如"初二(3)班"
  grade      TEXT,                             -- 年级
  semester   TEXT,                             -- 学期,如"2026秋"
  created_at TEXT DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS students (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  class_id   INTEGER NOT NULL REFERENCES classes(id) ON DELETE CASCADE,
  student_no TEXT,                             -- 学号
  name       TEXT NOT NULL,
  gender     TEXT CHECK (gender IN ('男','女')),
  note       TEXT,
  status     TEXT DEFAULT '在班' CHECK (status IN ('在班','转出')),
  created_at TEXT DEFAULT (datetime('now','localtime'))
);
CREATE INDEX IF NOT EXISTS idx_students_class ON students(class_id);

CREATE TABLE IF NOT EXISTS items (
  id       INTEGER PRIMARY KEY AUTOINCREMENT,
  name     TEXT NOT NULL UNIQUE,               -- 跳绳 / 50米跑 / 坐位体前屈
  unit     TEXT,                               -- 个 / 秒 / 厘米
  category TEXT DEFAULT '自定义',               -- 国家体测 / 自定义
  sort     INTEGER DEFAULT 0
);

CREATE TABLE IF NOT EXISTS scores (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  student_id INTEGER NOT NULL REFERENCES students(id) ON DELETE CASCADE,
  item_id    INTEGER NOT NULL REFERENCES items(id),
  score_date TEXT NOT NULL,                    -- YYYY-MM-DD
  value      REAL NOT NULL,
  note       TEXT,
  created_at TEXT DEFAULT (datetime('now','localtime')),
  UNIQUE (student_id, item_id, score_date)     -- 同一天同一学生同一项目只允许一条
);
CREATE INDEX IF NOT EXISTS idx_scores_student ON scores(student_id, item_id, score_date);

-- 内置国家体测常用项目
INSERT OR IGNORE INTO items (name, unit, category, sort) VALUES
  ('跳绳', '个', '国家体测', 1),
  ('50米跑', '秒', '国家体测', 2),
  ('坐位体前屈', '厘米', '国家体测', 3);
