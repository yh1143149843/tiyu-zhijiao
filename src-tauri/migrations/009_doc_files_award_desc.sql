-- 教学计划/总结附件 + 获奖文字描述
CREATE TABLE IF NOT EXISTS teaching_doc_files (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  doc_kind TEXT NOT NULL,
  doc_id INTEGER NOT NULL,
  file_name TEXT NOT NULL,
  stored_name TEXT NOT NULL,
  file_type TEXT NOT NULL DEFAULT '',
  uploaded_at TEXT NOT NULL DEFAULT (datetime('now', 'localtime'))
);
CREATE INDEX IF NOT EXISTS idx_teaching_doc_files ON teaching_doc_files(doc_kind, doc_id);

ALTER TABLE awards ADD COLUMN description TEXT NOT NULL DEFAULT '';
