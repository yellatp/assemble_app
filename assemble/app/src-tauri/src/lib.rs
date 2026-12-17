mod commands;

use commands::get_app_config;
use commands::{
    add_target, ask_ai_hint, assess_text, fetch_catalog, get_ai_config, import_bundle,
    install_bundled, install_path, install_selected_path, install_target, list_packs,
    preview_ai_hint, remove_pack, reorder_targets, request_hint, resume_attempt,
    run_delivery_proof, run_starter_proof, save_ai_config, save_draft, save_profile,
    set_ai_api_key, start_attempt, submit_step, update_pack, update_target,
};
use commands::{
    answer_diagnostic, archive_target, document_index_status, export_backup, export_diagnostics,
    export_passport_html, get_attempt_progress, get_diagnostic, get_document_diagram,
    get_document_map, get_document_section, get_mission, get_mission_queue, get_passport,
    get_profile, get_role_catalog, get_setup_options, get_skill_progress, get_starter_mission,
    get_startup_recovery, list_missions, list_targets, load_local_packs, record_check_results,
    reindex_documents, reindex_installed_documents, request_evidence, reset_profile,
    restore_backup, set_active_target, set_path_selection,
};
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .setup(|app| {
            #[cfg(desktop)]
            app.handle()
                .plugin(tauri_plugin_updater::Builder::new().build())?;
            let state = commands::init_state(app.handle()).map_err(std::io::Error::other)?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_config,
            list_missions,
            get_mission,
            load_local_packs,
            get_starter_mission,
            run_starter_proof,
            start_attempt,
            resume_attempt,
            get_attempt_progress,
            request_evidence,
            request_hint,
            save_draft,
            record_check_results,
            submit_step,
            fetch_catalog,
            install_path,
            update_pack,
            remove_pack,
            import_bundle,
            list_packs,
            run_delivery_proof,
            get_setup_options,
            set_path_selection,
            install_selected_path,
            install_target,
            install_bundled,
            get_diagnostic,
            answer_diagnostic,
            get_mission_queue,
            get_passport,
            export_passport_html,
            export_backup,
            restore_backup,
            export_diagnostics,
            reset_profile,
            document_index_status,
            reindex_documents,
            reindex_installed_documents,
            get_document_map,
            get_document_section,
            get_document_diagram,
            ask_ai_hint,
            preview_ai_hint,
            assess_text,
            save_ai_config,
            get_ai_config,
            set_ai_api_key,
            get_profile,
            save_profile,
            get_role_catalog,
            get_skill_progress,
            get_startup_recovery,
            list_targets,
            add_target,
            update_target,
            archive_target,
            reorder_targets,
            set_active_target
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
