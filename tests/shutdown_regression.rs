#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use axum::routing::post;
use axum::Router;
use serde_json::{json, Value};

const MULTI_DEVICE_ADB: &str = r#"#!/usr/bin/env python3
import fcntl, json, os, sys, time

state_dir = os.environ["FAKE_ADB_STATE_DIR"]
args = sys.argv[1:]
serial = None
if len(args) >= 2 and args[0] == "-s":
    serial = args[1]
    args = args[2:]

def log(line):
    with open(os.path.join(state_dir, "events.log"), "a") as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        f.write(line + "\n")

def forwards_file():
    return os.path.join(state_dir, "forwards.json")

def read_forwards():
    if os.path.exists(forwards_file()):
        with open(forwards_file()) as f:
            return json.load(f)
    return []

def write_forwards(items):
    with open(forwards_file(), "w") as f:
        json.dump(items, f)

if args == ["start-server"]:
    pass
elif args[:2] == ["devices", "-l"]:
    print("List of devices attached")
    print("emulator-busy\tdevice usb:1 product:sdk model:BusyEmu device:emu")
    print("emu-target\tdevice usb:2 product:sdk model:TargetEmu device:emu")
elif args and args[0] == "shell" and "__BRAND__" in args[1]:
    print("__BRAND__\nGoogle\n__MODEL__\nEmu\n__ANDROID__\n16\n__SIZE__\nPhysical size: 1080x2400\n__DENSITY__\nPhysical density: 420")
elif args and args[0] == "shell" and "getprop ro.product.brand" in args[1]:
    print("Google")
elif args and args[0] == "shell" and "__POWER__" in args[1]:
    print("__POWER__\nmWakefulness=Awake\nDisplay Power: state=ON\n__LOCK__\nisKeyguardShowing=false")
elif args and args[0] == "shell" and "__STAYAWAKE__" in args[1]:
    print("__STAYAWAKE__\n0\n__TIMEOUT__\n60000")
elif args and args[0] == "shell" and "__SF__" in args[1]:
    print("__SF__\nDisplay 1 (HWC display 0): port=131\n__DISPLAY__\n    mBaseDisplayInfo=DisplayInfo{\"screen\", displayId 0, displayGroupId 0, real 1080 x 2400, state ON, app 1080 x 2400, density 420 (515.154 x 509.286) dpi, uniqueId \"local:1\"}")
elif args and args[0] == "shell" and "__K0__" in args[1]:
    print("__K0__\nGoogle\n__K1__\nEmu\n__K2__\n\n__K3__\n\n__K4__\n16.0\n__K5__\n\n__K6__\n\n__K7__\n\n__K8__")
elif args and args[0] == "get-state":
    print("device")
elif args and args[0] == "shell" and "dumpsys display" in args[1]:
    print('mBaseDisplayInfo=DisplayInfo{"screen", displayId 0}')
elif args and args[0] == "shell" and "wc -c" in args[1]:
    print("734514")
elif args and args[0] == "push":
    log(f"{serial} push")
elif args and args[0] == "shell" and "query-services" in args[1] and os.path.exists(os.path.join(state_dir, "test_marks")):
    print("com.skyphone.overlay/.marks.DesktopMarksService")
elif args and args[0] == "shell" and "start-foreground-service" in args[1] and "DesktopMarksService" in args[1]:
    log("marks service starting")
    time.sleep(30)
elif args[:2] == ["forward", "tcp:0"] and args[2].startswith("localabstract:marks_"):
    log("marks forward")
    print("64442")
elif args[:3] == ["forward", "--remove", "tcp:64442"]:
    log(f"{serial} remove marks")
elif args and args[0] == "forward" and args[1].startswith("tcp:"):
    with open(os.path.join(state_dir, "listener_port")) as f:
        port = f.read().strip()
    items = read_forwards()
    items.append([serial, f"tcp:{port}", args[2]])
    write_forwards(items)
    log(f"{serial} forward {port} {args[2]}")
    print(port)
elif args[:2] == ["forward", "--list"]:
    for s, local, remote in read_forwards():
        print(f"{s} {local} {remote}")
elif args[:2] == ["forward", "--remove"]:
    log(f"{serial} remove {args[2]}")
    items = [it for it in read_forwards() if not (it[0] == serial and it[1] == args[2])]
    write_forwards(items)
elif args and args[0] == "shell" and "pidof app_process" in args[1]:
    log(f"{serial} kill_remote")
elif args and args[0] == "shell" and "scid=" in args[1] and "app_process" in args[1]:
    log(f"{serial} start")
    time.sleep(30)
"#;

struct Harness {
    _tmp: tempfile::TempDir,
    home: PathBuf,
    run_dir: PathBuf,
    state_dir: PathBuf,
    auth_file: PathBuf,
    adb: PathBuf,
    base_url: String,
    forbidden_hits: Arc<AtomicUsize>,
    slow_hits: Arc<AtomicUsize>,
}

impl Harness {
    fn new() -> Option<Self> {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let run_dir = tmp.path().join("run");
        let state_dir = tmp.path().join("state");
        std::fs::create_dir_all(home.join(".skyphone/bin")).unwrap();
        std::fs::create_dir_all(&run_dir).unwrap();
        std::fs::create_dir_all(&state_dir).unwrap();

        let mut candidates = Vec::new();
        if let Ok(p) = std::env::var("SKYPHONE_SCRCPY_SERVER") {
            candidates.push(PathBuf::from(p));
        }
        if let Ok(h) = std::env::var("HOME") {
            candidates.push(Path::new(&h).join(".skyphone/bin/scrcpy-server-v5.1"));
        }
        let mut seeded = false;
        for src in candidates {
            if let Ok(bytes) = std::fs::read(&src) {
                if skyphone::scrcpy::sha256_hex(&bytes) == skyphone::scrcpy::SCRCPY_SERVER_SHA256 {
                    std::fs::write(home.join(".skyphone/bin/scrcpy-server-v5.1"), bytes).unwrap();
                    seeded = true;
                    break;
                }
            }
        }
        if !seeded {
            eprintln!("skipping shutdown regression: no cached scrcpy-server-v5.1");
            return None;
        }

        std::fs::write(
            state_dir.join("forwards.json"),
            json!([[
                "emulator-busy",
                "tcp:64441",
                "localabstract:scrcpy_4d06bdee"
            ]])
            .to_string(),
        )
        .unwrap();
        let adb = tmp.path().join("adb");
        std::fs::write(&adb, MULTI_DEVICE_ADB).unwrap();
        std::fs::set_permissions(&adb, std::fs::Permissions::from_mode(0o755)).unwrap();

        let std_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        std_listener.set_nonblocking(true).unwrap();
        let scrcpy_port = std_listener.local_addr().unwrap().port();
        std::fs::write(state_dir.join("listener_port"), scrcpy_port.to_string()).unwrap();
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let listener = tokio::net::TcpListener::from_std(std_listener).unwrap();
            while let Ok(((mut video, _), (mut ctrl, _))) = async {
                let v = listener.accept().await?;
                let c = listener.accept().await?;
                Ok::<_, std::io::Error>((v, c))
            }
            .await
            {
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 1024];
                    while let Ok(n) = ctrl.read(&mut buf).await {
                        if n == 0 {
                            break;
                        }
                    }
                });
                tokio::spawn(async move {
                    let mut hs = vec![0u8];
                    let mut name = [0u8; 64];
                    name[..8].copy_from_slice(b"FakeShut");
                    hs.extend_from_slice(&name);
                    hs.extend_from_slice(b"h264");
                    if video.write_all(&hs).await.is_err() {
                        return;
                    }
                    let mut meta = Vec::new();
                    meta.extend_from_slice(&((1u64 << 63) | 480).to_be_bytes());
                    meta.extend_from_slice(&1056u32.to_be_bytes());
                    let _ = video.write_all(&meta).await;
                    let cfg = b"\x00\x00\x00\x01\x67\x42\x00\x1f\x00\x00\x00\x01\x68\xce\x06";
                    let mut cfg_pkt = Vec::new();
                    cfg_pkt.extend_from_slice(&(1u64 << 62).to_be_bytes());
                    cfg_pkt.extend_from_slice(&(cfg.len() as u32).to_be_bytes());
                    cfg_pkt.extend_from_slice(cfg);
                    let _ = video.write_all(&cfg_pkt).await;
                    for i in 0..1200u64 {
                        let pts = 1000 + i * 50_000;
                        let flags = if i % 10 == 0 { (1u64 << 61) | pts } else { pts };
                        let mut nal = if i % 10 == 0 {
                            vec![0, 0, 0, 1, 0x65, 0x88, 0x84, 0x21]
                        } else {
                            vec![0, 0, 0, 1, 0x41, 0x9a, 0x22]
                        };
                        nal.resize(2048, 0x55);
                        let mut pkt = Vec::new();
                        pkt.extend_from_slice(&flags.to_be_bytes());
                        pkt.extend_from_slice(&(nal.len() as u32).to_be_bytes());
                        pkt.extend_from_slice(&nal);
                        if video.write_all(&pkt).await.is_err() {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(50)).await;
                    }
                });
            }
        });

        let forbidden_hits = Arc::new(AtomicUsize::new(0));
        let slow_hits = Arc::new(AtomicUsize::new(0));
        let fh = Arc::clone(&forbidden_hits);
        let sh = Arc::clone(&slow_hits);
        let app = Router::new()
            .route(
                "/forbidden",
                post(move || {
                    let fh = Arc::clone(&fh);
                    async move {
                        fh.fetch_add(1, Ordering::SeqCst);
                        (StatusCode::FORBIDDEN, "synthetic forbidden")
                    }
                }),
            )
            .route(
                "/slow",
                post(move || {
                    let sh = Arc::clone(&sh);
                    async move {
                        sh.fetch_add(1, Ordering::SeqCst);
                        tokio::time::sleep(Duration::from_secs(30)).await;
                        (StatusCode::INTERNAL_SERVER_ERROR, "slow timeout")
                    }
                }),
            );
        let sd_listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        sd_listener.set_nonblocking(true).unwrap();
        let base_url = format!("http://{}", sd_listener.local_addr().unwrap());
        tokio::spawn(async move {
            let listener = tokio::net::TcpListener::from_std(sd_listener).unwrap();
            axum::serve(listener, app).await.unwrap();
        });

        let auth_file = tmp.path().join("auth.json");
        std::fs::write(
            &auth_file,
            json!({
                "access_token": "synthetic-token",
                "refresh_token": "synthetic-refresh",
                "account_id": "acct-synthetic",
                "expires_at": 4_102_444_800_i64,
                "plan_type": "promax"
            })
            .to_string(),
        )
        .unwrap();

        Some(Self {
            _tmp: tmp,
            home,
            run_dir,
            state_dir,
            auth_file,
            adb,
            base_url,
            forbidden_hits,
            slow_hits,
        })
    }

    fn sd_url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn apply_env(&self, cmd: &mut Command, sd_path: &str) {
        cmd.env_clear()
            .env("HOME", &self.home)
            .env("CODEX_HOME", self.home.join(".codex"))
            .env("CLAUDE_CONFIG_DIR", self.home.join(".claude"))
            .env("SKYPHONE_AUTH_FILE", &self.auth_file)
            .env("SKYPHONE_RUN_DIR", &self.run_dir)
            .env("SKYPHONE_ADB_OVERRIDE", &self.adb)
            .env("SKYPHONE_SD_URL", self.sd_url(sd_path))
            .env("FAKE_ADB_STATE_DIR", &self.state_dir)
            .env("PATH", "/usr/bin:/bin")
            .env("RUST_LOG", "skyphone=info")
            .current_dir(&self.home);
    }

    fn output(&self, args: &[&str], sd_path: &str) -> std::process::Output {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_skyphone"));
        self.apply_env(&mut cmd, sd_path);
        cmd.args(args).output().unwrap()
    }

    fn spawn_logged(
        &self,
        args: &[&str],
        sd_path: &str,
        log_path: &Path,
    ) -> (tokio::process::Child, u32) {
        let log_file = std::fs::File::create(log_path).unwrap();
        let err_file = log_file.try_clone().unwrap();
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_skyphone"));
        self.apply_env(&mut cmd, sd_path);
        cmd.args(args);
        let child = tokio::process::Command::from(cmd)
            .stdin(Stdio::null())
            .stdout(Stdio::from(log_file))
            .stderr(Stdio::from(err_file))
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let pid = child.id().unwrap();
        (child, pid)
    }

    fn forwards(&self) -> Vec<Vec<String>> {
        serde_json::from_str(
            &std::fs::read_to_string(self.state_dir.join("forwards.json")).unwrap(),
        )
        .unwrap()
    }

    fn assert_only_busy_forward_remains(&self) {
        assert_eq!(
            self.forwards(),
            vec![vec![
                "emulator-busy".to_owned(),
                "tcp:64441".to_owned(),
                "localabstract:scrcpy_4d06bdee".to_owned()
            ]]
        );
    }
}

async fn wait_until(mut cond: impl FnMut() -> bool, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if cond() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    cond()
}

fn pid_alive(pid: u32) -> bool {
    unsafe { libc::kill(pid as i32, 0) == 0 }
}

fn send_signal(pid: u32, sig: i32) {
    let rc = unsafe { libc::kill(pid as i32, sig) };
    assert_eq!(
        rc,
        0,
        "kill({pid}, {sig}) failed: {}",
        std::io::Error::last_os_error()
    );
}

struct PidGuard(Option<u32>);

impl PidGuard {
    fn new(pid: u32) -> Self {
        Self(Some(pid))
    }

    fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for PidGuard {
    fn drop(&mut self) {
        if let Some(pid) = self.0 {
            if pid_alive(pid) {
                unsafe {
                    libc::kill(pid as i32, libc::SIGKILL);
                }
            }
        }
    }
}

#[tokio::test]
async fn daemon_stop_during_handshake_retry_finishes_within_five_seconds() {
    let Some(h) = Harness::new() else { return };

    let up = h.output(
        &["up", "-s", "emu-target", "--daemon", "--text", "hold"],
        "/forbidden",
    );
    assert!(
        up.status.success(),
        "up --daemon failed: {}{}",
        String::from_utf8_lossy(&up.stdout),
        String::from_utf8_lossy(&up.stderr)
    );
    let pid_rec: Value =
        serde_json::from_str(&std::fs::read_to_string(h.run_dir.join("emu-target.pid")).unwrap())
            .unwrap();
    let pid = pid_rec["pid"].as_u64().unwrap() as u32;
    let mut guard = PidGuard::new(pid);

    // Enter exponential handshake retry backoff (after 3rd failed attempt => 2s sleep, then 4s).
    assert!(
        wait_until(
            || h.forbidden_hits.load(Ordering::SeqCst) >= 3,
            Duration::from_secs(10)
        )
        .await,
        "daemon never reached handshake retry loop"
    );

    let started = Instant::now();
    let stop = h.output(&["stop", "-s", "emu-target"], "/forbidden");
    let elapsed = started.elapsed();
    let stdout = String::from_utf8_lossy(&stop.stdout);
    let stderr = String::from_utf8_lossy(&stop.stderr);
    let log = std::fs::read_to_string(h.run_dir.join("emu-target.log")).unwrap_or_default();
    assert!(stop.status.success(), "stop failed: {stdout}{stderr}");
    assert!(
        !stderr.contains("still shutting down") && stdout.contains("Stopped background session"),
        "stop must finish cleanly within 5s (took {elapsed:?}):\nstdout={stdout}\nstderr={stderr}\ndaemon_log={log}"
    );
    assert!(elapsed < Duration::from_secs(5), "stop took {elapsed:?}");
    assert!(!pid_alive(pid), "daemon {pid} still alive after stop");
    guard.disarm();
    assert!(log.contains("received SIGTERM; shutting down"), "{log}");
    assert!(!h.run_dir.join("emu-target.pid").exists());
    h.assert_only_busy_forward_remains();

    // Repeated stop and stop --all must be safe no-ops for an already stopped device.
    let again = h.output(&["stop", "-s", "emu-target"], "/forbidden");
    assert!(
        String::from_utf8_lossy(&again.stderr).contains("no background skyphone session"),
        "unexpected repeated stop output: {}{}",
        String::from_utf8_lossy(&again.stdout),
        String::from_utf8_lossy(&again.stderr)
    );
    let stop_all = h.output(&["stop", "--all"], "/forbidden");
    assert!(stop_all.status.success());
    h.assert_only_busy_forward_remains();
}

#[tokio::test]
async fn foreground_ctrl_c_during_handshake_retry_exits_promptly() {
    let Some(h) = Harness::new() else { return };
    let log_path = h.state_dir.join("sigint-run.log");
    let (mut child, pid) = h.spawn_logged(
        &[
            "run",
            "-s",
            "emu-target",
            "--text",
            "hold",
            "--reconnect-policy",
            "always",
            "--max-retries",
            "20",
            "--max-duration",
            "60",
        ],
        "/forbidden",
        &log_path,
    );

    assert!(
        wait_until(
            || h.forbidden_hits.load(Ordering::SeqCst) >= 3,
            Duration::from_secs(10)
        )
        .await
    );
    let started = Instant::now();
    send_signal(pid, libc::SIGINT);
    let exited = wait_until(
        || {
            child
                .try_wait()
                .expect("try_wait")
                .map(|s| {
                    assert!(s.success(), "non-zero exit on Ctrl+C: {s}");
                    true
                })
                .unwrap_or(false)
        },
        Duration::from_secs(4),
    )
    .await;
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(
        exited,
        "foreground run ignored Ctrl+C during handshake retry for >4s:\n{log}"
    );
    assert!(started.elapsed() < Duration::from_secs(4));
    assert!(log.contains("received SIGINT; shutting down"), "{log}");
    h.assert_only_busy_forward_remains();
}

#[tokio::test]
async fn foreground_sigterm_during_stalled_handshake_exits_promptly() {
    let Some(h) = Harness::new() else { return };
    let log_path = h.state_dir.join("sigterm-run.log");
    let (mut child, pid) = h.spawn_logged(
        &[
            "run",
            "-s",
            "emu-target",
            "--text",
            "hold",
            "--reconnect-policy",
            "always",
            "--max-duration",
            "60",
        ],
        "/slow",
        &log_path,
    );

    assert!(
        wait_until(
            || h.slow_hits.load(Ordering::SeqCst) >= 1,
            Duration::from_secs(10)
        )
        .await
    );
    send_signal(pid, libc::SIGTERM);
    let exited = wait_until(
        || {
            child
                .try_wait()
                .expect("try_wait")
                .map(|s| {
                    assert!(s.success(), "non-zero exit on SIGTERM: {s}");
                    true
                })
                .unwrap_or(false)
        },
        Duration::from_secs(4),
    )
    .await;
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(
        exited,
        "foreground run ignored SIGTERM during stalled HTTPS handshake:\n{log}"
    );
    assert!(log.contains("received SIGTERM; shutting down"), "{log}");
    h.assert_only_busy_forward_remains();
}

#[tokio::test]
async fn ctrl_c_during_marks_start_removes_own_forward_and_scrcpy() {
    let Some(h) = Harness::new() else { return };
    std::fs::write(h.state_dir.join("test_marks"), "").unwrap();
    let log_path = h.state_dir.join("marks.log");
    let (mut child, pid) = h.spawn_logged(
        &[
            "run",
            "-s",
            "emu-target",
            "--text",
            "hold",
            "--max-duration",
            "60",
        ],
        "/slow",
        &log_path,
    );
    let mut guard = PidGuard::new(pid);
    let events = || std::fs::read_to_string(h.state_dir.join("events.log")).unwrap_or_default();
    assert!(
        wait_until(
            || events().contains("marks service starting"),
            Duration::from_secs(12)
        )
        .await,
        "{}",
        events()
    );
    send_signal(pid, libc::SIGINT);
    assert!(
        wait_until(
            || child.try_wait().unwrap().is_some_and(|s| s.success()),
            Duration::from_secs(4)
        )
        .await,
        "{}",
        events()
    );
    guard.disarm();
    assert_eq!(events().matches("emu-target remove marks").count(), 1);
    h.assert_only_busy_forward_remains();
}
