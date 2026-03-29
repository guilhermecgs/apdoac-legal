use tauri::{
    menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem, SubmenuBuilder},
    Emitter, Manager,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle();

            // Menu Arquivo (File)
            let new_item = MenuItemBuilder::with_id("new", "Novo")
                .accelerator("CmdOrCtrl+N")
                .build(handle)?;
            let open_item = MenuItemBuilder::with_id("open", "Abrir")
                .accelerator("CmdOrCtrl+O")
                .build(handle)?;
            let save_item = MenuItemBuilder::with_id("save", "Salvar")
                .accelerator("CmdOrCtrl+S")
                .build(handle)?;

            let arquivo_menu = SubmenuBuilder::new(handle, "Arquivo")
                .item(&new_item)
                .item(&open_item)
                .item(&save_item)
                .separator()
                .item(&PredefinedMenuItem::quit(handle, None)?)
                .build()?;

            // Menu Editar (Edit)
            let editar_menu = SubmenuBuilder::new(handle, "Editar")
                .item(&PredefinedMenuItem::undo(handle, None)?)
                .item(&PredefinedMenuItem::redo(handle, None)?)
                .separator()
                .item(&PredefinedMenuItem::cut(handle, None)?)
                .item(&PredefinedMenuItem::copy(handle, None)?)
                .item(&PredefinedMenuItem::paste(handle, None)?)
                .build()?;

            // Menu Ajuda (Help)
            let ajuda_menu = SubmenuBuilder::new(handle, "Ajuda")
                .item(&PredefinedMenuItem::about(handle, None, None)?)
                .build()?;

            let menu = MenuBuilder::new(handle)
                .item(&arquivo_menu)
                .item(&editar_menu)
                .item(&ajuda_menu)
                .build()?;

            app.set_menu(menu)?;

            app.on_menu_event(|app, event| {
                let window = app.get_webview_window("main");
                match event.id().as_ref() {
                    "new" => {
                        if let Some(win) = window {
                            let _ = win.emit("menu-new", ());
                        }
                    }
                    "open" => {
                        if let Some(win) = window {
                            let _ = win.emit("menu-open", ());
                        }
                    }
                    "save" => {
                        if let Some(win) = window {
                            let _ = win.emit("menu-save", ());
                        }
                    }
                    _ => {}
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
