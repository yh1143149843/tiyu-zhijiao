"""Export the desktop fitness scoring seed data for offline mobile use."""
import json
import sqlite3
from pathlib import Path

root = Path(__file__).resolve().parents[1]
with sqlite3.connect(":memory:") as db:
    for migration in sorted((root / "src-tauri/migrations").glob("00[1-3]_*.sql")):
        db.executescript(migration.read_text(encoding="utf-8"))
    rows = db.execute(
        """SELECT grade, gender, name, unit, direction, score, threshold, low
        FROM standards JOIN items ON items.id = standards.item_id
        ORDER BY sort, name, grade, gender, score DESC"""
    ).fetchall()

standards = {}
for grade, gender, name, unit, direction, score, threshold, low in rows:
    group = standards.setdefault(grade, {}).setdefault(gender, {})
    group.setdefault(name, [unit, direction, []])[2].append([score, threshold, low])

data = json.dumps(standards, ensure_ascii=False, separators=(",", ":"))
(root / "docs/standards-data.js").write_text(
    f"export const standards = {data};\n", encoding="utf-8"
)
