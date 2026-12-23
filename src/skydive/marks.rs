// Android overlay is separate from Android input. Only whitelisted vector primitives
// and answer labels reach the app. Neither command text nor session tokens are logged.
use crate::{adb::Adb, geometry::GeometrySnapshot};
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    time::{sleep, timeout},
};
use uuid::Uuid;

const PACKAGES: [&str; 2] = ["com.skyphone.overlay", "com.skyphone.overlay.debug"];
const SERVICE: &str = "com.skyphone.overlay.marks.DesktopMarksService";
fn start_command(package: &str, channel: &str) -> String {
    format!(
        "am start-foreground-service --user current -n {package}/{SERVICE} --es channel {channel}"
    )
}
pub(super) fn supported(kind: &str) -> bool {
    matches!(
        kind,
        "computer.label"
            | "computer.box"
            | "computer.rect"
            | "computer.fill"
            | "computer.platter"
            | "computer.line"
            | "computer.circle"
            | "computer.arc"
            | "computer.polyline"
            | "computer.annotations.clear"
            | "computer.clear"
    )
}

pub(super) fn configure(session: &mut Value) {
    session["computer"]["drawing"] = json!({"supported":["label","box","rect","fill","platter","line","circle","arc","polyline","clear","annotations.clear"]});
    session["computer"]["previews"] = json!(["label_text"]);
    let context = session["context"].as_str().unwrap_or("");
    let guidance = concat!(
      "Use pixel coordinates in the incoming Android video frame. ",
      "For questions, explanations and task results, answer visibly in the user's language with computer.label on this screen. ",
      "Use short labels and keep them readable on a narrow phone. Do not type answers into other apps. ",
      "For pointing or guidance, circle or box the target, optionally add a translucent highlight and put a short label nearby. ",
      "When asked only to explain, mark or highlight, do not tap. Clear obsolete drawings when the user asks or the view changes. ",
      "Use computer.text only to input text explicitly requested in an app. Labels and annotations are temporary."
    );
    session["context"] = json!(format!("{context}\n{guidance}"));
}

struct Forward {
    adb: Adb,
    serial: String,
    port: u16,
}
impl Drop for Forward {
    fn drop(&mut self) {
        // Drop also runs when an in-flight board startup is cancelled. Use a
        // bounded blocking worker so runtime shutdown waits for the port removal.
        let mut cmd = self.adb.std_command();
        cmd.args([
            "-s",
            &self.serial,
            "forward",
            "--remove",
            &format!("tcp:{}", self.port),
        ])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
        tokio::task::spawn_blocking(move || {
            let Ok(mut child) = cmd.spawn() else { return };
            let deadline = Instant::now() + Duration::from_secs(1);
            while Instant::now() < deadline {
                if matches!(child.try_wait(), Ok(Some(_))) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            let _ = child.kill();
            let _ = child.wait();
        });
    }
}
struct Link {
    stream: TcpStream,
    _forward: Forward,
}
impl Link {
    async fn ask(stream: &mut TcpStream, line: &str) -> Result<String> {
        ensure!(line.len() <= 65536, "overlay packet too large");
        timeout(Duration::from_millis(1800), async {
            let mut reply = Vec::new();
            stream.write_all(format!("{line}\n").as_bytes()).await?;
            loop {
                let b = stream.read_u8().await?;
                if b == b'\n' {
                    break;
                }
                ensure!(reply.len() < 100, "invalid overlay response");
                reply.push(b);
            }
            Ok(String::from_utf8(reply)?)
        })
        .await
        .context("overlay response timed out")?
    }
    async fn open(adb: &Adb, serial: &str, package: &str) -> Result<Self> {
        let channel = Uuid::new_v4().simple().to_string();
        let port = adb
            .output(&[
                "-s",
                serial,
                "forward",
                "tcp:0",
                &format!("localabstract:marks_{channel}"),
            ])
            .await?
            .trim()
            .parse()?;
        let forward = Forward {
            adb: adb.clone(),
            serial: serial.into(),
            port,
        };
        let status = adb.shell(serial, &start_command(package, &channel)).await?;
        ensure!(
            !status.contains("Error:") && !status.contains("Permission Denial"),
            "Android annotation service could not be started"
        );
        for _ in 0..35 {
            sleep(Duration::from_millis(110)).await;
            if let Ok(mut stream) = TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port)).await
            {
                stream.set_nodelay(true)?;
                if let Ok(r) = Self::ask(&mut stream, &channel).await {
                    if r == "DISABLED" {
                        bail!("enable Display over other apps in Skyphone > Settings > Screen annotations");
                    }
                    if r.starts_with("READY ") {
                        eprintln!("[marks] Android overlay {r}");
                        return Ok(Self {
                            stream,
                            _forward: forward,
                        });
                    }
                }
            }
        }
        bail!("Android annotation service did not respond")
    }
}
#[derive(Default)]
struct Preview {
    pending: HashMap<String, Value>,
}
impl Preview {
    fn step(&mut self, item: &Value) -> Option<Value> {
        let id = item["command_id"].as_str()?;
        let key = format!("draft:{id}");
        match item["op"].as_str()? {
            "begin" if item["command_type"] == "computer.label" => {
                if self.pending.len() >= 16 {
                    self.pending.clear();
                }
                let mut cmd = item["preview"].clone();
                if !cmd.is_object() {
                    cmd = json!({});
                }
                cmd["type"] = json!("computer.label");
                self.pending.insert(id.into(), cmd);
                None
            }
            "delta" if item["field"] == "text" || item["field"].is_null() => {
                let cmd = self.pending.get_mut(id)?;
                let s = cmd["text"].as_str().unwrap_or("");
                let append = item["append"].as_str()?;
                if s.len() + append.len() > 8192 {
                    return None;
                }
                cmd["text"] = json!(format!("{s}{append}"));
                Some(json!({"id":key,"cmd":cmd}))
            }
            "cancelled" | "cancel" => self.pending.remove(id).map(|_| json!({"remove":key})),
            _ => None,
        }
    }
}
// Sample on demand, off the WebRTC receive path. Coalesce draft updates
// so an entire stream of text can enqueue at most one pending probe.
struct Visibility {
    hidden: Arc<AtomicBool>,
    refresh: tokio::sync::mpsc::Sender<()>,
}

impl Visibility {
    fn start(adb: Adb, serial: String) -> Self {
        let (refresh, mut requests) = tokio::sync::mpsc::channel(1);
        let hidden = Arc::new(AtomicBool::new(false));
        let cached = Arc::clone(&hidden);
        tokio::spawn(async move {
            // Stop at the next window so protected state cannot leak across apps.
            const QUERY: &str = concat!(
                "dumpsys window windows | sed -n '",
                "/Window #[0-9][0-9]* Window{.*Skyphone Marks}/,/Window #[0-9][0-9]* Window{/",
                "{ /mForceHideNonSystemOverlayWindow=/p; }'"
            );
            while requests.recv().await.is_some() {
                if let Ok(Ok(line)) =
                    timeout(Duration::from_millis(350), adb.shell(&serial, QUERY)).await
                {
                    cached.store(
                        line.contains("mForceHideNonSystemOverlayWindow=true"),
                        Ordering::Relaxed,
                    );
                }
                sleep(Duration::from_millis(450)).await;
            }
        });
        let _ = refresh.try_send(());
        Self { hidden, refresh }
    }

    fn suppressed(&self) -> bool {
        let _ = self.refresh.try_send(());
        self.hidden.load(Ordering::Relaxed)
    }
}

pub struct Board {
    adb: Adb,
    serial: String,
    link: Option<Link>,
    package: &'static str,
    preview: Preview,
    visibility: Visibility,
}
impl Board {
    pub async fn start(adb: &Adb, serial: &str) -> Result<Option<Self>> {
        // Installed stable builds without the drawing service stay on the existing control path.
        let mut target = None;
        for package in PACKAGES {
            let query = format!(
                "cmd package query-services --components --user current -n {package}/{SERVICE}"
            );
            let services = adb.shell(serial, &query).await.unwrap_or_default();
            if services.lines().any(|line| {
                let line = line.trim();
                line == format!("{package}/{SERVICE}")
                    || (package == PACKAGES[0]
                        && line == format!("{package}/.marks.DesktopMarksService"))
            }) {
                target = Some(package);
                break;
            }
        }
        let Some(package) = target else {
            return Ok(None);
        };
        let link = match Link::open(adb, serial, package).await {
            Ok(link) => Some(link),
            Err(error) => {
                eprintln!("[marks] {error}. Continuing without screen annotations.");
                return Ok(None);
            }
        };
        Ok(Some(Self {
            package,
            adb: adb.clone(),
            serial: serial.into(),
            link,
            preview: Preview::default(),
            visibility: Visibility::start(adb.clone(), serial.into()),
        }))
    }
    async fn exchange(&mut self, msg: &str, expected: &str) -> Result<()> {
        if self.link.is_none() {
            self.link = Some(Link::open(&self.adb, &self.serial, self.package).await?);
        }
        let link = self.link.as_mut().unwrap();
        match Link::ask(&mut link.stream, msg).await {
            Ok(reply) if reply == expected => Ok(()),
            Ok(_) => bail!("overlay declined an invalid mark"),
            Err(e) => {
                self.link.take();
                Err(e)
            }
        }
    }
    pub async fn ping(&mut self) {
        if self.link.is_some() && self.exchange("ping", "pong").await.is_err() {
            eprintln!("[marks] overlay disconnected; will reconnect on next drawing");
        }
    }
    async fn send(&mut self, mut msg: Value, g: GeometrySnapshot) -> Result<()> {
        msg["w"] = json!(g.wire_w);
        msg["h"] = json!(g.wire_h);
        self.exchange(&msg.to_string(), "OK").await
    }
    pub async fn preview(&mut self, v: &Value, g: GeometrySnapshot) {
        if v["type"] != "computer.commands" {
            return;
        }
        if let Some(updates) = v["updates"].as_array() {
            for item in updates {
                if let Some(msg) = self.preview.step(item) {
                    if !self.visibility.suppressed() {
                        let _ = self.send(msg, g).await;
                    }
                }
            }
        }
    }
    pub async fn draw(&mut self, cmd: &Value, id: &str, g: GeometrySnapshot) -> Result<(), String> {
        let kind = cmd["type"].as_str().unwrap_or("");
        let key = cmd["drawing_id"]
            .as_str()
            .filter(|v| !v.is_empty())
            .unwrap_or(id);
        let mut msg = json!({"cmd":cmd,"id":key});
        let live = self.preview.pending.remove(id).is_some();
        if live {
            msg["remove"] = json!(format!("draft:{id}"));
        }
        if kind.ends_with(".clear") {
            self.preview.pending.clear();
        }
        if !kind.ends_with(".clear") && self.visibility.suppressed() {
            let _ = self
                .send(
                    json!({"id":"clear","cmd":{"type":"computer.annotations.clear"}}),
                    g,
                )
                .await;
            eprintln!("[marks] Android has hidden overlays on this screen; suppressed {kind}");
            return Err("execution_failed".into());
        }
        self.send(msg, g).await.map_err(|e| {
            eprintln!("[marks] {kind} failed: {e}");
            "execution_failed".to_owned()
        })?;
        eprintln!(
            "[marks] {kind} delivered at {}x{} streaming={live}",
            g.wire_w, g.wire_h
        );
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn answer_stream_is_separate_from_input() {
        let mut pv = Preview::default();
        for item in [
            json!({"op":"begin","command_id":"keyboard","command_type":"computer.text"}),
            json!({"op":"delta","command_id":"keyboard","append":"x"}),
        ] {
            assert!(pv.step(&item).is_none());
        }
        let _ = pv.step(&json!({"op":"begin","command_id":"a","command_type":"computer.label","preview":{"at":[10,20]}}));
        for (word, expected) in [("测", "测"), ("试", "测试")] {
            let item = json!({"op":"delta","field":"text","command_id":"a","append":word});
            let m = pv.step(&item).unwrap();
            assert_eq!(m["cmd"]["text"], expected);
            assert_eq!(m["cmd"]["at"], json!([10, 20]));
        }
        assert_eq!(
            pv.step(&json!({"op":"cancelled","command_id":"a"}))
                .unwrap()["remove"],
            "draft:a"
        );
        assert!(pv.pending.is_empty());
    }
    #[test]
    fn mixed_batches_preserve_identity_and_never_turn_labels_into_input() {
        use super::super::events::{ComputerCommand, ServerEvent};
        let e = ServerEvent::from_value(json!({"type":"computer.commands","updates":[
            {"op":"begin","command_type":"computer.label","command_id":"a"},
            {"op":"delta","command_id":"a","field":"text","append":"答"},
            {"op":"ready","command_id":"a","drawing_id":"d1","command":{"type":"computer.label","text":"答案","at":[10,20]}},
            {"op":"ready","command_id":"b","command":{"type":"computer.circle","center":[42,100],"radius":14}},
            {"op":"ready","command_id":"c","command":{"type":"computer.annotations.clear","drawing_id":"d1"}},
            {"op":"ready","command_id":"d","command":{"type":"computer.text","text":"app input"}}
        ]}));
        let ServerEvent::ComputerCommands { updates, .. } = e else {
            panic!()
        };
        assert_eq!(updates.len(), 4);
        let ComputerCommand::Drawing { payload } = &updates[0].command else {
            panic!()
        };
        assert_eq!(payload["drawing_id"], "d1");
        assert_eq!(payload["text"], "答案");
        assert!(matches!(
            updates[1].command,
            ComputerCommand::Drawing { .. }
        ));
        assert!(matches!(
            updates[2].command,
            ComputerCommand::Drawing { .. }
        ));
        assert!(matches!(updates[3].command, ComputerCommand::Text { .. }));
    }
    #[test]
    fn integrated_bridge_launches_the_screen_annotation_service() {
        let cmd = start_command(PACKAGES[0], "0123456789abcdef0123456789abcdef");
        assert!(cmd.contains("com.skyphone.overlay/com.skyphone.overlay.marks.DesktopMarksService"));
        assert!(cmd.starts_with("am start-foreground-service --user current "));
        assert!(cmd.ends_with("--es channel 0123456789abcdef0123456789abcdef"));
    }
    #[test]
    fn unsupported_ink_is_rejected_instead_of_acknowledged() {
        use super::super::events::ComputerCommand;
        for kind in [
            "computer.ink",
            "computer.annotations.stroke",
            "computer.drawing.stroke",
        ] {
            let command = ComputerCommand::from_value(json!({"type":kind})).unwrap();
            assert!(
                matches!(command, ComputerCommand::Invalid { reason, .. } if reason == "unsupported_drawing")
            );
        }
    }
    #[test]
    fn vector_configuration() {
        let mut s = json!({"computer":{"platform":"macos"}, "context": super::super::handshake::ANDROID_SESSION_CONTEXT});
        configure(&mut s);
        assert!(s["context"]
            .as_str()
            .unwrap()
            .starts_with(super::super::handshake::ANDROID_SESSION_CONTEXT));
        assert!(s["context"].as_str().unwrap().contains("computer.label"));
        assert!(s["computer"]["drawing"]["supported"]
            .as_array()
            .unwrap()
            .contains(&json!("annotations.clear")));
        assert_eq!(s["computer"]["previews"][0], "label_text");
        for k in s["computer"]["drawing"]["supported"].as_array().unwrap() {
            assert!(supported(&format!("computer.{}", k.as_str().unwrap())));
        }
        assert!(!supported("computer.text"));
    }
}
