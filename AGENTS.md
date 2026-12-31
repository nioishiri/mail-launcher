# AGENTS.md

## Project
- Fast Gmail companion for Windows 10/11: Tauri v2 + WebView2, Rust backend, Svelte + Vite + TypeScript frontend (npm). Gmail is the first provider; JMAP (RFC 8620/8621) is planned later.
- Gmail does not speak JMAP. Use the Gmail API + Google OAuth for Gmail; do not substitute JMAP, IMAP, or SMTP without explicit approval.
- Keep Gmail-specific types behind a mail-provider boundary so core/UI can later add JMAP and multiple accounts.

## MVP (v1)
- One Gmail account in v1, but data model and storage must support multiple accounts from the start.
- In scope: inbox/list + read, search, send/reply, labels/archive/delete, attachments, Windows notifications for new mail while the app is running.
- Out of scope: JMAP, offline reading, tray icon, global hotkey, auto-update. Closing the main window exits the app; do not leave a hidden background process without a tray icon. SQLite is a speed cache, not an offline guarantee. Sync uses polling + Gmail `history.list`; no backend or Pub/Sub.
- Performance targets: cold start < 1s, warm window reopen < 300ms, RAM < 150MB. Measure changes to these paths.

## Auth, scopes, and data
- Browser OAuth only: open the system browser for Google sign-in (never the app's WebView2), never collect passwords, and use OAuth 2.0 + PKCE (S256) with a loopback redirect.
- Google Cloud: use a Desktop app OAuth client from the owner's project. Prefer Google Auth Platform Personal mode for the owner's account; otherwise Testing mode refresh tokens expire after 7 days. Inject the client ID via `MAIL_LAUNCHER_GOOGLE_CLIENT_ID`; keep `.env` untracked, commit `.env.example`, and never embed a client secret.
- Request only `https://www.googleapis.com/auth/gmail.modify` in v1; do not request `https://mail.google.com/` or settings scopes without explicit need.
- Store OAuth tokens in Windows Credential Manager, never in the repo, logs, or SQLite. Public repo: no secrets, tokens, personal mailbox data, or local absolute paths.

## GitHub, releases, and docs
- Public repo: `nioishiri/mail-launcher`, MIT license. Meaningful changes use a feature branch + PR; docs-only/minor fixes may go directly to `main`.
- Package v1 as an NSIS per-user installer (`-setup.exe`) attached to GitHub Releases. No MSI, Microsoft Store, auto-update, or code signing in v1.
- Keep README/docs and this file in sync when setup, commands, scopes, layout, or behavior change.

## Current state (update when scaffolding lands)
- Greenfield: no source, Cargo manifest, package.json, tests, or CI yet. Frontend stack is fixed; Rust crates and SQLite schema are not chosen yet—pick a minimal set and record it here.
- Target is Windows 10/11, but Windows has no Rust/rustup/cargo on PATH and no MSVC C++ Build Tools found; Node 26.15.0, npm 11.21.3, git, and the WebView2 runtime are present. Rust 1.100.1 is present in WSL Ubuntu and not on the Windows PATH; WSL is not the normal Windows Tauri build path. Install the Windows MSVC Rust toolchain and Build Tools first.
- No build/lint/test/run commands exist yet; do not invent them. Once scaffolding exists, replace this section with the real layout and verified commands (build, lint, test, single test, run).
