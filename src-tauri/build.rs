fn main() {
    // auth.rs bakes OAuth client credentials at compile time via option_env!.
    // Declaring them here makes Cargo rebuild when either variable changes.
    println!("cargo:rerun-if-env-changed=MAIL_LAUNCHER_GOOGLE_CLIENT_ID");
    println!("cargo:rerun-if-env-changed=MAIL_LAUNCHER_GOOGLE_CLIENT_SECRET");
    tauri_build::build()
}
