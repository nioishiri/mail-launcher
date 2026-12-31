# AGENTS.md

## Project
- Fast Gmail companion for Windows 10/11: Tauri v2 + WebView2, Rust backend, Svelte 5 + SvelteKit SPA + Vite + TypeScript (npm). UI copy is Russian; code and comments are English.
- Gmail does not speak JMAP. Use the Gmail API + Google OAuth for Gmail; do not substitute JMAP, IMAP, or SMTP without explicit approval.
- Keep Gmail-specific types behind `MailProvider` (`src-tauri/src/provider.rs`) and the generic models in `models.rs`; commands, cache, sync, and UI must stay provider-agnostic so JMAP and multiple accounts can be added later.

## MVP (v1)
- One Gmail account in v1, but all SQLite rows and provider calls are keyed by `account_id`; keep it that way.
- In scope: inbox/list + read, search, send/reply, labels/archive/delete, attachments, Windows notifications while the app is running.
- Out of scope: JMAP, offline reading, tray icon, global hotkey, auto-update, MSI/Store, code signing. Closing the main window exits the app; do not leave a hidden background process without a tray icon.
- Sync is polling `history.list` every 15s plus a SQLite cache for fast startup/fallback; no backend or Pub/Sub. SQLite is not an offline guarantee.
- Performance targets: cold start < 1s, warm window reopen < 300ms, app process RAM < 150MB. Measure the app process and WebView2 children separately: the idle WebView2 runtime adds ~200MB private / ~340MB working set, so a 150MB total-tree budget is not achievable with Tauri.

## Auth, scopes, data
- Browser OAuth only: system browser (never WebView), no password collection, OAuth 2.0 + PKCE (S256) + loopback redirect. Never add embedded login or collect Google passwords.
- Google Cloud: Desktop OAuth client; prefer Personal mode, otherwise Testing mode allows only test users and refresh tokens expire after 7 days. Google issues a client secret even for Desktop clients and its token endpoint rejects requests without it (`invalid_request: client_secret is missing`), even with PKCE. Both credentials come from `MAIL_LAUNCHER_GOOGLE_CLIENT_ID` and `MAIL_LAUNCHER_GOOGLE_CLIENT_SECRET` (`dotenvy` at runtime, `option_env!` baked at build); `build.rs` emits `rerun-if-env-changed` for both. `.env` stays untracked; `.env.example` is committed. Never log the secret or put it in SQLite.
- Request only `https://www.googleapis.com/auth/gmail.modify` in v1; do not add `https://mail.google.com/` or settings scopes without explicit need.
- Store tokens only through `CredentialManagerStore` (Windows Credential Manager), never in SQLite, logs, or the repo. `logout` wipes token and cache under `sync_lock`.
- Treat email HTML as untrusted: render it only in `<iframe sandbox="">` (no scripts/same-origin), never in the main DOM via `{@html}`. Keep MIME header/filename sanitization (`mime.rs`, `commands.rs`).
- Public repo: no tokens, secrets, mailbox data, or local absolute paths.

## GitHub, releases, docs
- Public repo: `nioishiri/mail-launcher`, MIT license. Meaningful changes use a feature branch + PR; docs-only/minor fixes may go directly to `main`.
- Package v1 as an NSIS per-user installer via `npm run tauri build` (`bundle.targets` is `["nsis"]`). No MSI, Store, auto-update, or code signing.
- Keep README/docs and this file in sync when setup, commands, scopes, layout, or behavior change.

## Layout and commands
- Frontend: `src/` (SvelteKit SPA, `ssr = false`; typed `invoke` wrappers and components under `src/lib/`). Backend: `src-tauri/src/` (`commands`, `auth`, `gmail`, `provider`, `cache`, `sync`, `mime`, `state`, `models`). Cache: Tauri `app_data_dir()/cache.db`; tokens: Credential Manager.
- Build from Windows PowerShell with the MSVC toolchain, not WSL. Requires Rust stable MSVC, Visual Studio C++ Build Tools, Node LTS/npm. `npm run tauri dev` starts Vite + the app; OAuth uses a random `127.0.0.1` loopback port.
- `npm run check` — svelte-check; `npm run build` — static SvelteKit build into `build/`.
- `cargo test --manifest-path src-tauri/Cargo.toml` — Rust unit tests; single module: `cargo test --manifest-path src-tauri/Cargo.toml mime::tests::`.
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`; `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check` (drop `--check` to format).
- `npm run tauri build` — NSIS installer under `src-tauri/target/release/bundle/nsis/`. Set `MAIL_LAUNCHER_GOOGLE_CLIENT_ID` and `MAIL_LAUNCHER_GOOGLE_CLIENT_SECRET` in the shell before building so both are baked in for release.
- CI: `.github/workflows/ci.yml` on `windows-latest` runs `npm run check`, `npm run build`, `cargo fmt --check`, clippy, and Rust tests. Pushing a `v*` tag triggers `.github/workflows/release.yml`, which builds and attaches the NSIS installer to a GitHub Release using repository variable `MAIL_LAUNCHER_GOOGLE_CLIENT_ID` and repository secret `MAIL_LAUNCHER_GOOGLE_CLIENT_SECRET`.
- Do not run `npm audit fix --force`: advisories in SvelteKit 2 are fixed only by jumping to SvelteKit 3, which removes `$lib`/`svelte.config.js` and breaks the current SPA. This app uses no server, form-action, remote-function, or prerender features from those advisories; migrate deliberately later.
