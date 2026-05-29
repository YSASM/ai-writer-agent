mod app_log;
mod cancel;
mod commands;
mod config;
mod continuity;
mod guides;
mod intake;
mod novel_flow;
mod llm;
mod paths;
mod project;
mod prompt;
mod secrets;
mod workflow;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(e) = app_log::init() {
        eprintln!("failed to init logger: {e}");
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(cancel::LlmCancelState::default())
        .invoke_handler(tauri::generate_handler![
            commands::health_check,
            commands::log_error_message,
            commands::log_action,
            commands::get_app_paths,
            commands::get_data_root_info,
            commands::set_data_root,
            commands::list_novels,
            commands::list_novel_summaries,
            commands::create_novel,
            commands::get_novel_meta,
            commands::get_novel_workspace,
            commands::advance_novel_phase,
            commands::list_chapters,
            commands::list_chapter_drafts,
            commands::list_chapter_versions,
            commands::get_workflow_session,
            commands::read_project_file,
            commands::read_chapter_preview,
            commands::read_chapter_version,
            commands::write_draft,
            commands::delete_chapter_version,
            commands::update_chapter_meta,
            commands::update_novel_meta,
            commands::rollback_to_outline,
            commands::export_novel,
            commands::get_continuity_review,
            commands::save_continuity_review,
            commands::list_role_skills,
            commands::list_model_presets,
            commands::load_llm_config,
            commands::save_llm_config,
            commands::set_api_key,
            commands::list_api_provider_presets,
            commands::list_api_keys,
            commands::list_api_key_status,
            commands::add_api_key,
            commands::remove_api_key,
            commands::fetch_provider_models,
            commands::test_llm_profile,
            commands::test_provider,
            commands::chat_completion,
            commands::chat_completion_stream,
            commands::cancel_llm_request,
            commands::run_role_step,
            commands::list_guides,
            commands::write_project_file,
            commands::read_task_log,
            commands::delete_novel,
            commands::open_novel_folder,
            commands::get_intake_script,
            commands::ensure_intake_novel,
            commands::save_intake_progress,
            commands::intake_next_question,
            commands::intake_swap_question,
            commands::intake_check_readiness,
            commands::finalize_intake_settings,
            commands::finalize_settings_chat,
            commands::workflow_chat,
            commands::apply_title_pitch,
            commands::confirm_outline,
            commands::regenerate_chapter_structure,
            commands::get_task_state,
            commands::auto_draft_chapter,
            commands::auto_draft_all,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| {
            app_log::log_error(&format!("tauri runtime error: {e}"));
            panic!("error while running tauri application: {e}");
        });
}
