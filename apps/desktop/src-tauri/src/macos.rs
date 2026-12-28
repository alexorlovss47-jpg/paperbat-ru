//! Native macOS menu bar.
//!
//! Items that act on a document are forwarded to the UI as the keyboard shortcut they stand for,
//! so the menu, the keyboard and the buttons all run the same code.
//!
//! The menu is rebuilt whenever the UI language changes, so the native menu bar follows the
//! same locale as the app itself.

use serde::Serialize;
use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager};

struct Shortcut {
    id: &'static str,
    label: &'static str,
    ru_label: &'static str,
    accelerator: &'static str,
    key: &'static str,
    shift: bool,
}

const fn item(
    id: &'static str,
    label: &'static str,
    ru_label: &'static str,
    accelerator: &'static str,
    key: &'static str,
    shift: bool,
) -> Shortcut {
    Shortcut {
        id,
        label,
        ru_label,
        accelerator,
        key,
        shift,
    }
}

const OPEN: Shortcut = item("menu-open", "Open…", "Открыть…", "Cmd+O", "o", false);
const CLOSE: Shortcut = item("menu-close", "Close Tab", "Закрыть вкладку", "Cmd+W", "w", false);
const SAVE: Shortcut = item("menu-save", "Save", "Сохранить", "Cmd+S", "s", false);
const SAVE_AS: Shortcut = item("menu-save-as", "Save As…", "Сохранить как…", "Cmd+Shift+S", "s", true);
const PRINT: Shortcut = item("menu-print", "Print…", "Печать…", "Cmd+P", "p", false);
const UNDO: Shortcut = item("menu-undo", "Undo", "Отменить", "Cmd+Z", "z", false);
const REDO: Shortcut = item("menu-redo", "Redo", "Повторить", "Cmd+Shift+Z", "z", true);
const FIND: Shortcut = item("menu-find", "Find…", "Найти…", "Cmd+F", "f", false);
const PALETTE: Shortcut = item("menu-palette", "Command Palette…", "Палитра команд…", "Cmd+K", "k", false);
const SETTINGS: Shortcut = item("menu-settings", "Settings…", "Настройки…", "Cmd+,", ",", false);
const SHORTCUTS: [&Shortcut; 10] = [
    &OPEN, &CLOSE, &SAVE, &SAVE_AS, &PRINT, &UNDO, &REDO, &FIND, &PALETTE, &SETTINGS,
];

/// Language the native menu is rendered in. Anything but Russian falls back to English.
// Debug нужен для assert_eq! в тестах (MenuLang::from_code).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuLang {
    En,
    Ru,
}

impl MenuLang {
    pub fn from_code(code: &str) -> Self {
        match code
            .split(['-', '_'])
            .next()
            .unwrap_or("en")
            .to_ascii_lowercase()
            .as_str()
        {
            "ru" => MenuLang::Ru,
            _ => MenuLang::En,
        }
    }

    fn label(self, s: &Shortcut) -> &'static str {
        match self {
            MenuLang::En => s.label,
            MenuLang::Ru => s.ru_label,
        }
    }
}

#[derive(Clone, Serialize)]
struct MenuShortcut {
    key: &'static str,
    shift: bool,
}

/// Native window title per language.
pub fn window_title(lang: MenuLang) -> String {
    match lang {
        MenuLang::En => "Paperbat — Free Offline PDF Studio".to_string(),
        MenuLang::Ru => "Paperbat — Офлайн PDF-студия".to_string(),
    }
}

pub fn install_menu(app: &AppHandle) -> tauri::Result<()> {
    install_menu_lang(app, MenuLang::En)?;
    // Register the menu event listener once so rebuilding the menu on locale
    // changes never stacks duplicate handlers.
    app.on_menu_event(|app, event| {
        let Some(shortcut) = SHORTCUTS.iter().find(|s| event.id() == s.id) else {
            return;
        };
        let hidden = app
            .get_webview_window("main")
            .is_some_and(|w| !w.is_visible().unwrap_or(true));
        if hidden {
            crate::show_main_window(app);
        }
        let _ = app.emit(
            "menu-shortcut",
            MenuShortcut {
                key: shortcut.key,
                shift: shortcut.shift,
            },
        );
    });
    Ok(())
}

/// Rebuild the native menu in the given language. Called on start and on every locale change.
pub fn install_menu_lang(app: &AppHandle, lang: MenuLang) -> tauri::Result<()> {
    let entry = |s: &Shortcut| MenuItem::with_id(app, s.id, lang.label(s), true, Some(s.accelerator));
    let separator = || PredefinedMenuItem::separator(app);
    let about = AboutMetadata {
        name: Some("Paperbat".into()),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        ..Default::default()
    };

    let (file_title, edit_title, view_title, window_title_label) = match lang {
        MenuLang::En => ("File", "Edit", "View", "Window"),
        MenuLang::Ru => ("Файл", "Правка", "Вид", "Окно"),
    };

    let app_menu = Submenu::with_items(
        app,
        "Paperbat",
        true,
        &[
            &PredefinedMenuItem::about(app, None, Some(about))?,
            &separator()?,
            &entry(&SETTINGS)?,
            &separator()?,
            &PredefinedMenuItem::services(app, None)?,
            &separator()?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &separator()?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;
    let file_menu = Submenu::with_items(
        app,
        file_title,
        true,
        &[
            &entry(&OPEN)?,
            &separator()?,
            &entry(&CLOSE)?,
            &entry(&SAVE)?,
            &entry(&SAVE_AS)?,
            &separator()?,
            &entry(&PRINT)?,
        ],
    )?;
    let edit_menu = Submenu::with_items(
        app,
        edit_title,
        true,
        &[
            &entry(&UNDO)?,
            &entry(&REDO)?,
            &separator()?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
            &separator()?,
            &entry(&FIND)?,
        ],
    )?;
    let view_menu = Submenu::with_items(
        app,
        view_title,
        true,
        &[
            &entry(&PALETTE)?,
            &separator()?,
            &PredefinedMenuItem::fullscreen(app, None)?,
        ],
    )?;
    let window_menu = Submenu::with_items(
        app,
        window_title_label,
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
        ],
    )?;
    app.set_menu(Menu::with_items(
        app,
        &[&app_menu, &file_menu, &edit_menu, &view_menu, &window_menu],
    )?)?;
    Ok(())
}

/// Switch the native menu bar and the window title to the given UI language code.
pub fn apply_locale(app: &AppHandle, code: &str) {
    let lang = MenuLang::from_code(code);
    if install_menu_lang(app, lang).is_err() {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_title(&window_title(lang));
    }
}

#[cfg(test)]
mod tests {
    use super::{MenuLang, window_title};

    #[test]
    fn menu_lang_and_title_mapping() {
        assert_eq!(MenuLang::from_code("ru"), MenuLang::Ru);
        assert_eq!(MenuLang::from_code("ru-RU"), MenuLang::Ru);
        assert_eq!(MenuLang::from_code("RU_by"), MenuLang::Ru);
        assert_eq!(MenuLang::from_code("en"), MenuLang::En);
        assert_eq!(MenuLang::from_code("ar"), MenuLang::En);
        assert!(window_title(MenuLang::Ru).contains("Офлайн PDF-студия"));
        assert!(window_title(MenuLang::En).contains("Free Offline PDF Studio"));
    }
}
