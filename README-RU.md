# Paperbat — RU

Русская локализация [Paperbat](https://github.com/TargetZero1/paperbat) — офлайн-PDF-редактора на
чистом Rust (Tauri 2 + Leptos WASM, CLI, MCP-сервер).

Upstream: `TargetZero1/paperbat` · Лицензия: MIT · Ветка: `main` (1 коммит поверх upstream).

## Что здесь поправлено

Апстрим заявляет 21 локаль с полным паритетом ключей, но в `ru.json` этого не было:

1. **27 ключей отсутствовали целиком** — весь блок комментариев (`studio.comments.*`),
   офлайн-OCR (`studio.ocr.*`) и пункт меню `studio.tool_ocr`. UI откатывался на английский
   фолбэк: «Comments (0)», «Recognize Text (Offline OCR)».
2. **23 значения остались на английском** — OCR-движки, разбиение по закладкам, шрифты.
3. **Нативное меню macOS было захардкожено по-английски** (`File/Edit/View/Window`,
   `Open…`, `Save`, `Print…`) и не зависело от языка интерфейса. Заголовок окна —
   «Paperbat — Free Offline PDF Studio».

Исправлено:

- `apps/desktop/src-ui/locales/ru.json` — 907 → **934 ключа**.
- `apps/desktop/src-tauri/src/macos.rs` — `MenuLang::{En,Ru}`, `install_menu_lang()`,
  `apply_locale()`; русские подписи всех пунктов меню и заголовка окна.
- `apps/desktop/src-tauri/src/lib.rs` — Tauri-команда `cmd_apply_locale`.
- `apps/desktop/src-ui/src/i18n.rs` — `sync_native_locale()` сообщает нативной стороне
  про любую смену языка, поэтому меню перестраивается сразу.

Итог: меню macOS — «Файл / Правка / Вид / Окно», заголовок окна — «Paperbat — Офлайн PDF-студия».

## Сборка на macOS

Готовых macOS-сборок в апстриме нет (issue #15), поэтому собираем из исходников:

```bash
git clone https://github.com/alexorlovss47-jpg/paperbat-ru.git
cd paperbat-ru
bash scripts/build-macos.sh
```

Скрипт поставит Rust, wasm-таргет, Trunk и Tauri CLI, затем соберёт `Paperbat.app` и `.dmg`
под Apple Silicon. Сборка подписывается adhoc — `xattr -dr com.apple.quarantine` после
копирования в `/Applications`.

CLI собирается отдельно и быстро:

```bash
cargo build --release -p paperbat-cli   # → target/release/paperbat
```

## MCP-сервер

В репозитории есть 24 stdio-инструмента для ИИ-агентов:

```bash
paperbat mcp --read-root ~/Documents --write-root ~/Documents/out
```

Инструменты: `pdf_inspect`, `pdf_extract_text`, `pdf_render_page`, `pdf_merge`, `pdf_split`,
`pdf_burst`, `pdf_split_bookmarks`, `pdf_compress`, `pdf_from_images`, `pdf_export_docx`,
`pdf_export_md`, `pdf_export_html`, `pdf_preflight`, `pdf_bookmarks`, `pdf_list_forms`,
`pdf_fill_forms`, `pdf_crop`, `pdf_bates`, `pdf_sanitize`, `pdf_compare`, `pdf_summary`,
`pdf_insert_blank`, `pdf_insert_image`, `pdf_ocr`.

## Благодарность

Оригинальный проект — [TargetZero1/paperbat](https://github.com/TargetZero1/paperbat),
автор Vijay Brara и контрибьюторы. Этот репозиторий — только патч локализации,
все права на исходный код принадлежат апстриму (MIT).
