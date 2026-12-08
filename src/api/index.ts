import { invoke } from "@tauri-apps/api/core";
import type {
  ClassItem,
  Student,
  Item,
  ScoreRecord,
  ScoreSheetRow,
  StandardRow,
  ScoreParseRow,
  ScoreImportRow,
  ClassSheetAllRow,
  ClassScoreRow,
  TeachingDoc,
  TeachingDocPayload,
  TeachingDocFile,
  TeacherProfile,
  Award,
  AwardPayload,
  ScheduleCell,
  ScheduleCellPayload,
  ScheduleFile,
  ScheduleParseResult,
  AiConfig,
  AiMessage,
  AiChatResponse,
  AiMode,
  ScheduleBlank,
} from "../types";

export interface ClassPayload {
  name: string;
  grade: string;
  semester: string;
  /** 班主任姓名(可留空) */
  teacher_name?: string | null;
  /** 班主任电话(可留空) */
  teacher_phone?: string | null;
  /** 辅导员姓名(可留空) */
  counselor_name?: string | null;
  /** 辅导员电话(可留空) */
  counselor_phone?: string | null;
}

export interface StudentPayload {
  identity_number?: string;
  height_cm?: string;
  weight_kg?: string;
  class_id: number;
  student_no: string;
  name: string;
  gender: string;
  note: string;
}

export interface ItemPayload {
  name: string;
  unit: string;
  category: string;
  direction: string;
  /** 1=双值项目(如视力左眼/右眼) */
  multi_value?: number;
}

export interface StandardPayload {
  item_id: number;
  grade: string;
  gender: string;
  score: number;
  threshold: number;
  low?: number | null;
}

export interface ScoreEntry {
  student_id: number;
  item_id: number;
  score_date: string;
  value: number;
  note: string;
  /** 测试轮次,默认1 */
  round?: number;
}

export interface CsvImportResult {
  inserted: number;
  updated: number;
  skipped: number;
  message: string;
}

/** 学生名单文件解析预览行 */
export interface StudentParseRow {
  identity_number?: string | null;
  height_cm?: number | null;
  weight_kg?: number | null;
  measurements?: Record<string, number>;
  student_no: string | null;
  name: string;
  gender: string | null;
  note: string | null;
  /** 状态:在班 / 转出(文件未提供时为 null) */
  status: string | null;
  ok: boolean;
}

/** 确认后的学生导入行 */
export interface StudentImportRow {
  identity_number?: string | null;
  height_cm?: number | null;
  weight_kg?: number | null;
  measurements?: Record<string, number>;
  student_no?: string | null;
  name: string;
  gender?: string | null;
  note?: string | null;
  /** 状态:在班 / 转出(缺省在班) */
  status?: string | null;
}

/**
 * 所有数据操作都通过 Tauri 命令进入 Rust 数据层,
 * 前端不直接接触 SQL。
 */
export const api = {
  // ---- 班级 ----
  listClasses: () => invoke<ClassItem[]>("list_classes"),
  createClass: (payload: ClassPayload) => invoke<ClassItem>("create_class", { payload }),
  updateClass: (id: number, payload: ClassPayload) =>
    invoke<ClassItem>("update_class", { id, payload }),
  deleteClass: (id: number) => invoke<void>("delete_class", { id }),

  // ---- 学生 ----
  listStudents: (classId: number) => invoke<Student[]>("list_students", { classId }),
  createStudent: (payload: StudentPayload) => invoke<Student>("create_student", { payload }),
  updateStudent: (id: number, payload: StudentPayload) =>
    invoke<Student>("update_student", { id, payload }),
  deleteStudent: (id: number) => invoke<void>("delete_student", { id }),

  // ---- 项目 ----
  listItems: () => invoke<Item[]>("list_items"),
  createItem: (payload: ItemPayload) => invoke<Item>("create_item", { payload }),
  updateItem: (id: number, payload: ItemPayload) =>
    invoke<Item>("update_item", { id, ...payload }),
  deleteItem: (id: number) => invoke<void>("delete_item", { id }),
  /** 启用/停用项目(停用后不出现在成绩录入/成绩单,数据保留) */
  setItemEnabled: (id: number, enabled: boolean) =>
    invoke<Item>("set_item_enabled", { id, enabled }),

  // ---- 国家体测标准 ----
  listStandards: (itemId: number) => invoke<StandardRow[]>("list_standards", { itemId }),
  addStandard: (payload: StandardPayload) => invoke<StandardRow>("add_standard", { payload }),
  updateStandard: (id: number, threshold: number | null = null, low: number | null = null) =>
    invoke<void>("update_standard", { id, threshold, low }),
  deleteStandard: (id: number) => invoke<void>("delete_standard", { id }),

  // ---- 成绩 ----
  saveScores: (entries: ScoreEntry[]) => invoke<number>("save_scores", { entries }),
  listStudentHistory: (studentId: number, itemId: number) =>
    invoke<ScoreRecord[]>("list_student_history", { studentId, itemId }),
  listClassSheet: (classId: number, itemId: number, scoreDate: string, round: number = 1) =>
    invoke<ScoreSheetRow[]>("list_class_sheet", { classId, itemId, scoreDate, round }),
  /** 班级成绩单(全项目透视):round 为空=每个项目取最近一次;指定则取该轮次 */
  listClassSheetAll: (classId: number, round: number | null = null) =>
    invoke<ClassSheetAllRow[]>("list_class_sheet_all", { classId, round }),
  /** 班级某项目全部历次成绩(班级进步趋势) */
  listClassScores: (classId: number, itemId: number) =>
    invoke<ClassScoreRow[]>("list_class_scores", { classId, itemId }),
  /** 保存文本文件(弹保存对话框,UTF-8 BOM) */
  saveTextFile: (content: string, defaultName: string) =>
    invoke<string>("save_text_file", { content, defaultName }),
  deleteScore: (id: number) => invoke<void>("delete_score", { id }),

  // ---- CSV 导入导出 ----
  exportStudentsCsv: (classId: number) => invoke<string>("export_students_csv", { classId }),
  importStudentsCsv: (classId: number) =>
    invoke<CsvImportResult>("import_students_csv", { classId }),
  importStudentsDocx: (classId: number) =>
    invoke<CsvImportResult>("import_students_docx", { classId }),
  /** 选择学生名单文件(多格式) */
  pickStudentsFile: () => invoke<string | null>("pick_students_file"),
  /** 解析学生名单文件,返回预览行(不写库) */
  parseStudentsFile: (path: string) => invoke<StudentParseRow[]>("parse_students_file", { path }),
  /** 批量保存学生名单(预览确认后) */
  importStudentsRows: (classId: number, rows: StudentImportRow[]) =>
    invoke<CsvImportResult>("import_students_rows", { classId, rows }),
  /** 一键导入学生名单文件(无预览) */
  importStudentsFile: (classId: number, path: string) =>
    invoke<CsvImportResult>("import_students_file", { classId, path }),
  exportScoresCsv: (classId: number, itemId: number, scoreDate: string, round: number = 1) =>
    invoke<string>("export_scores_csv", { classId, itemId, scoreDate, round }),
  importScoresCsv: (classId: number, itemId: number, scoreDate: string, round: number = 1) =>
    invoke<CsvImportResult>("import_scores_csv", { classId, itemId, scoreDate, round }),
  importScoresFile: (classId: number, itemId: number, scoreDate: string, path: string, round: number = 1) =>
    invoke<CsvImportResult>("import_scores_file", { classId, itemId, scoreDate, path, round }),
  /** 解析成绩文档,返回预览行(不写库) */
  parseScoresFile: (classId: number, path: string) =>
    invoke<ScoreParseRow[]>("parse_scores_file", { classId, path }),
  /** 批量保存成绩(预览确认后) */
  importScoresRows: (classId: number, itemId: number, scoreDate: string, rows: ScoreImportRow[], round: number = 1) =>
    invoke<CsvImportResult>("import_scores_rows", { classId, itemId, scoreDate, rows, round }),
  pickImportFile: () => invoke<string | null>("pick_import_file"),
  /** 通用文件选择(任意格式,可多选),返回绝对路径列表 */
  pickAnyFiles: (multiple: boolean, title?: string) =>
    invoke<string[]>("pick_any_files", { multiple, title: title ?? null }),

  // ---- 文档格式转换 ----
  /** 读取文件转 Base64(图片/PDF 在前端处理) */
  readFileBase64: (sourcePath: string) => invoke<string>("read_file_base64", { sourcePath }),
  /** 保存任意二进制文件(图片/PDF 等),弹出保存对话框 */
  renderUnitPptMaster: (slides: string[], animated: boolean) =>
    invoke<number[]>("render_unit_ppt_master", { slides, animated }),
  saveBinaryFile: (bytes: number[], defaultName: string) =>
    invoke<string>("save_binary_file", { bytes, defaultName }),
  /** Excel → CSV(弹出保存) */
  xlsxToCsv: (sourcePath: string) => invoke<string>("xlsx_to_csv", { sourcePath }),
  /** 检测本机转换引擎(LibreOffice/WPS/ffmpeg) */
  detectEngines: () =>
    invoke<{ soffice: boolean; wps: boolean; ffmpeg: boolean }>("detect_engines"),

  // ---- 备份 ----
  exportBackup: () => invoke<string>("export_backup"),
  importBackup: () => invoke<string>("import_backup"),

  // ---- 教学计划 / 教学总结 ----
  listTeachingDocs: (kind: "plan" | "summary", year?: number | null, keyword?: string | null) =>
    invoke<TeachingDoc[]>("list_teaching_docs", { kind, year: year ?? null, keyword: keyword ?? null }),
  saveTeachingDoc: (kind: "plan" | "summary", id: number, payload: TeachingDocPayload) =>
    invoke<TeachingDoc>("save_teaching_doc", { kind, id, payload }),
  deleteTeachingDoc: (kind: "plan" | "summary", id: number) =>
    invoke<void>("delete_teaching_doc", { kind, id }),
  /** 上传附件到教学计划/总结(任意格式) */
  uploadDocFile: (kind: string, docId: number, sourcePath: string) =>
    invoke<TeachingDocFile>("upload_doc_file", { kind, docId, sourcePath }),
  listDocFiles: (kind: string, docId: number) =>
    invoke<TeachingDocFile[]>("list_doc_files", { kind, docId }),
  deleteDocFile: (id: number) => invoke<void>("delete_doc_file", { id }),
  docFilePath: (storedName: string) => invoke<string>("doc_file_path", { storedName }),
  downloadDocFile: (storedName: string, fileName: string) =>
    invoke<string>("download_doc_file", { storedName, fileName }),

  // ---- 教师信息 / 获奖 ----
  getTeacherProfile: () => invoke<TeacherProfile>("get_teacher_profile"),
  saveTeacherProfile: (profile: TeacherProfile) =>
    invoke<TeacherProfile>("save_teacher_profile", { profile }),
  listAwards: () => invoke<Award[]>("list_awards"),
  saveAward: (id: number, payload: AwardPayload, photos: string[]) =>
    invoke<Award>("save_award", { id, payload, photos }),
  deleteAward: (id: number) => invoke<void>("delete_award", { id }),
  uploadPhoto: (sourcePath: string) => invoke<string>("upload_photo", { sourcePath }),
  photoPath: (storedName: string) => invoke<string>("photo_path", { storedName }),
  parseTextFile: (sourcePath: string) => invoke<string>("parse_text_file", { sourcePath }),

  // ---- 课表 ----
  recognizeSchedulePhoto: (sourcePath: string) =>
    invoke<import("../utils/schedulePhoto").PhotoGrid>("recognize_schedule_photo", { sourcePath }),
  importSchedulePhoto: (cells: ScheduleCellPayload[], blanks: ScheduleBlank[], replace: boolean) =>
    invoke<void>("import_schedule_photo", { cells, blanks, replace }),
  clearScheduleCells: () => invoke<number>("clear_schedule_cells"),
  listScheduleCells: () => invoke<ScheduleCell[]>("list_schedule_cells"),
  saveScheduleCell: (payload: ScheduleCellPayload) =>
    invoke<ScheduleCell | "__cleared">("save_schedule_cell", { payload }),
  listScheduleFiles: () => invoke<ScheduleFile[]>("list_schedule_files"),
  uploadScheduleFile: (sourcePath: string) =>
    invoke<ScheduleFile>("upload_schedule_file", { sourcePath }),
  scheduleFilePath: (storedName: string) =>
    invoke<string>("schedule_file_path", { storedName }),
  deleteScheduleFile: (id: number) => invoke<void>("delete_schedule_file", { id }),
  parseScheduleFile: (sourcePath: string) =>
    invoke<ScheduleParseResult>("parse_schedule_file", { sourcePath }),

  // ---- 导航排序 / 课表空格 ----
  getMenuOrder: () => invoke<string[]>("get_menu_order"),
  saveMenuOrder: (order: string[]) => invoke<string[]>("save_menu_order", { order }),
  getScheduleBlanks: () => invoke<ScheduleBlank[]>("get_schedule_blanks"),
  saveScheduleBlanks: (blanks: ScheduleBlank[]) =>
    invoke<ScheduleBlank[]>("save_schedule_blanks", { blanks }),
  /** 用系统默认程序打开本地文件 */
  openLocalFile: (path: string) => invoke<void>("open_local_file", { path }),

  // ---- AI 助手 ----
  getAiConfig: () => invoke<AiConfig>("get_ai_config"),
  saveAiConfig: (config: AiConfig) => invoke<AiConfig>("save_ai_config", { config }),
  aiChat: (baseUrl: string, apiKey: string, model: string, messages: AiMessage[], local = false, mode: AiMode = "chat") =>
    invoke<AiChatResponse>("ai_chat", { req: { base_url: baseUrl, api_key: apiKey, model, messages, local, mode } }),
  openAiSource: (url: string) => invoke<void>("open_ai_source", { url }),
  aiDiagnose: () =>
    invoke<{ name: string; ok: boolean; status: number; hint: string }[]>("ai_diagnose"),
};
