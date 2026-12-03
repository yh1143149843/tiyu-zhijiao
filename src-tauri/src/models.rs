use serde::{Deserialize, Serialize};

// ================= 视图模型(返回给前端) =================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Class {
    pub id: i64,
    pub name: String,
    pub grade: Option<String>,
    pub semester: Option<String>,
    pub student_count: i64,
    pub last_score_date: Option<String>,
    pub created_at: String,
    pub teacher_name: Option<String>,
    pub teacher_phone: Option<String>,
    pub counselor_name: Option<String>,
    pub counselor_phone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Student {
    pub id: i64,
    pub class_id: i64,
    pub student_no: Option<String>,
    pub name: String,
    pub gender: Option<String>,
    pub note: Option<String>,
    pub status: String,
    pub created_at: String,
    pub identity_number: Option<String>,
    pub height_cm: Option<f64>,
    pub weight_kg: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: i64,
    pub name: String,
    pub unit: Option<String>,
    pub category: Option<String>,
    pub sort: i64,
    pub direction: String,        // up=成绩越高越好;down=成绩越低越好
    pub bonus_interval: Option<f64>, // 加分间隔(如跳绳每多2次加1分)
    pub bonus_max: Option<f64>,   // 加分上限(跳绳20分)
    pub enabled: i64,             // 1=启用(显示在成绩录入/成绩单);0=停用
    /// 1=双值项目(一次录两个值,如视力左眼/右眼,第二个值存 scores.value2)
    #[serde(default)]
    pub multi_value: i64,
}

/// 国家体测标准行:某项目某年级某性别某一得分档的达标线
/// - low=None 且 threshold=Some:单侧上限,达标条件由 direction 决定(up/down)
/// - low=Some 且 threshold=Some:区间 [low, threshold](BMI 正常/超重)
/// - low=None 且 threshold=Some:区间型项目中的"低于下限"档(如 BMI 低体重,<=threshold)
/// - low=Some 且 threshold=None:区间型项目中的"高于上限"档(如 BMI 肥胖,>=low)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardRow {
    pub id: i64,
    pub item_id: i64,
    pub grade: String,
    pub gender: String,
    pub score: i64,
    pub threshold: Option<f64>,
    pub low: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreRecord {
    pub id: i64,
    pub student_id: i64,
    pub item_id: i64,
    pub score_date: String,
    pub round: i64, // 测试轮次:第1次、第2次…
    pub value: f64,
    /// 双值项目的第二个值(如视力右眼)
    #[serde(default)]
    pub value2: Option<f64>,
    pub note: Option<String>,
    pub created_at: String,
}

/// 班级某项目历次成绩(班级进步趋势用,含学生性别)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassScoreRow {
    pub student_id: i64,
    pub gender: Option<String>,
    pub score_date: String,
    pub round: i64,
    pub value: f64,
}

/// 班级成绩单的一行:学生 + 该日该项目的成绩(未录入为 None)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreSheetRow {
    pub student_id: i64,
    pub student_no: Option<String>,
    pub student_name: String,
    pub gender: Option<String>,
    pub value: Option<f64>,
    /// 双值项目的第二个值(如视力右眼)
    #[serde(default)]
    pub value2: Option<f64>,
    pub score_id: Option<i64>,
}

// ================= 输入载荷(来自前端) =================

#[derive(Debug, Deserialize)]
pub struct ClassPayload {
    pub name: String,
    pub grade: String,
    pub semester: String,
    #[serde(default)]
    pub teacher_name: Option<String>,
    #[serde(default)]
    pub teacher_phone: Option<String>,
    #[serde(default)]
    pub counselor_name: Option<String>,
    #[serde(default)]
    pub counselor_phone: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StudentPayload {
    pub class_id: i64,
    pub student_no: String,
    pub name: String,
    pub gender: String,
    pub note: String,
    pub identity_number: Option<String>,
    pub height_cm: Option<String>,
    pub weight_kg: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ItemPayload {
    pub name: String,
    pub unit: String,
    pub category: String,
    pub direction: String,
    /// 1=双值项目(左眼/右眼)
    #[serde(default)]
    pub multi_value: i64,
}

/// 新增标准行
#[derive(Debug, Deserialize)]
pub struct StandardPayload {
    pub item_id: i64,
    pub grade: String,
    pub gender: String,
    pub score: i64,
    pub threshold: f64,
    #[serde(default)]
    pub low: Option<f64>,
}

/// CSV 导入结果汇总
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvImportResult {
    pub inserted: usize,
    pub updated: usize,
    pub skipped: usize,
    pub message: String,
}

/// 文件解析出的学生预览行(未入库,供前端确认/修改)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentParseRow {
    pub student_no: Option<String>,
    pub name: String,
    pub gender: Option<String>,
    pub note: Option<String>,
    /// 状态:在班 / 转出(文件未提供时为 None,默认在班)
    #[serde(default)]
    pub status: Option<String>,
    pub ok: bool, // false=该行无法识别,预览中标记
    #[serde(default)]
    pub identity_number: Option<String>,
    #[serde(default)]
    pub height_cm: Option<f64>,
    #[serde(default)]
    pub weight_kg: Option<f64>,
    #[serde(default)]
    pub measurements: std::collections::BTreeMap<String, f64>,
}

/// 前端确认后的学生导入行
#[derive(Debug, Clone, Deserialize)]
pub struct StudentImportRow {
    #[serde(default)]
    pub student_no: Option<String>,
    pub name: String,
    #[serde(default)]
    pub gender: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub identity_number: Option<String>,
    #[serde(default)]
    pub height_cm: Option<f64>,
    #[serde(default)]
    pub weight_kg: Option<f64>,
    #[serde(default)]
    pub measurements: std::collections::BTreeMap<String, f64>,
}

/// 成绩文件解析出的预览行(未入库,供前端确认/修改)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreParseRow {
    pub student_no: String,
    /// 库内已匹配到的学生姓名(学号未找到时为空)
    pub student_name: Option<String>,
    /// 库内学生性别(用于标准分判断)
    pub gender: Option<String>,
    pub value: f64,
    pub note: Option<String>,
    pub ok: bool,
    /// 不可导入原因(学号未找到等)
    pub reason: Option<String>,
}

/// 前端确认后的成绩导入行
#[derive(Debug, Clone, Deserialize)]
pub struct ScoreImportRow {
    pub student_no: String,
    pub value: f64,
    #[serde(default)]
    pub note: Option<String>,
}

/// 班级全项目成绩单的一行:学生 × 项目,value 为该学生该项目最新一次成绩(未录入为 None)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassSheetAllRow {
    pub student_id: i64,
    pub student_no: Option<String>,
    pub student_name: String,
    pub gender: Option<String>,
    pub item_id: i64,
    pub item_name: String,
    pub unit: Option<String>,
    pub direction: String,
    pub value: Option<f64>,
    /// 双值项目的第二个值(如视力右眼)
    #[serde(default)]
    pub value2: Option<f64>,
    pub note: Option<String>,
    pub score_date: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ScoreEntry {
    pub student_id: i64,
    pub item_id: i64,
    pub score_date: String,
    pub value: f64,
    /// 双值项目的第二个值(如视力右眼)
    #[serde(default)]
    pub value2: Option<f64>,
    pub note: String,
    #[serde(default = "default_round")]
    pub round: i64,
}

fn default_round() -> i64 {
    1
}

// ================= 备份结构(与表列一一对应) =================

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupClass {
    pub id: i64,
    pub name: String,
    pub grade: Option<String>,
    pub semester: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub teacher_name: Option<String>,
    #[serde(default)]
    pub teacher_phone: Option<String>,
    #[serde(default)]
    pub counselor_name: Option<String>,
    #[serde(default)]
    pub counselor_phone: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupStudent {
    pub id: i64,
    pub class_id: i64,
    pub student_no: Option<String>,
    pub name: String,
    pub gender: Option<String>,
    pub note: Option<String>,
    pub status: String,
    pub created_at: String,
    pub identity_number: Option<String>,
    pub height_cm: Option<f64>,
    pub weight_kg: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupItem {
    pub id: i64,
    pub name: String,
    pub unit: Option<String>,
    pub category: Option<String>,
    pub sort: i64,
    #[serde(default)]
    pub direction: String,
    #[serde(default)]
    pub bonus_interval: Option<f64>,
    #[serde(default)]
    pub bonus_max: Option<f64>,
    #[serde(default)]
    pub multi_value: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BackupScore {
    pub id: i64,
    pub student_id: i64,
    pub item_id: i64,
    pub score_date: String,
    pub value: f64,
    #[serde(default)]
    pub value2: Option<f64>,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Backup {
    pub version: u32,
    pub exported_at: String,
    pub classes: Vec<BackupClass>,
    pub students: Vec<BackupStudent>,
    pub items: Vec<BackupItem>,
    pub scores: Vec<BackupScore>,
}

// ================= 教学计划/总结 =================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeachingDoc {
    pub id: i64,
    pub year: i64,
    pub month: i64,
    pub title: String,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct TeachingDocPayload {
    pub year: i64,
    #[serde(default)]
    pub month: i64,
    pub title: String,
    #[serde(default)]
    pub content: String,
}

/// 教学计划/总结的附件(文档/图片等任意格式,原样保存在 app_data/teaching_docs/)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeachingDocFile {
    pub id: i64,
    pub doc_kind: String,
    pub doc_id: i64,
    pub file_name: String,
    pub stored_name: String,
    pub file_type: String,
    pub uploaded_at: String,
}

// ================= 教师信息 / 获奖 =================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeacherProfile {
    pub name: String,
    pub school: String,
    pub subject: String,
    pub phone: String,
    pub email: String,
    pub note: String,
    #[serde(default)]
    pub birth_date: String,
    #[serde(default)]
    pub ethnicity: String,
    #[serde(default)]
    pub hometown: String,
    #[serde(default)]
    pub education: String,
    #[serde(default)]
    pub degree: String,
    #[serde(default)]
    pub teaching_stage: String,
    #[serde(default)]
    pub job_title: String,
    #[serde(default)]
    pub teaching_since: String,
    #[serde(default)]
    pub research: String,
    #[serde(default)]
    pub certificates: String,
    #[serde(default)]
    pub experience: String,
    #[serde(default)]
    pub specialties: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Award {
    pub id: i64,
    pub award_date: String,
    pub title: String,
    pub level: String,
    /// 照片相对文件名列表(JSON 数组),文件在 app_data/photos/ 下
    pub photos: Vec<String>,
    /// 文字描述(获奖经过/成果说明,可手动填写)
    pub description: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct AwardPayload {
    #[serde(default)]
    pub award_date: String,
    pub title: String,
    #[serde(default)]
    pub level: String,
    /// 文字描述
    #[serde(default)]
    pub description: String,
    /// 需要删除的照片文件名
    #[serde(default)]
    pub remove_photos: Vec<String>,
}

// ================= 课表 =================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleCell {
    pub id: i64,
    pub day_of_week: i64,
    pub period: i64,
    pub subject: String,
    pub class_name: String,
    pub location: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleCellPayload {
    pub day_of_week: i64,
    pub period: i64,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub class_name: String,
    #[serde(default)]
    pub location: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleFile {
    pub id: i64,
    pub file_name: String,
    pub stored_name: String,
    pub file_type: String,
    pub uploaded_at: String,
}

/// 课表解析结果(CSV/Excel 按 星期×节次 网格映射)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleParseResult {
    pub cells: Vec<ScheduleCellPayload>,
    pub message: String,
}

// ================= AI 助手 =================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    pub provider: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AiMode {
    #[default]
    Chat,
    Web,
    Data,
}

#[derive(Debug, Deserialize)]
pub struct AiChatRequest {
    #[serde(default)]
    pub local: bool,
    #[serde(default)]
    pub mode: AiMode,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub messages: Vec<AiMessage>,
}

#[derive(Serialize)]
pub struct AiChatResponse {
    pub content: String,
    pub sources: Vec<crate::commands::ai_web::WebSource>,
    pub records: Option<String>,
}

// ================= 工具 =================

/// 去除首尾空白,空串转 None
pub fn opt_str(s: String) -> Option<String> {
    let t = s.trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}
