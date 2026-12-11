mod backend;
mod native_settings;

slint::include_modules!();

use std::sync::{Arc, Mutex};

fn module_command(page: &str, action: &str, enabled: bool) -> &'static str {
    match (page, action, enabled) {
        ("discord", "toggle", true) => "zapret_start",
        ("discord", "toggle", false) => "zapret_stop",
        ("telegram", "toggle", true) => "telegram_start",
        ("telegram", "toggle", false) => "telegram_stop",
        ("vless", "toggle", true) => "vless_connect",
        ("vless", "toggle", false) => "vless_disconnect",
        ("wg", "toggle", true) => "wg_connect",
        ("wg", "toggle", false) => "wg_disconnect",
        ("fptn", "toggle", true) => "fptn_connect",
        ("fptn", "toggle", false) => "fptn_disconnect",
        ("dns", "toggle", true) => "dns_apply",
        ("dns", "toggle", false) => "dns_reset",
        ("proxy", "toggle", true) => "proxy_connect",
        ("proxy", "toggle", false) => "proxy_disconnect",
        ("security", "check", _) => "integrity_check",
        ("updates", "check", _) => "check_update",
        (_, "check", _) => "module_status",
        (_, "repair", _) => "module_repair",
        (_, "log", _) => "module_log",
        _ => "module_action",
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
    let weak = app.as_weak();
    app.on_select_page(move |page| {
        if let Some(app) = weak.upgrade() {
            app.set_current_page(page);
            app.set_module_status("Готово".into());
            app.set_module_log("Операций пока нет.".into());
            app.set_module_enabled(false);
        }
    });
    let settings = native_settings::NativeSettings::load();
    app.set_settings_autostart(settings.autostart);
    app.set_settings_autostart_admin(settings.autostart_admin);
    app.set_settings_tray(settings.tray);
    app.set_settings_notify(settings.notify);
    app.set_settings_autoupdate(settings.autoupdate);
    app.set_settings_animations(settings.animations);
    app.set_settings_titlebar_style(settings.titlebar_style.clone().into());

    let weak = app.as_weak();
    app.on_settings_changed(move |name, value| {
        let Some(app) = weak.upgrade() else { return };
        let mut settings = native_settings::NativeSettings::load();
        match name.as_str() {
            "autostart" => settings.autostart = value,
            "autostart_admin" => {
                settings.autostart_admin = value;
                if value {
                    settings.autostart = false;
                    app.set_settings_autostart(false);
                }
            }
            "tray" => settings.tray = value,
            "notify" => settings.notify = value,
            "autoupdate" => settings.autoupdate = value,
            "animations" => settings.animations = value,
            _ => return,
        }
        if let Err(error) = settings.save() {
            eprintln!("Не удалось сохранить настройку {name}: {error}");
        }
    });

    let weak = app.as_weak();
    app.on_settings_titlebar_changed(move |style| {
        let Some(_app) = weak.upgrade() else { return };
        let mut settings = native_settings::NativeSettings::load();
        settings.titlebar_style = style.to_string();
        if let Err(error) = settings.save() {
            eprintln!("Не удалось сохранить стиль заголовка: {error}");
        }
    });

    app.set_module_status("Готово".into());
    app.set_module_log("Операций пока нет.".into());
    let module_state = Arc::new(Mutex::new((false, String::from("Операций пока нет."))));
    let state_for_toggle = Arc::clone(&module_state);
    let weak = app.as_weak();
    app.on_module_toggle(move |enabled| {
        let Some(app) = weak.upgrade() else { return };
        let page = app.get_current_page().to_string();
        let command = module_command(&page, "toggle", enabled);
        let status = if enabled { "Включение запрошено" } else { "Остановка запрошена" };
        let log = format!("Команда {command} подготовлена для native backend. Backend bridge подключается поэтапно.");
        *state_for_toggle.lock().expect("module state poisoned") = (enabled, log.clone());
        app.set_module_enabled(enabled);
        app.set_module_status(status.into());
        app.set_module_log(log.into());
    });

    let state_for_action = Arc::clone(&module_state);
    let weak = app.as_weak();
    app.on_module_action(move |action| {
        let Some(app) = weak.upgrade() else { return };
        let page = app.get_current_page().to_string();
        let command = module_command(&page, action.as_str(), false);
        let status = match action.as_str() {
            "check" => "Проверка выполнена",
            "repair" => "Восстановление запрошено",
            "log" => "Журнал обновлён",
            _ => "Готово",
        };
        let log = format!(
            "Действие {action}: команда {command}. Native backend bridge подключается поэтапно."
        );
        let enabled = state_for_action.lock().expect("module state poisoned").0;
        app.set_module_enabled(enabled);
        app.set_module_status(status.into());
        app.set_module_log(log.into());
    });
    app.run()
}
