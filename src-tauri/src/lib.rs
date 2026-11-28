mod ass;
mod builds;
mod commands;
pub mod db;
mod favorites;
mod import;

use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_dir = app.path().app_data_dir()?;
            if !app_dir.exists() {
                std::fs::create_dir_all(&app_dir)?;
            }

            let db_path = app_dir.join("mh-aio.db");
            let db = db::Database::new(&db_path)?;

            app.manage(db);

            // R13 (tray A): additive tray icon — Show/Hide + Quit.
            // Window close still quits normally; no close-to-tray behavior.
            let show = MenuItemBuilder::with_id("show", "Show").build(app)?;
            let quit = MenuItemBuilder::with_id("quit", "Quit").build(app)?;
            let menu = MenuBuilder::new(app).items(&[&show, &quit]).build()?;
            let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))?;
            let _tray = TrayIconBuilder::new()
                .icon(icon)
                .menu(&menu)
                .tooltip("MH-AIO - Monster Hunter Encyclopedia")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_monsters,
            commands::get_weapons,
            commands::get_armor,
            commands::get_quests,
            commands::get_items,
            commands::get_skills,
            commands::get_monster_detail,
            commands::get_monster_dedicated_sets,
            commands::get_weapon_detail,
            commands::get_armor_detail,
            commands::get_armor_sets,
            commands::get_armor_set_detail,
            commands::global_search,
            commands::get_quest_detail,
            commands::get_item_detail,
            commands::get_skill_detail,
            commands::get_decorations,
            commands::get_decoration_detail,
            commands::search_armor_sets,
            commands::get_combinations,
            commands::get_charms,
            commands::get_hunter_charms,
            commands::get_hunter_charm_detail,
            commands::get_charm_detail,
            commands::get_comrade_weapons,
            commands::get_comrade_armor,
            commands::get_comrade_skills,
            commands::get_buddy_weapons,
            commands::get_buddy_armor,
            commands::get_endemic_life,
            commands::get_melder_recipes,
            commands::get_mhw_mantles,
            commands::get_mhw_mantle_detail,
            commands::get_palico_gadgets,
            commands::get_palico_gadget_detail,
            commands::list_builds,
            commands::save_build,
            commands::get_build,
            commands::delete_build,
            commands::import_build,
            commands::list_favorites,
            commands::toggle_favorite,
            commands::remove_favorite,
            commands::preview_import,
            commands::apply_import,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
