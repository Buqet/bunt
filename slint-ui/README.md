# Bunt Slint UI

Это изолированный Slint-каркас миграции интерфейса Bunt. Slint здесь используется как нативный desktop renderer: окно и виджеты создаются Rust/Slint, без WebView, HTML, CSS и JavaScript во время выполнения. Он добавлен в workspace рядом с `src-tauri` и `dioxus-ui`; существующий Tauri-запуск, backend и HTML-интерфейс пока остаются без изменений.

## Native-only контракт

- `slint-ui` не загружает URL, HTML-документы или JavaScript-бандлы.
- `ui/app.slint` — исходник нативного интерфейса, а не web-шаблон; стили задаются свойствами Slint и общим `Theme`.
- Legacy `ui/` используется только как временный источник baseline для parity-сверки. Он не является runtime-зависимостью Slint-приложения.
- При переносе страниц запрещено добавлять WebView, `wasm-bindgen`, DOM/CSS runtime или frontend IPC-обёртки; команды проходят через Rust `BackendPort`.

Команды `npm run dev`, `npm run build` и обычный `cargo run` теперь запускают/собирают native Slint-приложение. Старый Tauri-контур доступен только явно через `npm run legacy:tauri:dev` или `npm run legacy:tauri:build` и не используется native runtime.

## Текущий этап

- `ui/app.slint` содержит общую тёмную тему, боковую навигацию и каркасы 11 целевых разделов: `home`, `discord`, `telegram`, `vless`, `wg`, `fptn`, `dns`, `security`, `updates`, `settings`, `proxy`.
- `src/backend.rs` задаёт Tauri-независимую границу команд и событий. Реальный транспорт подключается позже отдельным адаптером; команды не переименовываются и не преобразуются на уровне Slint.
- `docs/slint-baseline.json` создаётся из текущих `ui/index.html`, `ui/styles.css` и `ui/app.js` командой `npm run slint:baseline`.

## Правила миграции

1. Не удалять и не переписывать Tauri-команды до завершения parity-проверки.
2. Переносить страницы по одной, начиная с простых (`settings`, `security`), сохраняя имена IPC-команд и событий.
3. Новая страница должна сначала получить визуальную структуру и состояния загрузки/ошибки, затем подключаться к `BackendPort`.
4. Общие цвета, типографика, отступы и состояния должны добавляться в тему/компоненты, а не дублироваться в страницах.
5. После каждой страницы запускать `cargo check -p bunt-slint-ui`, `npm run slint:baseline` и визуальную сверку; Windows 10/11 и cargo-only сборка проверяются в финальной фазе.
6. `package.json`, npm и `@tauri-apps/cli` удаляются только после подтверждённой функциональной parity и успешного Windows-прогона.

## Проверка

```bash
npm run slint:baseline
cargo check -p bunt-slint-ui
cargo test -p bunt-slint-ui
```
