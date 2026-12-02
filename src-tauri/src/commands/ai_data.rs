use rusqlite::{params, Connection, Params};

const MAX_ROWS: usize = 24;

fn any(question: &str, terms: &[&str]) -> bool {
    terms.iter().any(|word| question.contains(word))
}

fn lines(conn: &Connection, sql: &str, args: impl Params) -> rusqlite::Result<Vec<String>> {
    let mut statement = conn.prepare(sql)?;
    let rows = statement.query_map(args, |row| {
        let line: String = row.get(0)?;
        Ok(line.chars().take(260).collect())
    })?;
    rows.collect()
}

fn section(out: &mut String, title: &str, rows: Vec<String>) {
    out.push_str(title);
    out.push('\n');
    if rows.is_empty() {
        out.push_str("无符合条件的记录。\n");
    } else {
        for row in rows.iter().take(MAX_ROWS) {
            out.push_str(row);
            out.push('\n');
        }
        if rows.len() > MAX_ROWS {
            out.push_str("仅展示前 24 条，可加上班级、学生、项目或日期缩小范围。\n");
        }
    }
}

fn normalized(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace() && !matches!(c, '(' | ')' | '（' | '）')).collect()
}

fn weekday(conn: &Connection, question: &str) -> rusqlite::Result<Option<i64>> {
    for (offset, day) in ["一", "二", "三", "四", "五", "六", "日"].iter().enumerate() {
        if ["周", "星期", "礼拜"].iter().any(|prefix| question.contains(&format!("{prefix}{day}"))) {
            return Ok(Some(offset as i64 + 1));
        }
    }
    if any(question, &["周天", "星期天"]) { return Ok(Some(7)); }
    let offset = if question.contains("明天") { "+1 day" } else if question.contains("昨天") { "-1 day" }
        else if any(question, &["今天", "今日"]) { "+0 day" } else { return Ok(None); };
    conn.query_row("SELECT (CAST(strftime('%w','now','localtime',?1) AS INTEGER)+6)%7+1",
        [offset], |r| r.get(0))
}

fn query(conn: &Connection, question: &str) -> rusqlite::Result<String> {
    let q = normalized(question);
    let q = q.as_str();
    let classes = conn.prepare("SELECT id, name, coalesce(grade,'') FROM classes ORDER BY length(name) DESC, id")?
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let class = classes.iter().find(|(_, name, _)| !name.is_empty() && q.contains(&normalized(name)));
    let class_id = class.map(|x| x.0);
    let grade = classes.iter().map(|x| x.2.as_str()).find(|g| !g.is_empty() && q.contains(g));
    let items = conn.prepare("SELECT id, name FROM items ORDER BY length(name) DESC")?
        .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let item = items.iter().find(|(_, name)| {
        let name = normalized(name);
        !name.is_empty() && (q.contains(&name) || name.strip_suffix('跑').is_some_and(|short| q.contains(short)))
    });
    let item_id = item.map(|x| x.0);
    let mut out = String::new();

    let schedule = any(q, &["课表", "第几节", "有课", "有几节", "上什么课", "哪节课", "体育课"])
        && !any(q, &["教学计划", "教学总结"]);
    if schedule {
        let day = weekday(conn, q)?;
        section(&mut out, "我的课表", lines(conn,
            "SELECT printf('星期%s 第%d节 | %s | %s | %s',
                  substr('一二三四五六日',day_of_week,1),period,subject,class_name,location)
             FROM schedule_cells WHERE (?1 IS NULL OR day_of_week=?1)
               AND (?2 IS NULL OR class_name=?2)
               AND (subject<>'' OR class_name<>'' OR location<>'')
             ORDER BY day_of_week,period LIMIT 25", params![day, class.map(|c| c.1.as_str())])?);
    }
    let score = any(q, &["成绩", "分数", "测了", "最高", "最低", "平均", "最好", "多少秒", "多少次", "进步", "排名"])
        && !any(q, &["评分标准", "多少算", "及格线", "及格标准"]);
    if score {
        let names = lines(conn,
            "SELECT DISTINCT name FROM students WHERE (?1 IS NULL OR class_id=?1) AND length(name)>=2 ORDER BY length(name) DESC",
            [class_id])?;
        let student = names.iter().find(|name| q.contains(&normalized(name)));
        let date = question.as_bytes().windows(10).find(|s| {
            s[4] == b'-' && s[7] == b'-'
                && s.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
        }).and_then(|s| std::str::from_utf8(s).ok());
        section(&mut out, "体测成绩汇总（按所查记录统计）", lines(conn,
            "SELECT printf('%s：%d条，平均%.2f%s，最小%s%s，最大%s%s', i.name,count(*),avg(sc.value),
                    coalesce(i.unit,''), min(sc.value),coalesce(i.unit,''), max(sc.value),coalesce(i.unit,''))
             FROM scores sc JOIN students s ON s.id=sc.student_id JOIN classes c ON s.class_id=c.id
             JOIN items i ON i.id=sc.item_id
             WHERE (?1 IS NULL OR c.id=?1) AND (?2 IS NULL OR i.id=?2)
               AND (?3 IS NULL OR s.name=?3) AND (?4 IS NULL OR sc.score_date=?4)
               AND (?5 IS NULL OR c.grade=?5)
             GROUP BY i.id ORDER BY i.sort,i.id LIMIT 25", params![class_id,item_id,student,date,grade])?);
        if student.is_some() || any(q, &["明细", "最近", "最新", "历史", "成绩单", "最好", "最高", "最低", "排名"]) {
            let order = if any(q, &["最好", "排名"]) {
                "CASE WHEN i.direction='down' THEN sc.value ELSE -sc.value END, sc.score_date DESC"
            } else if q.contains("最高") { "sc.value DESC, sc.score_date DESC" }
            else if q.contains("最低") { "sc.value, sc.score_date DESC" }
            else { "sc.score_date DESC, sc.round DESC, sc.id DESC" };
            let sql = format!("SELECT printf('%s | %s | %s | %s 第%d轮 | %s%s%s',c.name,s.name,i.name,sc.score_date,sc.round,
                    sc.value,CASE WHEN sc.value2 IS NULL THEN '' ELSE ' / '||sc.value2 END,coalesce(i.unit,''))
                FROM scores sc JOIN students s ON s.id=sc.student_id JOIN classes c ON c.id=s.class_id
                JOIN items i ON i.id=sc.item_id WHERE (?1 IS NULL OR c.id=?1) AND (?2 IS NULL OR i.id=?2)
                   AND (?3 IS NULL OR s.name=?3) AND (?4 IS NULL OR sc.score_date=?4)
                   AND (?5 IS NULL OR c.grade=?5) ORDER BY {order} LIMIT 25");
            section(&mut out, "体测成绩明细（原始值）", lines(conn, &sql, params![class_id,item_id,student,date,grade])?);
        }
    }

    let roster = any(q, &["名单", "花名册", "学生名册", "都有谁", "有哪些学生", "谁在班"]);
    let classes_requested = roster || any(q, &["多少人", "多少名", "多少个班", "几个班", "班级", "人数", "几个人", "在班", "学生"])
        || (class.is_some() && !schedule && !score);
    if classes_requested && (!score && !schedule || roster || any(q, &["多少名学生", "在班人数", "班级人数"])) {
        let count: String = conn.query_row(
            "SELECT printf('共 %d 个班级，%d 名在班学生。', count(DISTINCT c.id),count(s.id))
             FROM classes c LEFT JOIN students s ON s.class_id=c.id AND s.status='在班'
             WHERE (?1 IS NULL OR c.id=?1) AND (?2 IS NULL OR c.grade=?2)", params![class_id,grade], |r| r.get(0))?;
        out.push_str(&format!("{count}\n"));
        section(&mut out, "班级人数（在班）", lines(conn,
            "SELECT printf('%s | %s | %d人',c.name,coalesce(c.grade,''),count(s.id))
             FROM classes c LEFT JOIN students s ON s.class_id=c.id AND s.status='在班'
             WHERE (?1 IS NULL OR c.id=?1) AND (?2 IS NULL OR c.grade=?2)
             GROUP BY c.id ORDER BY c.grade,c.name LIMIT 25", params![class_id,grade])?);
        if roster {
            section(&mut out, "在班学生名单", lines(conn,
                "SELECT printf('%s | %s',c.name,s.name)
                 FROM students s JOIN classes c ON c.id=s.class_id
                 WHERE s.status='在班' AND (?1 IS NULL OR c.id=?1) AND (?2 IS NULL OR c.grade=?2)
                 ORDER BY c.name,s.student_no,s.id LIMIT 25", params![class_id,grade])?);
        }
    }

    for (field, table) in [("教学计划", "teaching_plans"), ("教学总结", "teaching_summaries")] {
        if q.contains(field) {
            let year = question.as_bytes().windows(4)
                .find(|s| (s.starts_with(b"19") || s.starts_with(b"20")) && s.iter().all(u8::is_ascii_digit))
                .and_then(|s| std::str::from_utf8(s).ok()).and_then(|s| s.parse::<i64>().ok());
            let sql = format!("SELECT printf('%d年%s | %s | %s',year,CASE WHEN month=0 THEN '' ELSE month||'月' END,
                                      title,CASE WHEN ?2 THEN substr(content,1,180) ELSE '' END)
                    FROM {table} WHERE (?1 IS NULL OR year=?1) ORDER BY year DESC,month DESC,id DESC LIMIT 25");
            section(&mut out, field, lines(conn, &sql, params![year, any(q,&["内容","写了什么","摘要"] )])?);
        }
    }

    if any(q, &["评分标准", "及格线", "及格标准", "多少算", "满分", "达标线"]) && item_id.is_some() {
        let gender = if q.contains('男') && !q.contains('女') { Some("男") }
            else if q.contains('女') && !q.contains('男') { Some("女") } else { None };
        let known_grades = lines(conn,
            "SELECT DISTINCT grade FROM standards WHERE item_id=?1 ORDER BY length(grade) DESC", [item_id])?;
        let grade = known_grades.iter().find(|g| q.contains(g.as_str())).map(String::as_str).or(grade);
        section(&mut out, "本机项目评分标准", lines(conn,
            "SELECT printf('%s | %s | %s | %d分：%s%s%s',i.name,s.grade,s.gender,s.score,
                 CASE WHEN s.low IS NULL THEN '' ELSE s.low||'~' END, s.threshold,coalesce(i.unit,''))
             FROM standards s JOIN items i ON i.id=s.item_id
             WHERE s.item_id=?1 AND (?2 IS NULL OR s.grade=?2) AND (?3 IS NULL OR s.gender=?3)
               AND s.score IN (60,80,90,100) ORDER BY s.grade,s.gender,s.score DESC LIMIT 25", params![item_id,grade,gender])?);
    } else if any(q, &["项目", "体测"]) && !score {
        section(&mut out, "启用的体测项目", lines(conn,
            "SELECT printf('%s | %s | %s',name,coalesce(unit,''),coalesce(category,''))
             FROM items WHERE enabled=1 ORDER BY sort,id LIMIT 25", [])?);
    }
    if out.is_empty() {
        out.push_str("当前可以查询班级与在班学生、课表、体测成绩与项目评分标准、教学计划和教学总结。请在问题中指明所需的资料，可加上班级、项目或日期。");
    }
    Ok(out.trim_end().to_string())
}

pub fn query_context(conn: &Connection, question: &str) -> Result<String, String> {
    query(conn, question).map_err(|e| format!("读取体育智教工作台数据失败：{e}"))
}
