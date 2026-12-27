// 与 src-tauri/src/models.rs 保持一致的类型定义

export interface ClassItem {
  id: number;
  name: string;
  grade: string | null;
  semester: string | null;
  student_count: number;
  last_score_date: string | null;
  created_at: string;
  /** 班主任姓名(可留空) */
  teacher_name: string | null;
  /** 班主任电话(可留空) */
  teacher_phone: string | null;
  /** 辅导员姓名(可留空) */
  counselor_name: string | null;
  /** 辅导员电话(可留空) */
  counselor_phone: string | null;
}

export interface Student {
  identity_number?: string | null;
  height_cm?: number | null;
  weight_kg?: number | null;
  id: number;
  class_id: number;
  student_no: string | null;
  name: string;
  gender: string | null;
  note: string | null;
  status: string;
  created_at: string;
}

export interface Item {
  id: number;
  name: string;
  unit: string | null;
  category: string | null;
  sort: number;
  /** up=成绩越高越好;down=成绩越低越好 */
  direction: string;
  bonus_interval: number | null;
  bonus_max: number | null;
  /** 1=启用(显示在成绩录入/成绩单);0=停用 */
  enabled: number;
  /** 1=双值项目(一次录两个值,如视力左眼/右眼) */
  multi_value?: number;
}

/** 国家体测标准行:某项目某年级某性别某一得分档的达标线 */
export interface StandardRow {
  id: number;
  item_id: number;
  grade: string;
  gender: string;
  score: number;
  /** 上限达标线;区间型项目的"≥下限"档(如 BMI 肥胖)为 null */
  threshold: number | null;
  /** 区间型项目(BMI 等)的下限;null 表示单侧档 */
  low: number | null;
}

export interface ScoreRecord {
  id: number;
  student_id: number;
  item_id: number;
  score_date: string;
  /** 测试轮次:第1次、第2次… */
  round: number;
  value: number;
  /** 双值项目的第二个值(如视力右眼) */
  value2?: number | null;
  note: string | null;
  created_at: string;
}

/** 班级某项目历次成绩(班级进步趋势用) */
export interface ClassScoreRow {
  student_id: number;
  gender: string | null;
  score_date: string;
  round: number;
  value: number;
}

/** 班级成绩单的一行(学生 + 该日该项目的成绩,可能为空) */
export interface ScoreSheetRow {
  student_id: number;
  student_no: string | null;
  student_name: string;
  gender: string | null;
  value: number | null;
  /** 双值项目的第二个值(如视力右眼) */
  value2?: number | null;
  score_id: number | null;
}

/** 成绩文件解析预览行(未入库,供前端确认/修改) */
export interface ScoreParseRow {
  student_no: string;
  student_name: string | null;
  gender: string | null;
  value: number;
  note: string | null;
  ok: boolean;
  reason: string | null;
}

/** 前端确认后的成绩导入行 */
export interface ScoreImportRow {
  student_no: string;
  value: number;
  note?: string | null;
}

/** 班级全项目成绩单行:学生 × 项目(最新一条成绩,可能为空) */
export interface ClassSheetAllRow {
  student_id: number;
  student_no: string | null;
  student_name: string;
  gender: string | null;
  item_id: number;
  item_name: string;
  unit: string | null;
  direction: string;
  value: number | null;
  /** 双值项目的第二个值(如视力右眼) */
  value2?: number | null;
  note: string | null;
  score_date: string | null;
}

// ---- 教学计划 / 教学总结 ----

export interface TeachingDoc {
  id: number;
  year: number;
  month: number;
  title: string;
  content: string;
  created_at: string;
}

export interface TeachingDocPayload {
  year: number;
  month: number;
  title: string;
  content: string;
}

/** 教学计划/总结的附件 */
export interface TeachingDocFile {
  id: number;
  doc_kind: string;
  doc_id: number;
  file_name: string;
  stored_name: string;
  file_type: string;
  uploaded_at: string;
}

// ---- 教师信息 / 获奖 ----

export interface TeacherProfile {
  name: string;
  school: string;
  subject: string;
  phone: string;
  email: string;
  note: string;
  birth_date: string;
  ethnicity: string;
  hometown: string;
  education: string;
  degree: string;
  teaching_stage: string;
  job_title: string;
  teaching_since: string;
  research: string;
  certificates: string;
  experience: string;
  specialties: string;
}

export interface Award {
  id: number;
  award_date: string;
  title: string;
  level: string;
  /** 照片/文档相对文件名(app_data/photos/) */
  photos: string[];
  /** 文字描述(获奖经过/成果说明) */
  description: string;
  created_at: string;
}

export interface AwardPayload {
  award_date: string;
  title: string;
  level: string;
  /** 文字描述 */
  description?: string;
  remove_photos?: string[];
}

// ---- 课表 ----

export interface ScheduleCell {
  id: number;
  day_of_week: number;
  period: number;
  subject: string;
  class_name: string;
  location: string;
  note: string;
}

export interface ScheduleCellPayload {
  day_of_week: number;
  period: number;
  subject: string;
  class_name: string;
  location: string;
  note: string;
}

export interface ScheduleFile {
  id: number;
  file_name: string;
  stored_name: string;
  file_type: string;
  uploaded_at: string;
}

export interface ScheduleParseResult {
  cells: ScheduleCellPayload[];
  message: string;
}

/** 课表空格行(在某节课后插入的空白备注行) */
export interface ScheduleBlank {
  periodTimes?: Record<number,string>;
  after: number;
  text: string;
  cells?: ScheduleCellPayload[];
}

// ---- AI 助手 ----

export interface AiConfig {
  provider: string;
  base_url: string;
  api_key: string;
  model: string;
}

export interface AiMessage {
  role: string;
  content: string;
}

export type AiMode = "chat" | "web" | "data";

export interface AiWebSource {
  title: string;
  url: string;
  snippet: string;
}

export interface AiChatResponse {
  content: string;
  sources: AiWebSource[];
  records: string | null;
}
