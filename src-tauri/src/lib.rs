mod commands;
mod db;
mod models;

use std::sync::Mutex;
use tauri::{Emitter, Manager, WindowEvent};

/// 全局共享的 SQLite 连接(单机单用户,互斥锁足够)
pub struct Db(pub Mutex<rusqlite::Connection>);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // 数据保存在系统应用数据目录,离线可用
            let app_data = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data)?;
            let db_path = app_data.join("tiyu_zhijiao.db");
            let conn = db::init(&db_path)?;
            app.manage(Db(Mutex::new(conn)));

            // 文件拖拽:Rust 端统一监听并转发给前端,保证任意页面可接收
            if let Some(window) = app.get_webview_window("main") {
                let win = window.clone();
                window.on_window_event(move |event| {
                    use tauri::DragDropEvent;
                    match event {
                        WindowEvent::DragDrop(drag_drop) => match drag_drop {
                            DragDropEvent::Enter { .. } | DragDropEvent::Over { .. } => {
                                let _ = win.emit(
                                    "app-dragdrop",
                                    serde_json::json!({"type": "over"}),
                                );
                            }
                            DragDropEvent::Leave => {
                                let _ = win.emit(
                                    "app-dragdrop",
                                    serde_json::json!({"type": "leave"}),
                                );
                            }
                            DragDropEvent::Drop { paths, .. } => {
                                let paths: Vec<String> = paths
                                    .iter()
                                    .map(|p| p.to_string_lossy().to_string())
                                    .collect();
                                let _ = win.emit(
                                    "app-dragdrop",
                                    serde_json::json!({"type": "drop", "paths": paths}),
                                );
                            }
                            &_ => {}
                        },
                        _ => {}
                    }
                });
            }
            Ok(())
        })
        .invoke_handler({
            let handler: fn(tauri::ipc::Invoke<tauri::Wry>) -> bool = tauri::generate_handler![
            commands::classes::list_classes,
            commands::classes::create_class,
            commands::classes::update_class,
            commands::classes::delete_class,
            commands::students::list_students,
            commands::students::create_student,
            commands::students::update_student,
            commands::students::delete_student,
            commands::items::list_items,
            commands::items::create_item,
            commands::items::update_item,
            commands::items::delete_item,
            commands::items::set_item_enabled,
            commands::standards::list_standards,
            commands::standards::add_standard,
            commands::standards::update_standard,
            commands::standards::delete_standard,
            commands::scores::save_scores,
            commands::scores::list_student_history,
            commands::scores::list_class_sheet,
            commands::scores::list_class_sheet_all,
            commands::scores::list_class_scores,
            commands::scores::delete_score,
            commands::csv::export_students_csv,
            commands::csv::import_students_csv,
            commands::csv::import_students_docx,
            commands::csv::import_students_file,
            commands::csv::parse_students_file,
            commands::csv::import_students_rows,
            commands::csv::pick_students_file,
            commands::csv::export_scores_csv,
            commands::csv::import_scores_csv,
            commands::csv::import_scores_file,
            commands::csv::parse_scores_file,
            commands::csv::import_scores_rows,
            commands::csv::pick_import_file,
            commands::csv::pick_any_files,
            commands::csv::save_text_file,
            commands::csv::save_binary_file,
            commands::image_gen::comfy_pick_folder,
            commands::image_gen::comfy_installed_folder,
            commands::image_gen::comfy_start,
            commands::image_gen::comfy_models,
            commands::image_gen::sd_available,
            commands::image_gen::sd_generate,
            commands::image_gen::comfy_submit,
            commands::image_gen::comfy_image,
            commands::ppt_master::render_unit_ppt_master,
            commands::csv::read_file_base64,
            commands::csv::xlsx_to_csv,
            commands::convert::detect_engines,
            commands::convert_jobs::convert_documents,
            commands::convert_jobs::pick_audio_files,
            commands::backup::export_backup,
            commands::backup::import_backup,
            commands::teaching::sync_export_teaching,
            commands::teaching::sync_import_teaching,
            commands::teaching::list_teaching_docs,
            commands::teaching::save_teaching_doc,
            commands::teaching::delete_teaching_doc,
            commands::teaching::upload_doc_file,
            commands::teaching::list_doc_files,
            commands::teaching::delete_doc_file,
            commands::teaching::doc_file_path,
            commands::teaching::download_doc_file,
            commands::settings::get_menu_order,
            commands::settings::save_menu_order,
            commands::settings::get_schedule_blanks,
            commands::settings::save_schedule_blanks,
            commands::settings::open_local_file,
            commands::teacher::get_teacher_profile,
            commands::teacher::save_teacher_profile,
            commands::teacher::list_awards,
            commands::teacher::save_award,
            commands::teacher::delete_award,
            commands::teacher::upload_photo,
            commands::teacher::photo_path,
            commands::teacher::parse_text_file,
            commands::schedule::list_schedule_cells,
            commands::schedule::clear_schedule_cells,
            commands::schedule::save_schedule_cell,
            commands::schedule::list_schedule_files,
            commands::schedule::upload_schedule_file,
            commands::schedule::schedule_file_path,
            commands::schedule::delete_schedule_file,
            commands::schedule::parse_schedule_file,
            commands::schedule::recognize_schedule_photo,
            commands::schedule::import_schedule_photo,
            commands::ai::get_ai_config,
            commands::ai::save_ai_config,
            commands::ai::ai_chat,
            commands::ai::open_ai_source,
            commands::teacher_tools::sharex_capture,
            commands::teacher_tools::search_gutenberg,
            commands::teacher_tools::search_library,
            commands::convert_jobs::preview_media,
            commands::teacher_tools::install_teacher_tool,
            commands::update::update_windows,
            commands::extensions::window_action,
            commands::extensions::avatar_model,
            commands::extensions::extension_ready,
            commands::extensions::install_extension,
            commands::avatar::latent_video,
            commands::avatar::lip_sync,
            commands::avatar::avatar_voice,
            commands::avatar::save_avatar_video,
            commands::smartedu::open_smartedu_sport,
            commands::sync_snapshot::sync_export,
            commands::sync_snapshot::sync_import,
            commands::ai::ai_diagnose,
            ];
            move |invoke: tauri::ipc::Invoke<tauri::Wry>| {
                if invoke.message.webview().label() != "main" {
                    return false;
                }
                handler(invoke)
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                commands::ai_local::shutdown();
            }
        });
}
