-- 004: ①scores 增加"测试轮次"round(同日同项目可多次测试)
--      ②items 增加"启用"开关 enabled(停用后不出现在录入/成绩单,数据保留)

-- 重建 scores:唯一约束 (student_id, item_id, score_date, round)
CREATE TABLE scores_new (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  student_id INTEGER NOT NULL REFERENCES students(id) ON DELETE CASCADE,
  item_id    INTEGER NOT NULL REFERENCES items(id),
  score_date TEXT NOT NULL,
  round      INTEGER NOT NULL DEFAULT 1,
  value      REAL NOT NULL,
  note       TEXT,
  created_at TEXT DEFAULT (datetime('now','localtime')),
  UNIQUE (student_id, item_id, score_date, round)
);

INSERT INTO scores_new (id, student_id, item_id, score_date, round, value, note, created_at)
  SELECT id, student_id, item_id, score_date, 1, value, note, created_at FROM scores;

DROP TABLE scores;
ALTER TABLE scores_new RENAME TO scores;

-- items 增加启用开关
ALTER TABLE items ADD COLUMN enabled INTEGER NOT NULL DEFAULT 1;
