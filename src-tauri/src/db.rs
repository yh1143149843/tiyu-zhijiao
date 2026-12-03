use rusqlite::Connection;
use std::path::Path;

/// 迁移列表:按顺序执行,用 PRAGMA user_version 记录已应用版本
const MIGRATIONS: &[(&str, &str)] = &[
    ("001_init", include_str!("../migrations/001_init.sql")),
    (
        "002_standards",
        include_str!("../migrations/002_standards.sql"),
    ),
    (
        "003_standards_more",
        include_str!("../migrations/003_standards_more.sql"),
    ),
    (
        "004_scores_round_items_enabled",
        include_str!("../migrations/004_scores_round_items_enabled.sql"),
    ),
    (
        "005_class_contacts",
        include_str!("../migrations/005_class_contacts.sql"),
    ),
    (
        "006_teaching_ai",
        include_str!("../migrations/006_teaching_ai.sql"),
    ),
    (
        "007_teacher_awards",
        include_str!("../migrations/007_teacher_awards.sql"),
    ),
    (
        "008_schedule",
        include_str!("../migrations/008_schedule.sql"),
    ),
    (
        "009_doc_files_award_desc",
        include_str!("../migrations/009_doc_files_award_desc.sql"),
    ),
    (
        "010_vision_multi",
        include_str!("../migrations/010_vision_multi.sql"),
    ),
    ("011_teacher_details", include_str!("../migrations/011_teacher_details.sql")),
    ("012_teaching_sync", include_str!("../migrations/012_teaching_sync.sql")),
    ("013_student_measurements", include_str!("../migrations/013_student_measurements.sql")),
];

pub fn init(db_path: &Path) -> rusqlite::Result<Connection> {
    // WAL 损坏自愈:打开/迁移任何一步失败(如异常退出残留损坏的 -wal/-shm),先清理临时日志再整体重试
    match open_and_migrate(db_path) {
        Ok(conn) => Ok(conn),
        Err(first_err) => {
            let wal = db_path.with_extension("db-wal");
            let shm = db_path.with_extension("db-shm");
            let _ = std::fs::remove_file(&wal);
            let _ = std::fs::remove_file(&shm);
            open_and_migrate(db_path).map_err(|_| first_err)
        }
    }
}

fn open_and_migrate(db_path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(db_path)?;
    // 本地单机应用:WAL 提升读写并发体验
    conn.pragma_update(None, "journal_mode", "WAL")?;
    // 开启外键,保证级联删除生效
    conn.pragma_update(None, "foreign_keys", "ON")?;
    migrate(&conn)?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    for (i, (name, sql)) in MIGRATIONS.iter().enumerate() {
        let target = (i + 1) as i64;
        if version < target {
            println!("[migrate] apply {name} -> v{target}");
            conn.execute_batch(sql)?;
            conn.pragma_update(None, "user_version", target)?;
        }
    }
    Ok(())
}
