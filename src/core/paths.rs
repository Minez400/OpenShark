use std::ffi::OsString;
use std::path::PathBuf;

/// Pure path resolver separated from OS env access so every platform rule is deterministically tested.
pub fn resolve_config_dir(
    xdg_config_home: Option<OsString>,
    appdata: Option<OsString>,
    home: Option<OsString>,
    is_windows: bool,
) -> PathBuf {
    if let Some(xdg) = xdg_config_home.filter(|v| !v.is_empty()) {
        return PathBuf::from(xdg).join("openshark");
    }
    if is_windows && let Some(app) = appdata.filter(|v| !v.is_empty()) {
        return PathBuf::from(app).join("OpenShark");
    }
    if let Some(h) = home.filter(|v| !v.is_empty()) {
        return PathBuf::from(h).join(".config").join("openshark");
    }
    PathBuf::from(".").join("openshark-config")
}

/// Returns the user configuration directory (`%APPDATA%\OpenShark` on Windows,
/// `$XDG_CONFIG_HOME/openshark` or `$HOME/.config/openshark` on Linux/macOS).
pub fn config_dir() -> PathBuf {
    resolve_config_dir(
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::var_os("APPDATA"),
        std::env::var_os("HOME"),
        cfg!(target_os = "windows"),
    )
}

pub fn config_file_path() -> PathBuf {
    config_dir().join("config.json")
}

pub fn crash_log_path() -> PathBuf {
    config_dir().join("crash.log")
}

pub fn user_devices_dir() -> PathBuf {
    config_dir().join("devices")
}

pub fn user_home_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(profile) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
        return PathBuf::from(profile);
    }
    std::env::var_os("HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_xdg_override_first_on_any_platform() {
        let dir = resolve_config_dir(
            Some(OsString::from("/tmp/custom-xdg")),
            Some(OsString::from(r"C:\Users\Test\AppData\Roaming")),
            Some(OsString::from("/home/test")),
            true,
        );
        assert_eq!(dir, PathBuf::from("/tmp/custom-xdg").join("openshark"));
    }

    #[test]
    fn resolves_appdata_on_windows_when_xdg_absent() {
        let dir = resolve_config_dir(
            None,
            Some(OsString::from(r"C:\Users\Test\AppData\Roaming")),
            Some(OsString::from("/home/test")),
            true,
        );
        assert_eq!(
            dir,
            PathBuf::from(r"C:\Users\Test\AppData\Roaming").join("OpenShark")
        );
    }

    #[test]
    fn resolves_home_dot_config_on_linux() {
        let dir = resolve_config_dir(None, None, Some(OsString::from("/home/alice")), false);
        assert_eq!(dir, PathBuf::from("/home/alice/.config/openshark"));
    }
}
