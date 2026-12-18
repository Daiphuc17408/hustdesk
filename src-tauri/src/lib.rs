use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use url::Url;

const WEB_URL: &str = "https://chat.zalo.me";
const ALLOWED_EXACT_HOSTS: &[&str] = &[
    "chat.zalo.me",
    "id.zalo.me",
    "login.zalo.me",
    "zalo.me",
    "zaloapp.com",
    "zing.vn",
];
const ALLOWED_SUFFIXES: &[&str] = &[
    ".zalo.me",
    ".zaloapp.com",
    ".zdn.vn",
    ".zadn.vn",
    ".zing.vn",
];

fn is_allowed_url(raw: &str) -> bool {
    if raw == "about:blank" {
        return true;
    }
    let Ok(parsed) = Url::parse(raw) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let host_lower = host.to_ascii_lowercase();
    ALLOWED_EXACT_HOSTS.contains(&host_lower.as_str())
        || ALLOWED_SUFFIXES
            .iter()
            .any(|suffix| host_lower.ends_with(suffix))
}

/// Launches the minimal HustDesk desktop window directly onto the web session.
pub fn run() {
    let result = tauri::Builder::default()
        .setup(|app| {
            let profile_dir = app.path().app_data_dir()?.join("profile");
            std::fs::create_dir_all(&profile_dir)?;

            let url = Url::parse(WEB_URL).map_err(|err| err.to_string())?;
            let mut builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("HustDesk")
                .inner_size(1200.0, 820.0)
                .min_inner_size(720.0, 520.0)
                .resizable(true)
                .data_directory(profile_dir)
                .on_navigation(|target| is_allowed_url(target.as_str()));

            if let Some(icon) = app.default_window_icon() {
                builder = builder.icon(icon.clone())?;
            }

            builder.build()?;
            Ok(())
        })
        .run(tauri::generate_context!());

    if let Err(err) = result {
        eprintln!("HustDesk runtime error: {err}");
        std::process::exit(1);
    }
}
