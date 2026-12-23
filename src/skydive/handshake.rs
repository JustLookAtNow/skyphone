use serde::Deserialize;
use serde_json::{json, Value};
use thiserror::Error;

use crate::auth::AuthCredentials;

pub const DEFAULT_SD_URL: &str = "https://chatgpt.com/realtime/sd";
// Identify this client by its own build. Skyphone is not a particular release
// of the first-party desktop application.
pub const SKYDIVE_USER_AGENT: &str = concat!("skyphone/", env!("CARGO_PKG_VERSION"));
pub const DEFAULT_MODEL: &str = "sd-fast";
pub const ULTRAFAST_MODEL: &str = "sd-ultrafast";

pub const ANDROID_SESSION_CONTEXT: &str = concat!(
    "You are controlling an Android phone screen (computer.platform only describes the host bridge, ",
    "not the phone OS). Coordinates are in video-frame pixels.\n",
    "- Left click = tap, right click = long-press, drag = swipe, scroll wheel = swipe.\n",
    "- Esc = Android Back; Home = Android Home screen.\n",
    "- There is no macOS menu bar, Dock, or window close/minimize buttons.\n",
    "- Do not use OS-level shortcuts (e.g. Cmd/Ctrl+C/V/A); use symbolic hotkeys ",
    "(select_all, copy, paste, undo, redo) or type text directly with computer.text.\n",
    "- After each action, wait for the screen to change before deciding the next step.\n",
    "- Ignore the status bar, navigation bar, and any floating overlay bubble; never tap the bubble.\n",
    "- Use computer.hangup only when the user asks to end the session."
);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TargetDevice {
    #[default]
    Android,
    Ios,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionConfig {
    pub platform: String,
    pub reasoning_effort: String,
    pub model: Option<String>,
    pub target: TargetDevice,
}

pub fn is_valid_model_slug(slug: &str) -> bool {
    let bytes = slug.as_bytes();
    if bytes.is_empty() || bytes.len() > 64 {
        return false;
    }
    let first = bytes[0];
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return false;
    }
    bytes[1..]
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_' || *b == b'-')
}

#[derive(Debug, Clone, Deserialize)]
pub struct HandshakeResponse {
    pub session: HandshakeSession,
    pub transport: HandshakeTransport,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HandshakeSession {
    pub id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HandshakeTransport {
    pub sdp: String,
}

#[derive(Debug, Error)]
pub enum SkydiveError {
    #[error("Skydive denied session creation (HTTP 403). The response does not confirm a subscription problem.")]
    Forbidden(String),
    #[error(
        "Skydive authentication failed (HTTP 401). Run `skyphone login` to refresh your session."
    )]
    Unauthorized,
    #[error("Skydive handshake failed with HTTP {status}: {body}")]
    Http { status: u16, body: String },
    #[error("Skydive handshake transport error: {0}")]
    Transport(#[from] anyhow::Error),
}

pub fn build_handshake_body(offer_sdp: &str, platform: &str, reasoning_effort: &str) -> Value {
    build_handshake_body_with_config(
        offer_sdp,
        &SessionConfig {
            platform: platform.to_owned(),
            reasoning_effort: reasoning_effort.to_owned(),
            model: None,
            target: TargetDevice::Android,
        },
    )
}

pub fn build_handshake_body_with_config(offer_sdp: &str, config: &SessionConfig) -> Value {
    let platform = if config.platform == "windows" {
        "windows"
    } else {
        "macos"
    };
    let mut session = json!({
        "type": "skydive",
        "computer": {
            "platform": platform,
            "reasoning_effort": config.reasoning_effort,
            "command_extensions": ["hangup"],
            "drawing": {"supported": []},
            "previews": [],
            "timing": {
                "sleep_mode": "relative",
                "client_monotonic": true,
                "client_action_freshness": true
            },
            "keyboard": {
                "keys": [],
                "symbolic_hotkeys": []
            }
        }
    });
    if config.target == TargetDevice::Android {
        session["context"] = json!(ANDROID_SESSION_CONTEXT);
    }
    if let Some(model) = config
        .model
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        session["model"] = json!(model);
    }
    json!({
        "session": session,
        "transport": {
            "type": "webrtc",
            "sdp": offer_sdp
        }
    })
}

pub async fn create_session(
    client: &reqwest::Client,
    sd_url: &str,
    creds: &AuthCredentials,
    offer_sdp: &str,
    platform: &str,
    reasoning_effort: &str,
) -> Result<HandshakeResponse, SkydiveError> {
    create_session_with_config(
        client,
        sd_url,
        creds,
        offer_sdp,
        &SessionConfig {
            platform: platform.to_owned(),
            reasoning_effort: reasoning_effort.to_owned(),
            model: None,
            target: TargetDevice::Android,
        },
    )
    .await
}

pub async fn create_session_with_config(
    client: &reqwest::Client,
    sd_url: &str,
    creds: &AuthCredentials,
    offer_sdp: &str,
    config: &SessionConfig,
) -> Result<HandshakeResponse, SkydiveError> {
    create_session_for_screen(client, sd_url, creds, offer_sdp, config, false).await
}

pub(super) async fn create_session_for_screen(
    client: &reqwest::Client,
    sd_url: &str,
    creds: &AuthCredentials,
    offer_sdp: &str,
    config: &SessionConfig,
    show_marks: bool,
) -> Result<HandshakeResponse, SkydiveError> {
    let mut body = build_handshake_body_with_config(offer_sdp, config);
    if show_marks {
        super::marks::configure(&mut body["session"]);
    }
    let resp = client
        .post(sd_url)
        .header("Authorization", format!("Bearer {}", creds.access_token))
        .header("ChatGPT-Account-ID", &creds.account_id)
        .header("User-Agent", SKYDIVE_USER_AGENT)
        .header("X-Skydive-Preview", "1")
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| SkydiveError::Transport(anyhow::anyhow!(e)))?;

    let status = resp.status();
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| SkydiveError::Transport(anyhow::anyhow!(e)))?;
    if status.as_u16() == 403 {
        let text = String::from_utf8_lossy(&bytes);
        let brief = if text.trim().is_empty() {
            "forbidden".to_owned()
        } else {
            text.chars().take(300).collect()
        };
        return Err(SkydiveError::Forbidden(brief));
    }
    if status.as_u16() == 401 {
        return Err(SkydiveError::Unauthorized);
    }
    if status.as_u16() != 201 {
        return Err(SkydiveError::Http {
            status: status.as_u16(),
            body: String::from_utf8_lossy(&bytes).chars().take(500).collect(),
        });
    }
    serde_json::from_slice::<HandshakeResponse>(&bytes)
        .map_err(|e| SkydiveError::Transport(anyhow::anyhow!("invalid 201 handshake JSON: {e}")))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn handshake_body_matches_verified_protocol() {
        let body = build_handshake_body("v=0\r\n", "macos", "low");
        assert_eq!(
            body,
            json!({
                "session": {
                    "type": "skydive",
                    "context": ANDROID_SESSION_CONTEXT,
                    "computer": {
                        "platform": "macos",
                        "reasoning_effort": "low",
                        "command_extensions": ["hangup"],
                        "drawing": {"supported": []},
                        "previews": [],
                        "timing": {
                            "sleep_mode": "relative",
                            "client_monotonic": true,
                            "client_action_freshness": true
                        },
                        "keyboard": {"keys": [], "symbolic_hotkeys": []}
                    }
                },
                "transport": {"type": "webrtc", "sdp": "v=0\r\n"}
            })
        );
        assert!(body["session"]["computer"]["timing"]["client_action_freshness"].is_boolean());
        assert_eq!(
            body["session"]["computer"]["drawing"]["supported"],
            json!([])
        );
        let ctx = body["session"]["context"].as_str().unwrap();
        for needle in [
            "Android phone screen",
            "Left click = tap",
            "right click = long-press",
            "Esc = Android Back",
            "Home = Android Home",
            "no macOS menu bar",
            "symbolic hotkeys",
            "wait for the screen to change",
            "status bar, navigation bar",
            "floating overlay bubble",
            "video-frame pixels",
        ] {
            assert!(ctx.contains(needle), "context missing {needle:?}: {ctx}");
        }

        let win = build_handshake_body("v=0\r\n", "windows", "medium");
        assert_eq!(win["session"]["computer"]["platform"], "windows");
        let android_coerced = build_handshake_body("v=0\r\n", "android", "low");
        assert_eq!(android_coerced["session"]["computer"]["platform"], "macos");
    }

    #[test]
    fn ios_target_omits_android_session_context() {
        let body = build_handshake_body_with_config(
            "v=0\r\n",
            &SessionConfig {
                platform: "macos".to_owned(),
                reasoning_effort: "low".to_owned(),
                model: Some(DEFAULT_MODEL.to_owned()),
                target: TargetDevice::Ios,
            },
        );
        assert!(body["session"].get("context").is_none());
        assert_eq!(
            body["session"]["computer"]["timing"],
            json!({
                "sleep_mode": "relative",
                "client_monotonic": true,
                "client_action_freshness": true
            })
        );
        assert_eq!(
            body["session"]["computer"]["command_extensions"],
            json!(["hangup"])
        );
    }

    #[test]
    fn forbidden_does_not_infer_plan_or_echo_the_response() {
        let err = SkydiveError::Forbidden("forbidden".to_owned()).to_string();
        assert!(err.contains("403"));
        assert!(!err.contains("forbidden"));
        assert!(!err.contains("Plus"));
    }

    #[test]
    fn session_config_serializes_optional_model() {
        let without_model = build_handshake_body_with_config(
            "v=0\r\n",
            &SessionConfig {
                platform: "macos".to_owned(),
                reasoning_effort: "low".to_owned(),
                model: None,
                target: TargetDevice::Android,
            },
        );
        assert!(without_model["session"].get("model").is_none());

        let blank = build_handshake_body_with_config(
            "v=0\r\n",
            &SessionConfig {
                platform: "macos".to_owned(),
                reasoning_effort: "low".to_owned(),
                model: Some("  ".to_owned()),
                target: TargetDevice::Android,
            },
        );
        assert!(blank["session"].get("model").is_none());

        for slug in [
            DEFAULT_MODEL,
            ULTRAFAST_MODEL,
            "sd-custom_v2",
            "custom-model-v1",
        ] {
            let body = build_handshake_body_with_config(
                "v=0\r\n",
                &SessionConfig {
                    platform: "macos".to_owned(),
                    reasoning_effort: "low".to_owned(),
                    model: Some(format!("  {slug}  ")),
                    target: TargetDevice::Android,
                },
            );
            assert_eq!(body["session"]["model"], json!(slug));
            assert_eq!(body["session"]["type"], "skydive");
        }
    }

    #[test]
    fn model_slug_validation_matches_official_grammar() {
        for ok in [
            "sd-fast",
            "sd-ultrafast",
            "a",
            "0",
            "sd_custom-1",
            &"a".repeat(64),
        ] {
            assert!(is_valid_model_slug(ok), "expected valid slug: {ok:?}");
        }
        for bad in [
            "",
            "-sd-fast",
            "_sd",
            "SD-FAST",
            "sd.fast",
            "sd fast",
            "sd/fast",
            &"a".repeat(65),
        ] {
            assert!(!is_valid_model_slug(bad), "expected invalid slug: {bad:?}");
        }
    }
}
