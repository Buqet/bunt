mod backend;
mod native_settings;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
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
    app.run()
}
