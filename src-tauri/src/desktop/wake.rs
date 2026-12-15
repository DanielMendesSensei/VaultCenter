//! The widget cannot navigate a WebView, provide a path or perform an action.
//! Only focus the local window for a live owner-reviewable request.
use super::{Gate, Manager};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::time::{Duration, Instant};
use vaultcenter_core::{dispatch, review_signal};

async fn available(id: &str) -> Result<()> {
    let spaces = dispatch("workspaces", json!({})).await?;
    let local = spaces
        .as_array()
        .and_then(|list| {
            list.iter()
                .find(|w| w["local"] == true && w["demo"] == false)
        })
        .context("Escolha o cofre local.")?;
    let r = dispatch(
        "requestReview",
        json!({"workspace":local["workspace"],"id":id}),
    )
    .await?;
    ensure!(
        r["id"] == id && r["env"] == "dev" && (r["kind"] == "import" || r["kind"] == "bind"),
        "Pedido indisponível."
    );
    Ok(())
}

pub(super) fn listen(app: tauri::AppHandle) {
    let Ok(lease) = review_signal::listen() else {
        return;
    };
    tauri::async_runtime::spawn(async move {
        let _lease = lease;
        loop {
            tokio::time::sleep(Duration::from_millis(750)).await;
            let Ok(Some(id)) = review_signal::receive() else {
                continue;
            };
            if available(&id).await.is_err() {
                continue;
            }
            let Some(window) = app.get_webview_window("main") else {
                break;
            };
            let state = app.state::<Gate>();
            if let Ok(mut slot) = state.review.lock() {
                *slot = Some((Instant::now(), id));
            }
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
            // Repeated focus requests must not monopolize the desktop.
            tokio::time::sleep(Duration::from_secs(3)).await;
        }
    });
}

pub(super) fn take(gate: &Gate) -> Result<Value> {
    // A locked window may be brought forward but no review is delivered
    // until the owner unlocks. This poll does not count as user activity.
    if !gate.session()?.open() {
        return Ok(Value::Null);
    }
    let signal = gate.review.lock().ok().and_then(|mut s| s.take());
    Ok(json!(signal
        .filter(|(at, _)| at.elapsed() < Duration::from_secs(120))
        .map(|(_, id)| id)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signal_cannot_unlock_or_extend_the_session_and_is_single_use() {
        let gate = Gate::default();
        *gate.review.lock().unwrap() = Some((Instant::now(), "test-only".into()));
        assert_eq!(take(&gate).unwrap(), Value::Null);
        let before = Instant::now() - Duration::from_secs(5);
        gate.session().unwrap().last = Some(before);
        assert_eq!(take(&gate).unwrap(), "test-only");
        assert_eq!(take(&gate).unwrap(), Value::Null);
        assert_eq!(gate.session().unwrap().last, Some(before));
        *gate.review.lock().unwrap() = Some((before - Duration::from_secs(120), "old".into()));
        assert_eq!(take(&gate).unwrap(), Value::Null);
    }
}
