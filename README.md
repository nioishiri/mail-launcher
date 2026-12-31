# Mail Launcher

Быстрый и лёгкий компаньон Gmail для Windows 10/11 на Rust, Tauri v2, Svelte 5 и TypeScript.

> Ранняя версия (MVP): один Gmail-аккаунт, Gmail API + Google OAuth. JMAP-провайдер запланирован на следующие версии.

## Возможности

- Вход через Google в **системном браузере**: OAuth 2.0 Authorization Code + PKCE (S256), loopback `http://127.0.0.1:<port>`. Приложение не запрашивает и не хранит пароль.
- Запрашивается только scope `https://www.googleapis.com/auth/gmail.modify`.
- Токены хранятся в Windows Credential Manager; SQLite-кэш — в `%APPDATA%\com.nioishiri.maillauncher\cache.db`.
- Входящие, системные папки и пользовательские метки, чтение писем, поиск Gmail, отправка и ответ, вложения (сохранение в «Загрузки», отправка небольших файлов), архивирование, корзина, звёздочка, прочитано/не прочитано.
- Уведомления о новых письмах, пока приложение запущено: polling `history.list` каждые 15 секунд.
- Кэш списков и открытых писем для быстрого повторного запуска и показа ранее загруженных данных при сетевой ошибке.
- HTML письма отображается только в изолированном `<iframe sandbox="">`.

Не входит в v1: JMAP, полноценный офлайн-режим, иконка в трее, глобальная горячая клавиша, несколько аккаунтов в интерфейсе, push через Pub/Sub, автообновление, MSI/Microsoft Store, подпись кода.

## Требования

- Windows 10/11 x64.
- [Rust](https://rustup.rs/) с toolchain `stable-x86_64-pc-windows-msvc` (проверено на Rust 1.101.0).
- Visual Studio Build Tools 2022 с workload **Desktop development with C++** (MSVC и Windows SDK).
- Node.js LTS и npm (проверено на Node 26.15.0, npm 11.21.3).
- Microsoft Edge WebView2 Runtime (обычно уже установлен в Windows 10/11).
- Собственный проект Google Cloud с включённым Gmail API и OAuth-клиентом типа **Desktop app**.

> Собирать приложение нужно из Windows (PowerShell). Rust из WSL не заменяет Windows MSVC toolchain для Tauri.

## Настройка Google Cloud

1. Создайте проект в [Google Cloud Console](https://console.cloud.google.com/) и включите **Gmail API**.
2. Откройте **Google Auth Platform**. Для личного использования выберите **Personal mode**, если он доступен для вашего аккаунта: он не требует верификации приложения.
   Если используется **Testing mode**, добавьте свой Google-аккаунт в **Test users**. Учтите: в Testing mode refresh token истекает через 7 дней.
3. В разделе **Clients** создайте OAuth-клиент типа **Desktop app** и скопируйте **Client ID** и **Client secret**. Google выдаёт секрет даже Desktop-клиентам, и его token endpoint требует `client_secret` при обмене кода на токены и при обновлении токена (PKCE при этом тоже используется). Для установленных приложений Google считает этот секрет неконфиденциальным, но в git его всё равно не коммитят.
4. Скопируйте `.env.example` в `.env` и укажите оба значения:

   ```powershell
   Copy-Item .env.example .env
   # отредактируйте .env:
   # MAIL_LAUNCHER_GOOGLE_CLIENT_ID=ваш-client-id.apps.googleusercontent.com
   # MAIL_LAUNCHER_GOOGLE_CLIENT_SECRET=GOCSPX-ваш-client-secret
   ```

   `.env` не коммитится. Для release-сборки задайте обе переменные окружения перед сборкой, чтобы они попали в бинарник на этапе компиляции:

   ```powershell
   $env:MAIL_LAUNCHER_GOOGLE_CLIENT_ID = "ваш-client-id.apps.googleusercontent.com"
   $env:MAIL_LAUNCHER_GOOGLE_CLIENT_SECRET = "GOCSPX-ваш-client-secret"
   npm run tauri build
   ```

5. Для публичного распространения приложения среди других пользователей scope `gmail.modify` относится к restricted scopes и требует верификации Google. Текущая версия рассчитана на личное использование.

## Установка и запуск

```powershell
npm install
npm run tauri dev
```

При первом запуске нажмите «Войти через Google»: откроется системный браузер, после согласия приложение получит токены и загрузит входящие.

## Команды

| Задача | Команда |
| --- | --- |
| Запуск в dev-режиме | `npm run tauri dev` |
| Проверка типов фронтенда | `npm run check` |
| Сборка фронтенда | `npm run build` |
| Все Rust-тесты | `cargo test --manifest-path src-tauri/Cargo.toml` |
| Один модуль Rust-тестов | `cargo test --manifest-path src-tauri/Cargo.toml mime::tests::` |
| Clippy (строгий) | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` |
| Проверка форматирования Rust | `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check` |
| Автоформат Rust | `cargo fmt --manifest-path src-tauri/Cargo.toml --all` |
| NSIS-установщик | `$env:MAIL_LAUNCHER_GOOGLE_CLIENT_ID = "..."; $env:MAIL_LAUNCHER_GOOGLE_CLIENT_SECRET = "..."; npm run tauri build` |

NSIS-установщик создаётся в `src-tauri/target/release/bundle/nsis/`. CI (`.github/workflows/ci.yml`) на `windows-latest` запускает `npm run check`, `npm run build`, `cargo fmt --check`, `clippy` и `cargo test`.

Для релиза задайте переменную репозитория `MAIL_LAUNCHER_GOOGLE_CLIENT_ID` (Settings → Secrets and variables → Actions → Variables) и секрет репозитория `MAIL_LAUNCHER_GOOGLE_CLIENT_SECRET` (Settings → Secrets and variables → Actions → Secrets), затем отправьте тег вида `v0.1.0`. Workflow `.github/workflows/release.yml` соберёт NSIS-установщик и прикрепит его к GitHub Release.

## Архитектура

```text
src/                      SvelteKit SPA: Svelte 5 runes, TypeScript, русский интерфейс
  lib/                    типизированные обёртки invoke, форматирование, компоненты
  routes/+page.svelte     состояние приложения и компоновка экранов
src-tauri/src/
  lib.rs                  сборка Tauri, DI, запуск polling-цикла
  commands.rs             Tauri-команды и сохранение вложений
  state.rs                AppState и ensure_account
  models.rs               JSON-контракт с фронтендом (camelCase)
  provider.rs             MailProvider trait, ProviderPage, HistoryBatch
  gmail.rs                адаптер Gmail API (REST)
  auth.rs                 OAuth PKCE + loopback, TokenManager, Credential Manager
  cache.rs                SQLite-кэш (rusqlite bundled), схема и запросы
  sync.rs                 polling history.list, уведомления, событие mail://changed
  mime.rs                 сборка RFC 5322/MIME, кодирование заголовков и base64url
```

- **Граница провайдера.** Команды, кэш, синхронизация и UI работают с `MailProvider` и общими моделями. Gmail-специфика изолирована в `gmail.rs`; будущий JMAP-провайдер реализует тот же trait без переписывания UI и хранилища.
- **Модель нескольких аккаунтов.** В v1 аккаунт один, но таблицы SQLite и методы провайдера ключуются по `account_id` (email), поэтому добавление второго аккаунта не потребует миграции схемы.
- **Вход.** `start_login` поднимает loopback-сервер на `127.0.0.1`, открывает системный браузер, проверяет `state`, обменивает код на токены (PKCE S256 + client secret Desktop-клиента, как требует Google token endpoint) и сохраняет пользовательские токены в Windows Credential Manager. При 401 от Gmail токен принудительно обновляется один раз, запрос повторяется.
- **Быстрый старт.** `bootstrap` читает токен и SQLite-кэш без сети. Фронтенд сразу показывает кэшированные метки и входящие, затем обновляет их из Gmail.
- **Синхронизация.** Раз в 15 секунд `sync_new_mail` вызывает `history.list` с сохранённым `historyId`. Новые письма INBOX загружаются, кэшируются, показывается Windows-уведомление и событие `mail://changed`. Если Gmail сообщает, что курсор устарел, baseline сбрасывается без спама уведомлениями.
- **Одно окно.** Закрытие главного окна завершает процесс; фонового процесса без трея нет.

## Производительность

Замеры релизной сборки на машине разработки (экран входа, без загруженной почты):

- первое появление окна: ~0,95 с от запуска процесса;
- процесс `mail-launcher.exe`: ~26–34 МБ working set;
- всё дерево процессов WebView2: ~203 МБ private / ~341 МБ working set.

Цель по памяти <150 МБ относится к процессу приложения. WebView2 добавляет собственные процессы и память, поэтому общий бюджет <150 МБ при выборе Tauri + WebView2 недостижим; если он критичен, нужен другой UI-стек.

## Безопасность и данные

- Пароль Google никогда не попадает в приложение: вход идёт в системном браузере, не во встроенном WebView.
- OAuth-токены не пишутся в SQLite, логи или репозиторий. `logout` удаляет запись из Credential Manager и очищает кэш.
- HTML письма рендерится в `<iframe sandbox="">` (без скриптов, same-origin и навигации), а не через `{@html}` в основном документе.
- Заголовки писем очищаются от CR/LF, имена вложений санитизируются; файлы сохраняются в «Загрузки» с уникальным именем и не перезаписывают существующие.
- В репозиторий не коммитятся `.env`, токены, письма и другие персональные данные.

## Ограничения v1

- Только Gmail API; JMAP и другие провайдеры — позже.
- Один Gmail-аккаунт в интерфейсе.
- Уведомления работают только при запущенном приложении; после закрытия окна процесс завершается.
- Офлайн-режим не гарантируется: кэш ускоряет запуск и помогает показать ранее загруженный список при сетевой ошибке, но тела писем и вложения загружаются по мере открытия.
- Отправка письма с вложениями ограничена ~3,5 МБ исходного MIME (simple upload JSON, с запасом под лимит ~5 МБ). Большие вложения требуют multipart/resumable upload и появятся позже.
- Нет подписи кода: Windows SmartScreen может предупреждать при запуске установщика.
- Нет автообновления, MSI и Microsoft Store. Установщик — NSIS для текущего пользователя.
- Для публичного распространения потребуется верификация Google (restricted scope `gmail.modify`).

## Лицензия

[MIT](LICENSE)
