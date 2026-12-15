//! Never give the WebView a general-purpose opener or accept a URL from IPC.
use super::Gate;
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};

const SITE: &str = "https://senseidanielmendes.com/";
const SOURCE: &str = "https://github.com/DanielMendesSensei/VaultCenter";
const UNAVAILABLE: &str = "Não foi possível abrir o navegador padrão.";

fn destination(data: &Value) -> Result<&'static str> {
    ensure!(
        data.as_object().is_some_and(|o| o.len() == 1),
        "Link indisponível."
    );
    match data["target"].as_str() {
        Some("site") => Ok(SITE),
        Some("source") => Ok(SOURCE),
        _ => bail!("Link indisponível."),
    }
}

pub(super) async fn open(gate: Gate, data: &Value) -> Result<Value> {
    let ticket = gate.session()?.authorize("openAboutLink")?;
    let url = destination(data)?;
    tokio::task::spawn_blocking(move || {
        gate.verify(ticket)?;
        ensure!(launch(url), UNAVAILABLE);
        gate.verify(ticket)?;
        Ok(json!({"ok":true}))
    })
    .await
    .context(UNAVAILABLE)?
}

#[cfg(not(windows))]
fn launch(url: &'static str) -> bool {
    use std::process::{Command, Stdio};

    #[cfg(target_os = "macos")]
    let mut command = Command::new("/usr/bin/open");
    #[cfg(not(target_os = "macos"))]
    let mut command = {
        let mut gio = Command::new("/usr/bin/gio");
        gio.arg("open");
        gio
    };

    // Keep the user's desktop session but do not forward developer credentials.
    command.env_clear().env("PATH", "/usr/bin:/bin");
    for key in [
        "HOME",
        "USER",
        "LANG",
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XAUTHORITY",
        "DBUS_SESSION_BUS_ADDRESS",
        "XDG_CURRENT_DESKTOP",
        "XDG_RUNTIME_DIR",
        "XDG_CONFIG_HOME",
        "XDG_DATA_HOME",
        "XDG_DATA_DIRS",
        "TMPDIR",
    ] {
        if let Some(value) = std::env::var_os(key) {
            command.env(key, value);
        }
    }
    command
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

#[cfg(windows)]
fn launch(url: &'static str) -> bool {
    use std::ptr::null;
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            window: *const std::ffi::c_void,
            operation: *const u16,
            file: *const u16,
            parameters: *const u16,
            directory: *const u16,
            show: i32,
        ) -> isize;
    }
    let wide: Vec<_> = url.encode_utf16().chain([0]).collect();
    // SAFETY: the only non-null pointer is a NUL-terminated UTF-16 URL
    // from the two constants above and stays alive throughout the OS call.
    unsafe { ShellExecuteW(null(), null(), wide.as_ptr(), null(), null(), 1) > 32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::{handle, Locale, LOCKED};

    #[test]
    fn only_the_two_fixed_https_destinations_are_allowed() {
        assert_eq!(
            destination(&json!({"target":"site"})).unwrap(),
            "https://senseidanielmendes.com/"
        );
        assert_eq!(
            destination(&json!({"target":"source"})).unwrap(),
            "https://github.com/DanielMendesSensei/VaultCenter"
        );
        for input in [
            json!(null),
            json!({}),
            json!({"target":"Site"}),
            json!({"target":"site "}),
            json!({"target":"file:///tmp"}),
            json!({"target":"https://example.invalid"}),
            json!({"target":"site","url":SOURCE}),
            json!({"target":["site"]}),
            json!({"target":"source","workspace":"demo"}),
        ] {
            assert!(destination(&input).is_err());
        }
    }

    #[tokio::test]
    async fn even_valid_destinations_require_an_unlocked_session() {
        for target in ["site", "source"] {
            let error = handle(
                Gate::default(),
                "openAboutLink",
                json!({"target":target}),
                Locale::default(),
            )
            .await
            .unwrap_err();
            assert_eq!(error.to_string(), LOCKED);
        }
    }
}
