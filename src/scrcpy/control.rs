use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWriteExt};
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};
use tokio::sync::{mpsc, oneshot, Mutex, Notify};

use crate::geometry::GeometryTracker;
use crate::skydive::events::{ComputerCommand, Coord};

pub const TYPE_INJECT_KEYCODE: u8 = 0;
pub const TYPE_INJECT_TEXT: u8 = 1;
pub const TYPE_INJECT_TOUCH_EVENT: u8 = 2;
pub const TYPE_GET_CLIPBOARD: u8 = 8;
pub const TYPE_SET_CLIPBOARD: u8 = 9;
pub const TYPE_SET_DISPLAY_POWER: u8 = 10;
pub const TYPE_RESET_VIDEO: u8 = 17;

pub const DEVICE_MSG_CLIPBOARD: u8 = 0;
pub const DEVICE_MSG_ACK_CLIPBOARD: u8 = 1;
pub const DEVICE_MSG_UHID_OUTPUT: u8 = 2;
pub const MAX_CLIPBOARD_BYTES: usize = 262_139;

pub const ACTION_DOWN: u8 = 0;
pub const ACTION_UP: u8 = 1;
pub const ACTION_MOVE: u8 = 2;
pub const POINTER_ID_GENERIC_FINGER: i64 = -2;
pub const INJECT_TEXT_MAX_BYTES: usize = 300;
pub const KEYCODE_PASTE: u32 = 279;
pub const KEYCODE_WAKEUP: u32 = 224;
pub const KEYCODE_SLEEP: u32 = 223;
pub const KEYCODE_A: u32 = 29;
pub const KEYCODE_C: u32 = 31;
pub const KEYCODE_V: u32 = 50;
pub const KEYCODE_X: u32 = 52;
pub const KEYCODE_Z: u32 = 54;
pub const KEYCODE_ENTER: u32 = 66;
pub const KEYCODE_DEL: u32 = 67;
pub const KEYCODE_TAB: u32 = 61;
pub const KEYCODE_SPACE: u32 = 62;
pub const KEYCODE_DPAD_UP: u32 = 19;
pub const KEYCODE_DPAD_DOWN: u32 = 20;
pub const KEYCODE_DPAD_LEFT: u32 = 21;
pub const KEYCODE_DPAD_RIGHT: u32 = 22;
pub const KEYCODE_FORWARD_DEL: u32 = 112;
pub const KEYCODE_MOVE_HOME: u32 = 122;
pub const KEYCODE_MOVE_END: u32 = 123;
pub const META_SHIFT_ON: u32 = 0x1;
pub const META_ALT_ON: u32 = 0x2;
pub const META_CTRL_ON: u32 = 0x1000;
pub const MODIFIER_HOLD_TIMEOUT: Duration = Duration::from_secs(10);
pub const CLIPBOARD_ACK_TIMEOUT: Duration = Duration::from_millis(200);
pub const CLIPBOARD_RESTORE_DELAY: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, Default)]
pub struct PasteTimings {
    pub get_clipboard_ms: f64,
    pub get_clipboard_ok: bool,
    pub set_clipboard_ms: f64,
    pub set_clipboard_ack: bool,
    pub paste_ms: f64,
    pub total_ms: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchAction {
    Down,
    Up,
    Move,
}

impl TouchAction {
    fn code(self) -> u8 {
        match self {
            Self::Down => ACTION_DOWN,
            Self::Up => ACTION_UP,
            Self::Move => ACTION_MOVE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Down,
    Up,
}

pub fn encode_touch(action: TouchAction, x: u32, y: u32, screen_w: u32, screen_h: u32) -> [u8; 32] {
    encode_touch_with_pointer(action, POINTER_ID_GENERIC_FINGER, x, y, screen_w, screen_h)
}

pub fn encode_touch_with_pointer(
    action: TouchAction,
    pointer_id: i64,
    x: u32,
    y: u32,
    screen_w: u32,
    screen_h: u32,
) -> [u8; 32] {
    let w = screen_w.clamp(1, u16::MAX as u32);
    let h = screen_h.clamp(1, u16::MAX as u32);
    let cx = x.min(w - 1);
    let cy = y.min(h - 1);
    let pressure: u16 = if action == TouchAction::Up { 0 } else { 0xFFFF };
    let mut pkt = [0u8; 32];
    pkt[0] = TYPE_INJECT_TOUCH_EVENT;
    pkt[1] = action.code();
    pkt[2..10].copy_from_slice(&pointer_id.to_be_bytes());
    pkt[10..14].copy_from_slice(&cx.to_be_bytes());
    pkt[14..18].copy_from_slice(&cy.to_be_bytes());
    pkt[18..20].copy_from_slice(&(w as u16).to_be_bytes());
    pkt[20..22].copy_from_slice(&(h as u16).to_be_bytes());
    pkt[22..24].copy_from_slice(&pressure.to_be_bytes());
    pkt
}

pub fn encode_key(action: KeyAction, keycode: u32) -> [u8; 14] {
    encode_key_with_meta(action, keycode, 0)
}

pub fn encode_key_with_meta(action: KeyAction, keycode: u32, meta_state: u32) -> [u8; 14] {
    let mut pkt = [0u8; 14];
    pkt[0] = TYPE_INJECT_KEYCODE;
    pkt[1] = match action {
        KeyAction::Down => ACTION_DOWN,
        KeyAction::Up => ACTION_UP,
    };
    pkt[2..6].copy_from_slice(&keycode.to_be_bytes());
    pkt[10..14].copy_from_slice(&meta_state.to_be_bytes());
    pkt
}

pub fn encode_text(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut pkt = Vec::with_capacity(5 + bytes.len());
    pkt.push(TYPE_INJECT_TEXT);
    pkt.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    pkt.extend_from_slice(bytes);
    pkt
}

/// scrcpy v5.1 TYPE_SET_CLIPBOARD: type(u8), sequence(i64), paste(u8), len(u32 BE), utf8.
pub fn encode_set_clipboard(text: &str, paste: bool) -> Vec<u8> {
    encode_set_clipboard_seq(0, text, paste)
}

pub fn encode_set_clipboard_seq(sequence: i64, text: &str, paste: bool) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut pkt = Vec::with_capacity(14 + bytes.len());
    pkt.push(TYPE_SET_CLIPBOARD);
    pkt.extend_from_slice(&sequence.to_be_bytes());
    pkt.push(u8::from(paste));
    pkt.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
    pkt.extend_from_slice(bytes);
    pkt
}

/// TYPE_GET_CLIPBOARD: type(u8), copy_key(u8: 0=none, 1=copy, 2=cut).
pub fn encode_get_clipboard(copy_key: u8) -> [u8; 2] {
    [TYPE_GET_CLIPBOARD, copy_key]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceMessage {
    Clipboard { sequence: i64, text: String },
    AckClipboard { sequence: i64 },
}

pub async fn read_device_message<R: AsyncRead + Unpin>(
    reader: &mut R,
) -> Result<Option<DeviceMessage>> {
    loop {
        let mut ty = [0u8; 1];
        match reader.read_exact(&mut ty).await {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(e) => return Err(e.into()),
        }
        match ty[0] {
            DEVICE_MSG_CLIPBOARD => {
                let sequence = reader.read_i64().await?;
                let len = reader.read_u32().await? as usize;
                if len > MAX_CLIPBOARD_BYTES {
                    bail!("device clipboard message too large: {len}");
                }
                let mut buf = vec![0u8; len];
                reader.read_exact(&mut buf).await?;
                return Ok(Some(DeviceMessage::Clipboard {
                    sequence,
                    text: String::from_utf8_lossy(&buf).into_owned(),
                }));
            }
            DEVICE_MSG_ACK_CLIPBOARD => {
                let sequence = reader.read_i64().await?;
                return Ok(Some(DeviceMessage::AckClipboard { sequence }));
            }
            DEVICE_MSG_UHID_OUTPUT => {
                let _id = reader.read_u16().await?;
                let size = reader.read_u8().await? as usize;
                let mut buf = vec![0u8; size];
                reader.read_exact(&mut buf).await?;
            }
            other => bail!("unknown scrcpy device message type: {other}"),
        }
    }
}

pub fn encode_reset_video() -> [u8; 1] {
    [TYPE_RESET_VIDEO]
}

pub fn encode_set_display_power(on: bool) -> [u8; 2] {
    [TYPE_SET_DISPLAY_POWER, u8::from(on)]
}

pub fn split_text_chunks(text: &str, max_bytes: usize) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    let mut chunks = Vec::new();
    let mut start = 0;
    let bytes = text.as_bytes();
    while start < bytes.len() {
        let mut end = (start + max_bytes).min(bytes.len());
        while end > start && !text.is_char_boundary(end) {
            end -= 1;
        }
        if end == start {
            end = (start + 1..=bytes.len())
                .find(|&i| text.is_char_boundary(i))
                .unwrap_or(bytes.len());
        }
        chunks.push(&text[start..end]);
        start = end;
    }
    chunks
}

pub fn map_keycode(name: &str) -> Option<u32> {
    let normalized = name.trim().to_ascii_lowercase().replace(['_', '-'], "");
    match normalized.as_str() {
        "enter" | "return" | "numpadenter" | "kpenter" => Some(KEYCODE_ENTER),
        "backspace" | "delete" | "del" => Some(KEYCODE_DEL),
        "forwarddelete" | "forwarddel" => Some(KEYCODE_FORWARD_DEL),
        "escape" | "esc" | "back" => Some(4),
        "home" => Some(3),
        "movehome" => Some(KEYCODE_MOVE_HOME),
        "end" | "moveend" => Some(KEYCODE_MOVE_END),
        "tab" => Some(KEYCODE_TAB),
        "space" | "spacebar" => Some(KEYCODE_SPACE),
        "up" | "arrowup" => Some(KEYCODE_DPAD_UP),
        "down" | "arrowdown" => Some(KEYCODE_DPAD_DOWN),
        "left" | "arrowleft" => Some(KEYCODE_DPAD_LEFT),
        "right" | "arrowright" => Some(KEYCODE_DPAD_RIGHT),
        "paste" => Some(KEYCODE_PASTE),
        "wakeup" | "wake" => Some(KEYCODE_WAKEUP),
        "sleep" | "poweroff" => Some(KEYCODE_SLEEP),
        _ => None,
    }
}

pub fn normalize_modifier(key: &str) -> Option<&'static str> {
    let mut name = key.trim().to_ascii_lowercase();
    for prefix in [
        "left_", "left-", "left ", "left", "right_", "right-", "right ", "right",
    ] {
        if let Some(rest) = name.strip_prefix(prefix) {
            if !rest.is_empty() {
                name = rest.to_owned();
                break;
            }
        }
    }
    for suffix in [
        "_left", "-left", " left", "left", "_right", "-right", " right", "right",
    ] {
        if let Some(rest) = name.strip_suffix(suffix) {
            if !rest.is_empty() {
                name = rest.to_owned();
                break;
            }
        }
    }
    match name.as_str() {
        "shift" => Some("shift"),
        "alt" | "option" => Some("option"),
        "ctrl" | "control" => Some("ctrl"),
        "cmd" | "command" | "meta" | "super" => Some("cmd"),
        _ => None,
    }
}

pub fn symbolic_hotkey_key(name: &str) -> Option<(u32, u32)> {
    match name.trim().to_ascii_lowercase().replace('-', "_").as_str() {
        "select_all" | "selectall" => Some((KEYCODE_A, META_CTRL_ON)),
        "copy" => Some((KEYCODE_C, META_CTRL_ON)),
        "cut" => Some((KEYCODE_X, META_CTRL_ON)),
        "paste" => Some((KEYCODE_V, META_CTRL_ON)),
        "undo" => Some((KEYCODE_Z, META_CTRL_ON)),
        "redo" => Some((KEYCODE_Z, META_CTRL_ON | META_SHIFT_ON)),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum KeyInjection {
    Keycode { keycode: u32, meta: u32 },
    Text(String),
    Noop,
}

fn editor_base_keycode(key: &str, with_modifiers: bool) -> Option<u32> {
    let normalized = key.trim().to_ascii_lowercase().replace(['_', '-'], "");
    match normalized.as_str() {
        "enter" | "return" | "numpadenter" | "kpenter" => Some(KEYCODE_ENTER),
        "backspace" | "delete" | "del" => Some(KEYCODE_DEL),
        "forwarddelete" | "forwarddel" => Some(KEYCODE_FORWARD_DEL),
        "tab" => Some(KEYCODE_TAB),
        "space" | "spacebar" => Some(KEYCODE_SPACE),
        "up" | "arrowup" => Some(KEYCODE_DPAD_UP),
        "down" | "arrowdown" => Some(KEYCODE_DPAD_DOWN),
        "left" | "arrowleft" => Some(KEYCODE_DPAD_LEFT),
        "right" | "arrowright" => Some(KEYCODE_DPAD_RIGHT),
        "home" | "movehome" if with_modifiers => Some(KEYCODE_MOVE_HOME),
        "end" | "moveend" => Some(KEYCODE_MOVE_END),
        _ => None,
    }
}

fn resolve_key_injection(
    key: Option<&str>,
    character: Option<&str>,
    held: &[&'static str],
) -> Result<KeyInjection, String> {
    let raw = key.or(character).unwrap_or("");
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("invalid_key".to_owned());
    }

    let (base, mods, has_chord) = if trimmed.contains('+') && trimmed.chars().count() > 1 {
        let parts: Vec<&str> = trimmed.split('+').map(str::trim).collect();
        let Some((base, mod_parts)) = parts.split_last() else {
            return Err("unsupported_key".to_owned());
        };
        if base.is_empty() {
            return Err("unsupported_key".to_owned());
        }
        let mut mods = held.to_vec();
        for part in mod_parts {
            let Some(m) = normalize_modifier(part) else {
                return Err("unsupported_key".to_owned());
            };
            if !mods.contains(&m) {
                mods.push(m);
            }
        }
        ((*base).to_owned(), mods, true)
    } else {
        (trimmed.to_owned(), held.to_vec(), false)
    };

    if !has_chord && mods.is_empty() {
        if let Some(kc) = map_keycode(&base) {
            return Ok(KeyInjection::Keycode {
                keycode: kc,
                meta: 0,
            });
        }
        if base.chars().count() == 1 {
            return Ok(KeyInjection::Text(base));
        }
        if normalize_modifier(&base).is_some() {
            return Ok(KeyInjection::Noop);
        }
        return Err("unsupported_key".to_owned());
    }

    let base_lower = base.to_ascii_lowercase().replace(['_', '-'], "");
    let shift = mods.contains(&"shift");
    let option = mods.contains(&"option");
    let ctrl_or_cmd = mods.contains(&"ctrl") || mods.contains(&"cmd");
    let mut meta = 0u32;
    if shift {
        meta |= META_SHIFT_ON;
    }
    if option {
        meta |= META_ALT_ON;
    }
    if ctrl_or_cmd {
        meta |= META_CTRL_ON;
    }

    if ctrl_or_cmd && !option {
        let single = match base_lower.as_str() {
            "a" if !shift => Some(KEYCODE_A),
            "c" if !shift => Some(KEYCODE_C),
            "x" if !shift => Some(KEYCODE_X),
            "v" if !shift => Some(KEYCODE_V),
            "z" => Some(KEYCODE_Z),
            "y" if !shift => {
                meta |= META_SHIFT_ON;
                Some(KEYCODE_Z)
            }
            _ => None,
        };
        if let Some(keycode) = single {
            return Ok(KeyInjection::Keycode { keycode, meta });
        }
    }
    if option
        && !ctrl_or_cmd
        && !matches!(
            base_lower.as_str(),
            "left" | "arrowleft" | "right" | "arrowright" | "backspace" | "delete" | "del"
        )
    {
        return Err("unsupported_hotkey".to_owned());
    }
    if let Some(keycode) = editor_base_keycode(&base, true) {
        return Ok(KeyInjection::Keycode { keycode, meta });
    }
    if !ctrl_or_cmd && !option && base.chars().count() == 1 {
        if base_lower.len() == 1 && base_lower.as_bytes()[0].is_ascii_alphabetic() {
            let letter = base_lower.as_bytes()[0];
            let keycode = KEYCODE_A + u32::from(letter - b'a');
            return Ok(KeyInjection::Keycode { keycode, meta });
        }
        return Ok(KeyInjection::Text(base));
    }
    Err("unsupported_hotkey".to_owned())
}

fn resolve_hotkey_injection(name: &str, held: &[&'static str]) -> Result<KeyInjection, String> {
    let Some((base_keycode, base_meta)) = symbolic_hotkey_key(name) else {
        return Err("unsupported_hotkey".to_owned());
    };
    let mut meta = base_meta;
    for m in held {
        match *m {
            "ctrl" | "cmd" => meta |= META_CTRL_ON,
            "shift" => meta |= META_SHIFT_ON,
            "option" => meta |= META_ALT_ON,
            _ => {}
        }
    }
    if meta & META_ALT_ON != 0 {
        return Err("unsupported_hotkey".to_owned());
    }
    Ok(KeyInjection::Keycode {
        keycode: base_keycode,
        meta,
    })
}

enum ControlMsg {
    Packets(Vec<Vec<u8>>),
    Touch(TouchAction, u32, u32, u32, u32),
    Scroll {
        x: f64,
        y: f64,
        dx: f64,
        dy: f64,
        screen_w: u32,
        screen_h: u32,
    },
    PasteText {
        text: String,
        restore_clipboard: bool,
        done: Option<oneshot::Sender<PasteTimings>>,
    },
    GestureSequence {
        steps: Vec<crate::gestures::GestureStep>,
        screen_w: u32,
        screen_h: u32,
        done: Option<oneshot::Sender<()>>,
    },
    Sleep(Duration),
    GetClipboard(oneshot::Sender<Option<String>>),
    SetClipboard {
        text: String,
        done: oneshot::Sender<()>,
    },
    CancelClipboardRestore,
    Flush(oneshot::Sender<()>),
}

#[derive(Default)]
struct ClipboardSync {
    latest_clipboard: Option<String>,
    clipboard_epoch: u64,
    last_ack_seq: i64,
    next_seq: AtomicI64,
    saved_clipboard: Option<String>,
    restore_pending: bool,
    paste_gen: u64,
}

pub const KEYFRAME_DEBOUNCE_MS: u64 = 1_500;
pub const LONG_PRESS_DEFAULT_MS: u64 = 650;

pub(crate) fn is_right_click(button: Option<&str>) -> bool {
    button.is_some_and(|b| b.trim().eq_ignore_ascii_case("right"))
}

fn long_press_steps(x: u32, y: u32, dur_ms: u64) -> Vec<crate::gestures::GestureStep> {
    vec![
        crate::gestures::GestureStep {
            pointer_id: crate::gestures::POINTER_FINGER_0,
            phase: crate::gestures::TouchPhase::Down,
            x,
            y,
            delay_after_ms: 0,
        },
        crate::gestures::GestureStep {
            pointer_id: crate::gestures::POINTER_FINGER_0,
            phase: crate::gestures::TouchPhase::Hold,
            x,
            y,
            delay_after_ms: dur_ms,
        },
        crate::gestures::GestureStep {
            pointer_id: crate::gestures::POINTER_FINGER_0,
            phase: crate::gestures::TouchPhase::Up,
            x,
            y,
            delay_after_ms: 0,
        },
    ]
}

#[derive(Debug, Clone)]
pub struct ControlHandle {
    tx: mpsc::UnboundedSender<ControlMsg>,
    last_keyframe_ms: Arc<std::sync::atomic::AtomicU64>,
}

#[derive(Debug, Clone)]
pub struct WeakControlHandle {
    tx: mpsc::WeakUnboundedSender<ControlMsg>,
    last_keyframe_ms: std::sync::Weak<std::sync::atomic::AtomicU64>,
}

impl WeakControlHandle {
    pub fn request_keyframe(&self) -> Result<()> {
        let Some(tx) = self.tx.upgrade() else {
            return Ok(());
        };
        let now = ControlHandle::now_ms();
        if let Some(last) = self.last_keyframe_ms.upgrade() {
            let prev = last.load(Ordering::Relaxed);
            if now.saturating_sub(prev) < KEYFRAME_DEBOUNCE_MS {
                return Ok(());
            }
            last.store(now, Ordering::Relaxed);
        }
        tx.send(ControlMsg::Packets(vec![encode_reset_video().to_vec()]))
            .context("control channel closed")
    }
}

impl ControlHandle {
    pub fn downgrade(&self) -> WeakControlHandle {
        WeakControlHandle {
            tx: self.tx.downgrade(),
            last_keyframe_ms: Arc::downgrade(&self.last_keyframe_ms),
        }
    }

    pub fn new(
        mut reader: OwnedReadHalf,
        writer: OwnedWriteHalf,
        default_restore_clipboard: bool,
    ) -> Self {
        let sync = Arc::new(Mutex::new(ClipboardSync {
            next_seq: AtomicI64::new(1),
            ..Default::default()
        }));
        let notify = Arc::new(Notify::new());
        let (tx, mut rx) = mpsc::unbounded_channel::<ControlMsg>();
        let weak_tx = tx.downgrade();

        let reader_sync = Arc::clone(&sync);
        let reader_notify = Arc::clone(&notify);
        tokio::spawn(async move {
            loop {
                match read_device_message(&mut reader).await {
                    Ok(Some(DeviceMessage::Clipboard { text, .. })) => {
                        let mut g = reader_sync.lock().await;
                        g.latest_clipboard = Some(text);
                        g.clipboard_epoch += 1;
                        drop(g);
                        reader_notify.notify_waiters();
                    }
                    Ok(Some(DeviceMessage::AckClipboard { sequence })) => {
                        let mut g = reader_sync.lock().await;
                        g.last_ack_seq = sequence;
                        drop(g);
                        reader_notify.notify_waiters();
                    }
                    Ok(None) => break,
                    Err(e) => {
                        tracing::debug!("scrcpy device message reader ended: {e}");
                        break;
                    }
                }
            }
        });

        tokio::spawn(async move {
            let mut writer = writer;
            while let Some(msg) = rx.recv().await {
                let res = match msg {
                    ControlMsg::Packets(pkts) => {
                        let mut r = Ok(());
                        for p in pkts {
                            if let Err(e) = writer.write_all(&p).await {
                                r = Err(e);
                                break;
                            }
                        }
                        r
                    }
                    ControlMsg::Touch(action, x, y, w, h) => {
                        let pkt = encode_touch(action, x, y, w, h);
                        writer.write_all(&pkt).await
                    }
                    ControlMsg::Scroll {
                        x,
                        y,
                        dx,
                        dy,
                        screen_w,
                        screen_h,
                    } => {
                        let mut r = Ok(());
                        for i in 0..=10 {
                            let t = i as f64 / 10.0;
                            let ix = (x - dx * t).round().clamp(0.0, (screen_w - 1) as f64) as u32;
                            let iy = (y - dy * t).round().clamp(0.0, (screen_h - 1) as f64) as u32;
                            let action = if i == 0 {
                                TouchAction::Down
                            } else if i == 10 {
                                TouchAction::Up
                            } else {
                                TouchAction::Move
                            };
                            let pkt = encode_touch(action, ix, iy, screen_w, screen_h);
                            if let Err(e) = writer.write_all(&pkt).await {
                                r = Err(e);
                                break;
                            }
                            if i < 10 {
                                tokio::time::sleep(Duration::from_millis(15)).await;
                            }
                        }
                        r
                    }
                    ControlMsg::PasteText {
                        text,
                        restore_clipboard,
                        done,
                    } => {
                        let (r, timings) = paste_unicode(
                            &mut writer,
                            &sync,
                            &notify,
                            &weak_tx,
                            &text,
                            restore_clipboard && default_restore_clipboard,
                        )
                        .await;
                        if let Some(done) = done {
                            let _ = done.send(timings);
                        }
                        r
                    }
                    ControlMsg::GestureSequence {
                        steps,
                        screen_w,
                        screen_h,
                        done,
                    } => {
                        let mut r = Ok(());
                        for step in steps {
                            if step.phase == crate::gestures::TouchPhase::Hold {
                                tokio::time::sleep(Duration::from_millis(step.delay_after_ms))
                                    .await;
                                continue;
                            }
                            let action = match step.phase {
                                crate::gestures::TouchPhase::Down => TouchAction::Down,
                                crate::gestures::TouchPhase::Move => TouchAction::Move,
                                crate::gestures::TouchPhase::Up => TouchAction::Up,
                                crate::gestures::TouchPhase::Hold => unreachable!(),
                            };
                            let pkt = encode_touch_with_pointer(
                                action,
                                step.pointer_id,
                                step.x,
                                step.y,
                                screen_w,
                                screen_h,
                            );
                            if let Err(e) = writer.write_all(&pkt).await {
                                r = Err(e);
                                break;
                            }
                            if step.delay_after_ms > 0 {
                                tokio::time::sleep(Duration::from_millis(step.delay_after_ms))
                                    .await;
                            }
                        }
                        if let Some(done) = done {
                            let _ = done.send(());
                        }
                        r
                    }
                    ControlMsg::Sleep(dur) => {
                        tokio::time::sleep(dur).await;
                        Ok(())
                    }
                    ControlMsg::GetClipboard(reply) => {
                        let start_epoch = sync.lock().await.clipboard_epoch;
                        let r = writer.write_all(&encode_get_clipboard(0)).await;
                        let mut result = None;
                        if r.is_ok() {
                            let deadline = tokio::time::Instant::now() + CLIPBOARD_ACK_TIMEOUT;
                            loop {
                                let notified = notify.notified();
                                let g = sync.lock().await;
                                if g.clipboard_epoch != start_epoch {
                                    result = g.latest_clipboard.clone();
                                    break;
                                }
                                drop(g);
                                if tokio::time::timeout_at(deadline, notified).await.is_err() {
                                    break;
                                }
                            }
                        }
                        let _ = reply.send(result);
                        r
                    }
                    ControlMsg::SetClipboard { text, done } => {
                        let seq = sync.lock().await.next_seq.fetch_add(1, Ordering::SeqCst);
                        let r = writer
                            .write_all(&encode_set_clipboard_seq(seq, &text, false))
                            .await;
                        let _ = done.send(());
                        r
                    }
                    ControlMsg::CancelClipboardRestore => {
                        let mut g = sync.lock().await;
                        g.paste_gen += 1;
                        g.restore_pending = false;
                        g.saved_clipboard = None;
                        Ok(())
                    }
                    ControlMsg::Flush(done) => {
                        let r = writer.flush().await;
                        let _ = done.send(());
                        r
                    }
                };
                if let Err(e) = res {
                    tracing::warn!("scrcpy control channel write failed: {e}");
                    break;
                }
            }
            let _ = writer.shutdown().await;
        });
        Self {
            tx,
            last_keyframe_ms: Arc::new(std::sync::atomic::AtomicU64::new(0)),
        }
    }

    fn now_ms() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }

    /// Debounced keyframe reset so PLI/FIR bursts never restart scrcpy capture every frame.
    pub fn request_keyframe(&self) -> Result<()> {
        let now = Self::now_ms();
        let prev = self.last_keyframe_ms.load(Ordering::Relaxed);
        if now.saturating_sub(prev) < KEYFRAME_DEBOUNCE_MS {
            return Ok(());
        }
        self.last_keyframe_ms.store(now, Ordering::Relaxed);
        self.tx
            .send(ControlMsg::Packets(vec![encode_reset_video().to_vec()]))
            .context("control channel closed")
    }

    /// Wakes a sleeping screen via KEYCODE_WAKEUP(224) + display power ON + keyframe reset.
    pub fn wake_screen(&self) -> Result<()> {
        self.tx
            .send(ControlMsg::Packets(vec![
                encode_key(KeyAction::Down, KEYCODE_WAKEUP).to_vec(),
                encode_key(KeyAction::Up, KEYCODE_WAKEUP).to_vec(),
                encode_set_display_power(true).to_vec(),
                encode_reset_video().to_vec(),
            ]))
            .context("control channel closed")
    }

    pub async fn turn_display_off_and_flush(&self) {
        let (done_tx, done_rx) = oneshot::channel();
        let _ = self.tx.send(ControlMsg::Packets(vec![
            encode_set_display_power(false).to_vec()
        ]));
        let _ = self.tx.send(ControlMsg::Flush(done_tx));
        let _ = tokio::time::timeout(Duration::from_millis(400), done_rx).await;
    }

    pub async fn run_gesture_sequence(
        &self,
        steps: Vec<crate::gestures::GestureStep>,
        screen_w: u32,
        screen_h: u32,
    ) -> Result<()> {
        let (done_tx, done_rx) = oneshot::channel();
        self.tx
            .send(ControlMsg::GestureSequence {
                steps,
                screen_w,
                screen_h,
                done: Some(done_tx),
            })
            .context("control channel closed")?;
        tokio::time::timeout(Duration::from_secs(10), done_rx)
            .await
            .context("gesture sequence timed out")?
            .context("gesture writer closed")
    }

    pub async fn press_key_sync(&self, keycode: u32) -> Result<()> {
        let (done_tx, done_rx) = oneshot::channel();
        self.tx
            .send(ControlMsg::Packets(vec![
                encode_key(KeyAction::Down, keycode).to_vec(),
                encode_key(KeyAction::Up, keycode).to_vec(),
            ]))
            .context("control channel closed")?;
        self.tx
            .send(ControlMsg::Flush(done_tx))
            .context("control channel closed")?;
        tokio::time::timeout(Duration::from_secs(3), done_rx).await??;
        Ok(())
    }

    pub async fn get_clipboard(&self) -> Result<Option<String>> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(ControlMsg::GetClipboard(tx))
            .context("control channel closed")?;
        Ok(tokio::time::timeout(Duration::from_millis(600), rx).await??)
    }

    pub async fn set_clipboard(&self, text: &str) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(ControlMsg::SetClipboard {
                text: text.to_owned(),
                done: tx,
            })
            .context("control channel closed")?;
        tokio::time::timeout(Duration::from_secs(2), rx).await??;
        Ok(())
    }

    pub async fn type_text(&self, text: &str, restore_clipboard: bool) -> Result<PasteTimings> {
        if text.is_ascii() {
            let t0 = std::time::Instant::now();
            let pkts: Vec<Vec<u8>> = split_text_chunks(text, INJECT_TEXT_MAX_BYTES)
                .into_iter()
                .map(encode_text)
                .collect();
            if !pkts.is_empty() {
                let (done_tx, done_rx) = oneshot::channel();
                self.tx
                    .send(ControlMsg::Packets(pkts))
                    .context("control channel closed")?;
                self.tx
                    .send(ControlMsg::Flush(done_tx))
                    .context("control channel closed")?;
                tokio::time::timeout(Duration::from_secs(2), done_rx).await??;
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            return Ok(PasteTimings {
                paste_ms: ms,
                total_ms: ms,
                ..Default::default()
            });
        }
        let (done_tx, done_rx) = oneshot::channel();
        self.tx
            .send(ControlMsg::PasteText {
                text: text.to_owned(),
                restore_clipboard,
                done: Some(done_tx),
            })
            .context("control channel closed")?;
        let timings = tokio::time::timeout(Duration::from_secs(2), done_rx).await??;
        Ok(timings)
    }

    pub async fn tap_pixel(&self, x: u32, y: u32, screen_w: u32, screen_h: u32) -> Result<()> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(ControlMsg::Packets(vec![
                encode_touch(TouchAction::Down, x, y, screen_w, screen_h).to_vec(),
                encode_touch(TouchAction::Up, x, y, screen_w, screen_h).to_vec(),
            ]))
            .context("control channel closed")?;
        self.tx
            .send(ControlMsg::Flush(tx))
            .context("control channel closed")?;
        tokio::time::timeout(Duration::from_secs(3), rx).await??;
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
async fn paste_unicode(
    writer: &mut OwnedWriteHalf,
    sync: &Arc<Mutex<ClipboardSync>>,
    notify: &Notify,
    tx: &mpsc::WeakUnboundedSender<ControlMsg>,
    text: &str,
    restore_clipboard: bool,
) -> (std::io::Result<()>, PasteTimings) {
    let total_start = std::time::Instant::now();
    let restore_tx = if restore_clipboard {
        tx.upgrade()
    } else {
        None
    };
    let mut timings = PasteTimings::default();
    let (gen, snapshot_needed) = {
        let mut g = sync.lock().await;
        g.paste_gen += 1;
        let gen = g.paste_gen;
        let need = restore_clipboard && !g.restore_pending;
        if restore_clipboard {
            g.restore_pending = true;
        }
        (gen, need)
    };

    if snapshot_needed {
        let t0 = std::time::Instant::now();
        let start_epoch = sync.lock().await.clipboard_epoch;
        if let Err(e) = writer.write_all(&encode_get_clipboard(0)).await {
            return (Err(e), timings);
        }
        let mut saved = None;
        let deadline = tokio::time::Instant::now() + CLIPBOARD_ACK_TIMEOUT;
        loop {
            let notified = notify.notified();
            let g = sync.lock().await;
            if g.clipboard_epoch != start_epoch {
                saved = g.latest_clipboard.clone();
                timings.get_clipboard_ok = true;
                break;
            }
            drop(g);
            if tokio::time::timeout_at(deadline, notified).await.is_err() {
                tracing::debug!(
                    "GET_CLIPBOARD timed out after {}ms; continuing paste without snapshot",
                    CLIPBOARD_ACK_TIMEOUT.as_millis()
                );
                break;
            }
        }
        timings.get_clipboard_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let mut g = sync.lock().await;
        if g.paste_gen == gen {
            g.saved_clipboard = saved;
        }
    }

    let seq = sync.lock().await.next_seq.fetch_add(1, Ordering::SeqCst);
    let t1 = std::time::Instant::now();
    if let Err(e) = writer
        .write_all(&encode_set_clipboard_seq(seq, text, false))
        .await
    {
        return (Err(e), timings);
    }

    let ack_deadline = tokio::time::Instant::now() + CLIPBOARD_ACK_TIMEOUT;
    loop {
        let notified = notify.notified();
        if sync.lock().await.last_ack_seq >= seq {
            timings.set_clipboard_ack = true;
            break;
        }
        if tokio::time::timeout_at(ack_deadline, notified)
            .await
            .is_err()
        {
            tracing::debug!(
                "SET_CLIPBOARD ACK timed out after {}ms (seq={seq}); injecting KEYCODE_PASTE anyway",
                CLIPBOARD_ACK_TIMEOUT.as_millis()
            );
            break;
        }
    }
    timings.set_clipboard_ms = t1.elapsed().as_secs_f64() * 1000.0;

    let t2 = std::time::Instant::now();
    let pasted = async {
        writer
            .write_all(&encode_key(KeyAction::Down, KEYCODE_PASTE))
            .await?;
        writer
            .write_all(&encode_key(KeyAction::Up, KEYCODE_PASTE))
            .await
    }
    .await;
    timings.paste_ms = t2.elapsed().as_secs_f64() * 1000.0;
    timings.total_ms = total_start.elapsed().as_secs_f64() * 1000.0;
    if let Err(e) = pasted {
        return (Err(e), timings);
    }

    if let Some(tx_bg) = restore_tx {
        let sync_bg = Arc::clone(sync);
        tokio::spawn(async move {
            tokio::time::sleep(CLIPBOARD_RESTORE_DELAY).await;
            let original = {
                let mut g = sync_bg.lock().await;
                if g.paste_gen != gen || !g.restore_pending {
                    return;
                }
                g.restore_pending = false;
                g.saved_clipboard.take()
            };
            match original {
                Some(original) => {
                    let t_restore = std::time::Instant::now();
                    let (done_tx, done_rx) = oneshot::channel();
                    if tx_bg
                        .send(ControlMsg::SetClipboard {
                            text: original,
                            done: done_tx,
                        })
                        .is_ok()
                    {
                        let _ = tokio::time::timeout(Duration::from_secs(1), done_rx).await;
                        tracing::debug!(
                            "clipboard restored asynchronously ({:.1}ms)",
                            t_restore.elapsed().as_secs_f64() * 1000.0
                        );
                    }
                }
                None => {
                    tracing::debug!(
                        "skipping clipboard restore because initial GET_CLIPBOARD timed out"
                    );
                }
            }
        });
    }
    (Ok(()), timings)
}

#[derive(Debug, Clone, Copy)]
pub struct CursorState {
    pub wire_x: f64,
    pub wire_y: f64,
    pub dragging: bool,
}

impl Default for CursorState {
    fn default() -> Self {
        Self {
            wire_x: 0.0,
            wire_y: 0.0,
            dragging: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
enum EdgeDragState {
    #[default]
    None,
    Pending {
        start_x: f64,
        start_y: f64,
    },
    Injected,
}

pub struct ActionExecutor {
    control: ControlHandle,
    geometry: Arc<GeometryTracker>,
    restore_clipboard: bool,
    edge_drag: EdgeDragState,
    held_modifiers: Vec<&'static str>,
    modifiers_held_since: Option<Instant>,
    pub cursor: CursorState,
}

impl ActionExecutor {
    pub fn new(control: ControlHandle, geometry: Arc<GeometryTracker>) -> Self {
        Self::with_options(control, geometry, true)
    }

    pub fn with_options(
        control: ControlHandle,
        geometry: Arc<GeometryTracker>,
        restore_clipboard: bool,
    ) -> Self {
        let snap = geometry.load();
        let cursor = CursorState {
            wire_x: snap.wire_w as f64 / 2.0,
            wire_y: snap.wire_h as f64 / 2.0,
            dragging: false,
        };
        Self {
            control,
            geometry,
            restore_clipboard,
            edge_drag: EdgeDragState::None,
            held_modifiers: Vec::new(),
            modifiers_held_since: None,
            cursor,
        }
    }

    pub fn release_all_modifiers(&mut self) {
        self.held_modifiers.clear();
        self.modifiers_held_since = None;
    }

    fn prune_expired_modifiers(&mut self) -> bool {
        if self
            .modifiers_held_since
            .is_some_and(|since| since.elapsed() >= MODIFIER_HOLD_TIMEOUT)
        {
            self.release_all_modifiers();
            return true;
        }
        false
    }

    pub fn held_modifiers(&mut self) -> Vec<String> {
        self.prune_expired_modifiers();
        self.held_modifiers
            .iter()
            .map(|m| (*m).to_owned())
            .collect()
    }

    fn hold_modifier(&mut self, key: Option<&str>, button: Option<&str>) -> Result<bool, String> {
        let raw = key.or(button).unwrap_or("");
        if let Some(m) = normalize_modifier(raw) {
            if self.held_modifiers.contains(&m) {
                return Err("invalid_modifier_transition".to_owned());
            }
            if self.modifiers_held_since.is_none() {
                self.modifiers_held_since = Some(Instant::now());
            }
            self.held_modifiers.push(m);
            return Ok(true);
        }
        if raw.trim().eq_ignore_ascii_case("left") {
            return Ok(false);
        }
        Err("unsupported_modifier".to_owned())
    }

    fn release_modifier_or_pointer(
        &mut self,
        key: Option<&str>,
        button: Option<&str>,
        expired: bool,
    ) -> Result<bool, String> {
        if let Some(raw) = key {
            if button.is_some() {
                return Err("ambiguous_key_change".to_owned());
            }
            if let Some(m) = normalize_modifier(raw) {
                if !self.held_modifiers.contains(&m) {
                    return Err(if expired {
                        "modifier_hold_expired".to_owned()
                    } else {
                        "invalid_modifier_transition".to_owned()
                    });
                }
                self.held_modifiers.retain(|held| *held != m);
                if self.held_modifiers.is_empty() {
                    self.modifiers_held_since = None;
                }
                return Ok(false);
            }
            if raw.trim().eq_ignore_ascii_case("left") {
                return Ok(true);
            }
            return Err("invalid_pointer_release".to_owned());
        }
        if let Some(btn) = button {
            if !btn.trim().eq_ignore_ascii_case("left") {
                return Err("invalid_pointer_release".to_owned());
            }
        }
        self.release_all_modifiers();
        Ok(true)
    }

    fn send_keycode(&self, keycode: u32, meta: u32) -> Result<(), String> {
        if meta == META_CTRL_ON && (keycode == KEYCODE_C || keycode == KEYCODE_X) {
            self.tx_send(ControlMsg::CancelClipboardRestore)
                .map_err(|e| e.to_string())?;
        }
        self.control
            .tx
            .send(ControlMsg::Packets(vec![
                encode_key_with_meta(KeyAction::Down, keycode, meta).to_vec(),
                encode_key_with_meta(KeyAction::Up, keycode, meta).to_vec(),
            ]))
            .map_err(|e| e.to_string())
    }

    fn apply_key_injection(&self, injection: KeyInjection) -> Result<(), String> {
        match injection {
            KeyInjection::Keycode { keycode, meta } => self.send_keycode(keycode, meta),
            KeyInjection::Text(text) => self.send_text(&text).map_err(|e| e.to_string()),
            KeyInjection::Noop => Ok(()),
        }
    }

    fn start_drag(
        &mut self,
        x: Option<&Coord>,
        y: Option<&Coord>,
        snap: &crate::geometry::GeometrySnapshot,
    ) -> Result<(), String> {
        self.apply_opt_coords(x, y);
        let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
        self.cursor.dragging = true;
        let near_edge = self.cursor.wire_x <= snap.wire_w as f64 * 0.04
            || self.cursor.wire_x >= snap.wire_w as f64 * 0.96
            || self.cursor.wire_y <= snap.wire_h as f64 * 0.05
            || self.cursor.wire_y >= snap.wire_h as f64 * 0.94;
        if near_edge {
            self.edge_drag = EdgeDragState::Pending {
                start_x: self.cursor.wire_x,
                start_y: self.cursor.wire_y,
            };
            Ok(())
        } else {
            self.edge_drag = EdgeDragState::None;
            self.control
                .tx
                .send(ControlMsg::Touch(
                    TouchAction::Down,
                    vx,
                    vy,
                    snap.video_w,
                    snap.video_h,
                ))
                .map_err(|e| e.to_string())
        }
    }

    pub fn set_control(&mut self, control: ControlHandle) {
        self.control = control;
    }

    pub fn control_handle(&self) -> ControlHandle {
        self.control.clone()
    }

    pub fn cursor_video_pos(&self) -> (u32, u32) {
        let snap = self.geometry.load();
        snap.map_point(self.cursor.wire_x, self.cursor.wire_y)
    }

    pub async fn execute_text(&self, text: &str) -> Result<PasteTimings, String> {
        self.control
            .type_text(text, self.restore_clipboard)
            .await
            .map_err(|e| e.to_string())
    }

    pub fn request_keyframe(&self) -> Result<()> {
        self.control.request_keyframe()
    }

    pub fn control_wake_screen(&self) -> Result<()> {
        self.control.wake_screen()
    }

    fn coord_value(c: &Coord) -> (Option<f64>, bool) {
        match c {
            Coord::Absolute { absolute } => (Some(*absolute), false),
            Coord::Relative { relative } => (Some(*relative), true),
            Coord::Scalar(v) => (Some(*v), false),
        }
    }

    /// Applies one command using a single consistent GeometrySnapshot.
    pub fn execute(&mut self, cmd: &ComputerCommand) -> Result<(), String> {
        let modifiers_expired = self.prune_expired_modifiers();
        let snap = self.geometry.load();
        match cmd {
            ComputerCommand::Move { x, y } => {
                let (xv, x_rel) = Self::coord_value(x);
                let (yv, y_rel) = Self::coord_value(y);
                if let Some(v) = xv {
                    if x_rel {
                        self.cursor.wire_x += v;
                    } else {
                        self.cursor.wire_x = v;
                    }
                }
                if let Some(v) = yv {
                    if y_rel {
                        self.cursor.wire_y += v;
                    } else {
                        self.cursor.wire_y = v;
                    }
                }
                let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
                self.cursor.wire_x = vx as f64 * snap.wire_w as f64 / snap.video_w as f64;
                self.cursor.wire_y = vy as f64 * snap.wire_h as f64 / snap.video_h as f64;
                if self.cursor.dragging {
                    if let EdgeDragState::Pending { start_x, start_y } = self.edge_drag {
                        if let Some(g) = crate::gestures::detect_edge_gesture(
                            start_x,
                            start_y,
                            self.cursor.wire_x,
                            self.cursor.wire_y,
                            &snap,
                        ) {
                            let steps = crate::gestures::system_gesture(g, &snap);
                            self.edge_drag = EdgeDragState::Injected;
                            self.tx_send(ControlMsg::GestureSequence {
                                steps,
                                screen_w: snap.video_w,
                                screen_h: snap.video_h,
                                done: None,
                            })
                            .map_err(|e| e.to_string())?;
                            return Ok(());
                        }
                        let dx = (self.cursor.wire_x - start_x).abs();
                        let dy = (self.cursor.wire_y - start_y).abs();
                        if dx > snap.wire_w as f64 * 0.15 || dy > snap.wire_h as f64 * 0.15 {
                            let (sx, sy) = snap.map_point(start_x, start_y);
                            self.edge_drag = EdgeDragState::None;
                            self.tx_send(ControlMsg::Touch(
                                TouchAction::Down,
                                sx,
                                sy,
                                snap.video_w,
                                snap.video_h,
                            ))
                            .map_err(|e| e.to_string())?;
                        } else {
                            return Ok(());
                        }
                    }
                    if matches!(self.edge_drag, EdgeDragState::Injected) {
                        return Ok(());
                    }
                    self.control
                        .tx
                        .send(ControlMsg::Touch(
                            TouchAction::Move,
                            vx,
                            vy,
                            snap.video_w,
                            snap.video_h,
                        ))
                        .map_err(|e| e.to_string())?;
                }
            }
            ComputerCommand::Click { button, x, y } => {
                self.apply_opt_coords(x.as_ref(), y.as_ref());
                let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
                if is_right_click(button.as_deref()) {
                    self.tx_send(ControlMsg::GestureSequence {
                        steps: long_press_steps(vx, vy, LONG_PRESS_DEFAULT_MS),
                        screen_w: snap.video_w,
                        screen_h: snap.video_h,
                        done: None,
                    })
                    .map_err(|e| e.to_string())?;
                } else {
                    self.control
                        .tx
                        .send(ControlMsg::Packets(vec![
                            encode_touch(TouchAction::Down, vx, vy, snap.video_w, snap.video_h)
                                .to_vec(),
                            encode_touch(TouchAction::Up, vx, vy, snap.video_w, snap.video_h)
                                .to_vec(),
                        ]))
                        .map_err(|e| e.to_string())?;
                }
            }
            ComputerCommand::Drag { x, y } => {
                self.start_drag(x.as_ref(), y.as_ref(), &snap)?;
            }
            ComputerCommand::Hold { key, button, x, y } => {
                if !self.hold_modifier(key.as_deref(), button.as_deref())? {
                    self.start_drag(x.as_ref(), y.as_ref(), &snap)?;
                }
            }
            ComputerCommand::Release { key, button } => {
                let release_pointer = self.release_modifier_or_pointer(
                    key.as_deref(),
                    button.as_deref(),
                    modifiers_expired,
                )?;
                if release_pointer && self.cursor.dragging {
                    self.cursor.dragging = false;
                    let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
                    match self.edge_drag {
                        EdgeDragState::Pending { start_x, start_y } => {
                            let (sx, sy) = snap.map_point(start_x, start_y);
                            self.tx_send(ControlMsg::Packets(vec![
                                encode_touch(TouchAction::Down, sx, sy, snap.video_w, snap.video_h)
                                    .to_vec(),
                                encode_touch(TouchAction::Up, vx, vy, snap.video_w, snap.video_h)
                                    .to_vec(),
                            ]))
                            .map_err(|e| e.to_string())?;
                        }
                        EdgeDragState::Injected => {}
                        EdgeDragState::None => {
                            self.control
                                .tx
                                .send(ControlMsg::Touch(
                                    TouchAction::Up,
                                    vx,
                                    vy,
                                    snap.video_w,
                                    snap.video_h,
                                ))
                                .map_err(|e| e.to_string())?;
                        }
                    }
                    self.edge_drag = EdgeDragState::None;
                }
            }
            ComputerCommand::Hotkey { name } => {
                if modifiers_expired {
                    return Err("modifier_hold_expired".to_owned());
                }
                let injection = resolve_hotkey_injection(name, &self.held_modifiers)?;
                self.apply_key_injection(injection)?;
            }
            ComputerCommand::Scroll { dx, dy, x, y } => {
                self.apply_opt_coords(x.as_ref(), y.as_ref());
                let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
                let raw_dx = dx
                    .as_ref()
                    .map(Self::coord_value)
                    .and_then(|v| v.0)
                    .unwrap_or(0.0);
                let raw_dy = dy
                    .as_ref()
                    .map(Self::coord_value)
                    .and_then(|v| v.0)
                    .unwrap_or(0.0);
                let (sdx, sdy) = snap.map_delta(raw_dx, raw_dy);
                self.control
                    .tx
                    .send(ControlMsg::Scroll {
                        x: vx as f64,
                        y: vy as f64,
                        dx: sdx,
                        dy: sdy,
                        screen_w: snap.video_w,
                        screen_h: snap.video_h,
                    })
                    .map_err(|e| e.to_string())?;
            }
            ComputerCommand::Sleep { ms } => {
                let ms = ms.unwrap_or(0.0).clamp(0.0, 30_000.0);
                if ms > 0.0 {
                    self.control
                        .tx
                        .send(ControlMsg::Sleep(Duration::from_millis(ms as u64)))
                        .map_err(|e| e.to_string())?;
                }
            }
            ComputerCommand::Press {
                key,
                name,
                character,
            } => {
                let raw_key = key.as_deref().or(name.as_deref());
                if modifiers_expired
                    && (character.is_some()
                        || raw_key
                            .is_some_and(|k| k.contains('+') || normalize_modifier(k).is_none()))
                {
                    return Err("modifier_hold_expired".to_owned());
                }
                let injection =
                    resolve_key_injection(raw_key, character.as_deref(), &self.held_modifiers)?;
                self.apply_key_injection(injection)?;
            }
            ComputerCommand::Text { text } => {
                self.release_all_modifiers();
                if !text.is_empty() {
                    self.send_text(text).map_err(|e| e.to_string())?;
                }
            }
            ComputerCommand::Fling {
                x,
                y,
                dx,
                dy,
                duration_ms,
            } => {
                self.apply_opt_coords(x.as_ref(), y.as_ref());
                let rdx = dx
                    .as_ref()
                    .map(Self::coord_value)
                    .and_then(|v| v.0)
                    .unwrap_or(0.0);
                let rdy = dy
                    .as_ref()
                    .map(Self::coord_value)
                    .and_then(|v| v.0)
                    .unwrap_or(-(snap.wire_h as f64 * 0.35));
                let steps = crate::gestures::fling_steps(
                    self.cursor.wire_x,
                    self.cursor.wire_y,
                    rdx,
                    rdy,
                    duration_ms.unwrap_or(180),
                    &snap,
                );
                self.tx_send(ControlMsg::GestureSequence {
                    steps,
                    screen_w: snap.video_w,
                    screen_h: snap.video_h,
                    done: None,
                })
                .map_err(|e| e.to_string())?;
            }
            ComputerCommand::Pinch {
                x,
                y,
                scale,
                span,
                duration_ms,
            } => {
                self.apply_opt_coords(x.as_ref(), y.as_ref());
                let base_span = span.unwrap_or(snap.wire_w as f64 * 0.25).max(16.0);
                let factor = scale.unwrap_or(1.6).clamp(0.2, 4.0);
                let steps = crate::gestures::pinch_steps(
                    self.cursor.wire_x,
                    self.cursor.wire_y,
                    base_span,
                    base_span * factor,
                    duration_ms.unwrap_or(240),
                    &snap,
                );
                self.tx_send(ControlMsg::GestureSequence {
                    steps,
                    screen_w: snap.video_w,
                    screen_h: snap.video_h,
                    done: None,
                })
                .map_err(|e| e.to_string())?;
            }
            ComputerCommand::LongPress { x, y, ms } => {
                self.apply_opt_coords(x.as_ref(), y.as_ref());
                let (vx, vy) = snap.map_point(self.cursor.wire_x, self.cursor.wire_y);
                let dur = ms.unwrap_or(LONG_PRESS_DEFAULT_MS).clamp(100, 10_000);
                self.tx_send(ControlMsg::GestureSequence {
                    steps: long_press_steps(vx, vy, dur),
                    screen_w: snap.video_w,
                    screen_h: snap.video_h,
                    done: None,
                })
                .map_err(|e| e.to_string())?;
            }
            ComputerCommand::Gesture { name } => {
                if let Some(g) = parse_system_gesture(name) {
                    let steps = crate::gestures::system_gesture(g, &snap);
                    self.tx_send(ControlMsg::GestureSequence {
                        steps,
                        screen_w: snap.video_w,
                        screen_h: snap.video_h,
                        done: None,
                    })
                    .map_err(|e| e.to_string())?;
                }
            }
            ComputerCommand::Stop | ComputerCommand::Hangup => {
                self.release_all_modifiers();
            }
            ComputerCommand::Wait
            | ComputerCommand::LaunchApp { .. }
            | ComputerCommand::TapText { .. }
            | ComputerCommand::Unknown => {}
            ComputerCommand::Drawing { .. } => return Err("unsupported_drawing".to_owned()),
            ComputerCommand::Invalid { reason, .. } => return Err(reason.clone()),
        }
        Ok(())
    }

    fn send_text(&self, text: &str) -> anyhow::Result<()> {
        if text.is_ascii() {
            let pkts: Vec<Vec<u8>> = split_text_chunks(text, INJECT_TEXT_MAX_BYTES)
                .into_iter()
                .map(encode_text)
                .collect();
            if !pkts.is_empty() {
                self.tx_send(ControlMsg::Packets(pkts))?;
            }
        } else {
            self.tx_send(ControlMsg::PasteText {
                text: text.to_owned(),
                restore_clipboard: self.restore_clipboard,
                done: None,
            })?;
        }
        Ok(())
    }

    fn apply_opt_coords(&mut self, x: Option<&Coord>, y: Option<&Coord>) {
        let snap = self.geometry.load();
        if let Some(x) = x {
            if let (Some(v), rel) = Self::coord_value(x) {
                let next = if rel { self.cursor.wire_x + v } else { v };
                self.cursor.wire_x = if next.is_finite() {
                    next.clamp(0.0, (snap.wire_w - 1) as f64)
                } else {
                    0.0
                };
            }
        }
        if let Some(y) = y {
            if let (Some(v), rel) = Self::coord_value(y) {
                let next = if rel { self.cursor.wire_y + v } else { v };
                self.cursor.wire_y = if next.is_finite() {
                    next.clamp(0.0, (snap.wire_h - 1) as f64)
                } else {
                    0.0
                };
            }
        }
    }

    fn tx_send(&self, msg: ControlMsg) -> anyhow::Result<()> {
        self.control.tx.send(msg).context("control channel closed")
    }
}

pub fn parse_system_gesture(name: &str) -> Option<crate::gestures::SystemGesture> {
    match name.trim().to_ascii_lowercase().as_str() {
        "back" | "back_right" => Some(crate::gestures::SystemGesture::BackRight),
        "back_left" => Some(crate::gestures::SystemGesture::BackLeft),
        "home" => Some(crate::gestures::SystemGesture::Home),
        "recents" | "overview" | "multitask" => Some(crate::gestures::SystemGesture::Recents),
        "notifications" | "notification" | "shade" => {
            Some(crate::gestures::SystemGesture::Notifications)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_packet_32b_byte_exact() {
        let down = encode_touch(TouchAction::Down, 330, 969, 480, 1056);
        let expected: [u8; 32] = [
            2, 0, // type=TOUCH, action=DOWN
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfe, // pointer_id = -2
            0, 0, 0x01, 0x4a, // x = 330
            0, 0, 0x03, 0xc9, // y = 969
            0x01, 0xe0, // screen_w = 480
            0x04, 0x20, // screen_h = 1056
            0xff, 0xff, // pressure = 0xFFFF
            0, 0, 0, 0, // action_button = 0
            0, 0, 0, 0, // buttons = 0
        ];
        assert_eq!(down, expected);

        let up = encode_touch(TouchAction::Up, 330, 969, 480, 1056);
        assert_eq!(up[1], ACTION_UP);
        assert_eq!(&up[22..24], &[0, 0]);
        assert_eq!(&up[2..22], &expected[2..22]);

        let mv = encode_touch(TouchAction::Move, 9999, 9999, 480, 1056);
        assert_eq!(mv[1], ACTION_MOVE);
        assert_eq!(&mv[10..14], &479u32.to_be_bytes());
        assert_eq!(&mv[14..18], &1055u32.to_be_bytes());
        assert_eq!(&mv[22..24], &[0xff, 0xff]);
    }

    #[test]
    fn key_text_clipboard_and_reset_packets() {
        let k_down = encode_key(KeyAction::Down, 66);
        assert_eq!(k_down, [0, 0, 0, 0, 0, 66, 0, 0, 0, 0, 0, 0, 0, 0]);
        let k_up = encode_key(KeyAction::Up, 66);
        assert_eq!(k_up[1], 1);

        let txt = encode_text("hi");
        assert_eq!(txt, [1, 0, 0, 0, 2, b'h', b'i']);

        let clip = encode_set_clipboard("你好", false);
        let mut expected = vec![9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 6];
        expected.extend_from_slice("你好".as_bytes());
        assert_eq!(clip, expected);

        assert_eq!(encode_reset_video(), [17]);
        assert_eq!(encode_set_display_power(true), [10, 1]);
        assert_eq!(encode_set_display_power(false), [10, 0]);
        assert_eq!(map_keycode("enter"), Some(66));
        assert_eq!(map_keycode("backspace"), Some(67));
        assert_eq!(map_keycode("delete"), Some(67));
        assert_eq!(map_keycode("escape"), Some(4));
        assert_eq!(map_keycode("home"), Some(3));
        assert_eq!(map_keycode("tab"), Some(61));
        assert_eq!(map_keycode("paste"), Some(279));
        assert!(is_right_click(Some("right")));
        assert!(is_right_click(Some(" Right ")));
        assert!(!is_right_click(Some("left")));
        assert!(!is_right_click(None));

        let long = "a".repeat(700);
        let chunks = split_text_chunks(&long, 300);
        assert_eq!(
            chunks.iter().map(|s| s.len()).collect::<Vec<_>>(),
            vec![300, 300, 100]
        );
        let repeated = "中".repeat(150);
        let utf8_chunks = split_text_chunks(&repeated, 300);
        assert!(utf8_chunks.iter().all(|s| s.len() <= 300));
        assert_eq!(utf8_chunks.concat(), repeated);
    }

    #[test]
    fn key_meta_packets_and_modifier_normalization() {
        let down = encode_key_with_meta(KeyAction::Down, KEYCODE_A, META_CTRL_ON);
        assert_eq!(down, [0, 0, 0, 0, 0, 29, 0, 0, 0, 0, 0, 0, 0x10, 0x00]);
        let up = encode_key_with_meta(KeyAction::Up, KEYCODE_Z, META_CTRL_ON | META_SHIFT_ON);
        assert_eq!(up[0], TYPE_INJECT_KEYCODE);
        assert_eq!(up[1], ACTION_UP);
        assert_eq!(&up[2..6], &KEYCODE_Z.to_be_bytes());
        assert_eq!(&up[6..10], &[0, 0, 0, 0]);
        assert_eq!(&up[10..14], &(META_CTRL_ON | META_SHIFT_ON).to_be_bytes());

        for (raw, expected) in [
            ("shift", Some("shift")),
            ("LEFT_SHIFT", Some("shift")),
            ("right-shift", Some("shift")),
            ("ControlLeft", Some("ctrl")),
            ("ctrl", Some("ctrl")),
            ("RIGHT_CONTROL", Some("ctrl")),
            ("Alt", Some("option")),
            ("option_left", Some("option")),
            ("cmd", Some("cmd")),
            ("Command", Some("cmd")),
            ("Meta", Some("cmd")),
            ("Super", Some("cmd")),
            ("left", None),
            ("right", None),
            ("a", None),
            ("enter", None),
            ("", None),
        ] {
            assert_eq!(normalize_modifier(raw), expected, "modifier {raw:?}");
        }

        for (name, expected) in [
            ("select_all", (KEYCODE_A, META_CTRL_ON)),
            ("copy", (KEYCODE_C, META_CTRL_ON)),
            ("cut", (KEYCODE_X, META_CTRL_ON)),
            ("paste", (KEYCODE_V, META_CTRL_ON)),
            ("undo", (KEYCODE_Z, META_CTRL_ON)),
            ("redo", (KEYCODE_Z, META_CTRL_ON | META_SHIFT_ON)),
        ] {
            assert_eq!(symbolic_hotkey_key(name), Some(expected), "hotkey {name}");
        }
        assert_eq!(symbolic_hotkey_key("format_disk"), None);

        assert_eq!(
            resolve_key_injection(Some("ctrl+y"), None, &[]),
            Ok(KeyInjection::Keycode {
                keycode: KEYCODE_Z,
                meta: META_CTRL_ON | META_SHIFT_ON,
            })
        );
        assert_eq!(
            resolve_key_injection(Some("a"), None, &["ctrl"]),
            Ok(KeyInjection::Keycode {
                keycode: KEYCODE_A,
                meta: META_CTRL_ON,
            })
        );
        assert_eq!(
            resolve_hotkey_injection("undo", &["shift"]),
            Ok(KeyInjection::Keycode {
                keycode: KEYCODE_Z,
                meta: META_CTRL_ON | META_SHIFT_ON,
            })
        );
        assert_eq!(
            resolve_key_injection(Some("f13"), None, &[]),
            Err("unsupported_key".to_owned())
        );
        assert_eq!(
            resolve_key_injection(Some("ctrl+q"), None, &[]),
            Err("unsupported_hotkey".to_owned())
        );
        assert_eq!(
            resolve_hotkey_injection("unknown", &[]),
            Err("unsupported_hotkey".to_owned())
        );
    }
}

#[cfg(test)]
mod clipboard_tests {
    use std::io::Cursor;

    use super::*;

    #[tokio::test]
    async fn parses_clipboard_and_ack_device_messages() {
        let text = "original clipboard";
        let mut raw = Vec::new();
        raw.push(DEVICE_MSG_CLIPBOARD);
        raw.extend_from_slice(&0i64.to_be_bytes());
        raw.extend_from_slice(&(text.len() as u32).to_be_bytes());
        raw.extend_from_slice(text.as_bytes());
        raw.push(DEVICE_MSG_UHID_OUTPUT);
        raw.extend_from_slice(&7u16.to_be_bytes());
        raw.push(3);
        raw.extend_from_slice(&[1, 2, 3]);
        raw.push(DEVICE_MSG_ACK_CLIPBOARD);
        raw.extend_from_slice(&42i64.to_be_bytes());

        let mut cursor = Cursor::new(raw);
        assert_eq!(
            read_device_message(&mut cursor).await.unwrap(),
            Some(DeviceMessage::Clipboard {
                sequence: 0,
                text: text.to_owned(),
            })
        );
        assert_eq!(
            read_device_message(&mut cursor).await.unwrap(),
            Some(DeviceMessage::AckClipboard { sequence: 42 })
        );
        assert_eq!(read_device_message(&mut cursor).await.unwrap(), None);
    }

    #[tokio::test]
    async fn paste_unicode_saves_pastes_and_restores_clipboard() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let client = tokio::net::TcpStream::connect(addr).await.unwrap();
        let (server, _) = listener.accept().await.unwrap();
        let (rd, wr) = client.into_split();
        let ctrl = ControlHandle::new(rd, wr, true);

        let (mut srv_rd, mut srv_wr) = server.into_split();
        let server_task = tokio::spawn(async move {
            let mut observed = Vec::new();
            loop {
                let mut ty = [0u8; 1];
                if srv_rd.read_exact(&mut ty).await.is_err() {
                    break;
                }
                match ty[0] {
                    TYPE_GET_CLIPBOARD => {
                        let copy_key = srv_rd.read_u8().await.unwrap();
                        assert_eq!(copy_key, 0);
                        observed.push(("get".to_owned(), String::new()));
                        let orig = b"user-clipboard";
                        let mut msg = vec![DEVICE_MSG_CLIPBOARD];
                        msg.extend_from_slice(&0i64.to_be_bytes());
                        msg.extend_from_slice(&(orig.len() as u32).to_be_bytes());
                        msg.extend_from_slice(orig);
                        srv_wr.write_all(&msg).await.unwrap();
                    }
                    TYPE_SET_CLIPBOARD => {
                        let seq = srv_rd.read_i64().await.unwrap();
                        let paste = srv_rd.read_u8().await.unwrap();
                        assert_eq!(paste, 0);
                        let len = srv_rd.read_u32().await.unwrap() as usize;
                        let mut buf = vec![0u8; len];
                        srv_rd.read_exact(&mut buf).await.unwrap();
                        let txt = String::from_utf8(buf).unwrap();
                        observed.push((format!("set:{seq}"), txt));
                        let mut ack = vec![DEVICE_MSG_ACK_CLIPBOARD];
                        ack.extend_from_slice(&seq.to_be_bytes());
                        srv_wr.write_all(&ack).await.unwrap();
                    }
                    TYPE_INJECT_KEYCODE => {
                        let action = srv_rd.read_u8().await.unwrap();
                        let kc = srv_rd.read_u32().await.unwrap();
                        let _repeat = srv_rd.read_u32().await.unwrap();
                        let _meta = srv_rd.read_u32().await.unwrap();
                        assert_eq!(kc, KEYCODE_PASTE);
                        observed.push((format!("key:{action}"), String::new()));
                    }
                    _ => break,
                }
            }
            observed
        });

        let geometry =
            GeometryTracker::new(crate::geometry::GeometrySnapshot::passthrough(480, 1056));
        let mut ex = ActionExecutor::with_options(ctrl, geometry, true);
        let ctrl_keepalive = ex.control_handle();
        ex.execute(&ComputerCommand::Text {
            text: "你好".to_owned(),
        })
        .unwrap();
        drop(ex);
        tokio::time::sleep(Duration::from_millis(900)).await;
        drop(ctrl_keepalive);
        let observed = server_task.await.unwrap();
        assert_eq!(
            observed,
            vec![
                ("get".to_owned(), String::new()),
                ("set:1".to_owned(), "你好".to_owned()),
                ("key:0".to_owned(), String::new()),
                ("key:1".to_owned(), String::new()),
                ("set:2".to_owned(), "user-clipboard".to_owned()),
            ]
        );
    }

    #[tokio::test]
    async fn ascii_text_uses_inject_text_without_touching_clipboard() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let client = tokio::net::TcpStream::connect(addr).await.unwrap();
        let (server, _) = listener.accept().await.unwrap();
        let (rd, wr) = client.into_split();
        let ctrl = ControlHandle::new(rd, wr, true);
        let (mut srv_rd, _srv_wr) = server.into_split();

        let server_task = tokio::spawn(async move {
            let mut observed = Vec::new();
            while let Ok(ty) = srv_rd.read_u8().await {
                match ty {
                    TYPE_INJECT_TEXT => {
                        let len = srv_rd.read_u32().await.unwrap() as usize;
                        let mut buf = vec![0u8; len];
                        srv_rd.read_exact(&mut buf).await.unwrap();
                        observed.push(("text".to_owned(), String::from_utf8(buf).unwrap()));
                    }
                    other => {
                        observed.push((format!("unexpected:{other}"), String::new()));
                        break;
                    }
                }
            }
            observed
        });

        let t = ctrl.type_text("hello PM", true).await.unwrap();
        assert!(t.total_ms < 500.0);
        drop(ctrl);
        let observed = tokio::time::timeout(Duration::from_secs(1), server_task)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(observed, vec![("text".to_owned(), "hello PM".to_owned())]);
    }

    #[tokio::test]
    async fn unicode_paste_proceeds_on_missing_acks_without_blocking_subsequent_keys() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let client = tokio::net::TcpStream::connect(addr).await.unwrap();
        let (server, _) = listener.accept().await.unwrap();
        let (rd, wr) = client.into_split();
        let ctrl = ControlHandle::new(rd, wr, true);
        let (mut srv_rd, _srv_wr) = server.into_split();

        // Simulates ColorOS / Sogou IME never sending DEVICE_MSG_CLIPBOARD or ACK_CLIPBOARD.
        let server_task = tokio::spawn(async move {
            let mut observed = Vec::new();
            while let Ok(ty) = srv_rd.read_u8().await {
                match ty {
                    TYPE_GET_CLIPBOARD => {
                        let _ = srv_rd.read_u8().await.unwrap();
                        observed.push("get".to_owned());
                    }
                    TYPE_SET_CLIPBOARD => {
                        let seq = srv_rd.read_i64().await.unwrap();
                        let _paste = srv_rd.read_u8().await.unwrap();
                        let len = srv_rd.read_u32().await.unwrap() as usize;
                        let mut buf = vec![0u8; len];
                        srv_rd.read_exact(&mut buf).await.unwrap();
                        observed.push(format!("set:{seq}:{}", String::from_utf8(buf).unwrap()));
                    }
                    TYPE_INJECT_KEYCODE => {
                        let action = srv_rd.read_u8().await.unwrap();
                        let kc = srv_rd.read_u32().await.unwrap();
                        let _repeat = srv_rd.read_u32().await.unwrap();
                        let _meta = srv_rd.read_u32().await.unwrap();
                        if action == 0 {
                            observed.push(format!("key:{kc}"));
                        }
                    }
                    _ => break,
                }
            }
            observed
        });

        let start = std::time::Instant::now();
        let timings = ctrl.type_text("适乐肤 PM乳", true).await.unwrap();
        ctrl.press_key_sync(66).await.unwrap();
        let elapsed = start.elapsed();
        assert!(!timings.get_clipboard_ok);
        assert!(!timings.set_clipboard_ack);
        assert!(
            timings.total_ms >= 380.0 && timings.total_ms < 650.0,
            "expected two 200ms ACK timeouts without blocking on restore, got {:.1}ms",
            timings.total_ms
        );
        assert!(
            elapsed < Duration::from_millis(700),
            "Enter key must not wait for clipboard restore: {elapsed:?}"
        );
        drop(ctrl);
        let observed = tokio::time::timeout(Duration::from_secs(1), server_task)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            observed,
            vec![
                "get".to_owned(),
                "set:1:适乐肤 PM乳".to_owned(),
                "key:279".to_owned(),
                "key:66".to_owned(),
            ]
        );
    }

    #[tokio::test]
    async fn unicode_paste_returns_before_background_clipboard_restore() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let client = tokio::net::TcpStream::connect(addr).await.unwrap();
        let (server, _) = listener.accept().await.unwrap();
        let (rd, wr) = client.into_split();
        let ctrl = ControlHandle::new(rd, wr, true);
        let (mut srv_rd, mut srv_wr) = server.into_split();

        let server_task = tokio::spawn(async move {
            let mut observed = Vec::new();
            while let Ok(ty) = srv_rd.read_u8().await {
                match ty {
                    TYPE_GET_CLIPBOARD => {
                        let _ = srv_rd.read_u8().await.unwrap();
                        observed.push("get".to_owned());
                        let orig = b"saved";
                        let mut msg = vec![DEVICE_MSG_CLIPBOARD];
                        msg.extend_from_slice(&0i64.to_be_bytes());
                        msg.extend_from_slice(&(orig.len() as u32).to_be_bytes());
                        msg.extend_from_slice(orig);
                        srv_wr.write_all(&msg).await.unwrap();
                    }
                    TYPE_SET_CLIPBOARD => {
                        let seq = srv_rd.read_i64().await.unwrap();
                        let _paste = srv_rd.read_u8().await.unwrap();
                        let len = srv_rd.read_u32().await.unwrap() as usize;
                        let mut buf = vec![0u8; len];
                        srv_rd.read_exact(&mut buf).await.unwrap();
                        observed.push(format!("set:{seq}:{}", String::from_utf8(buf).unwrap()));
                        let mut ack = vec![DEVICE_MSG_ACK_CLIPBOARD];
                        ack.extend_from_slice(&seq.to_be_bytes());
                        srv_wr.write_all(&ack).await.unwrap();
                    }
                    TYPE_INJECT_KEYCODE => {
                        let action = srv_rd.read_u8().await.unwrap();
                        let kc = srv_rd.read_u32().await.unwrap();
                        let _repeat = srv_rd.read_u32().await.unwrap();
                        let _meta = srv_rd.read_u32().await.unwrap();
                        if action == 0 {
                            observed.push(format!("key:{kc}"));
                        }
                    }
                    _ => break,
                }
            }
            observed
        });

        let timings = ctrl.type_text("你好", true).await.unwrap();
        assert!(timings.get_clipboard_ok);
        assert!(timings.set_clipboard_ack);
        assert!(
            timings.total_ms < 200.0,
            "paste should return before the 250ms background restore, got {:.1}ms",
            timings.total_ms
        );
        tokio::time::sleep(Duration::from_millis(450)).await;
        drop(ctrl);
        let observed = tokio::time::timeout(Duration::from_secs(1), server_task)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            observed,
            vec![
                "get".to_owned(),
                "set:1:你好".to_owned(),
                "key:279".to_owned(),
                "set:2:saved".to_owned(),
            ]
        );
    }

    #[tokio::test]
    async fn control_writer_exits_after_external_drop_idle_and_after_async_restore() {
        for with_unicode_paste in [false, true] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            let client = tokio::net::TcpStream::connect(addr).await.unwrap();
            let (server, _) = listener.accept().await.unwrap();
            let (rd, wr) = client.into_split();
            let ctrl = ControlHandle::new(rd, wr, true);
            let weak = ctrl.downgrade();
            let (mut srv_rd, mut srv_wr) = server.into_split();

            let eof_task = tokio::spawn(async move {
                loop {
                    let mut ty = [0u8; 1];
                    if srv_rd.read_exact(&mut ty).await.is_err() {
                        return true;
                    }
                    match ty[0] {
                        TYPE_GET_CLIPBOARD => {
                            let _ = srv_rd.read_u8().await;
                            let orig = b"clip";
                            let mut msg = vec![DEVICE_MSG_CLIPBOARD];
                            msg.extend_from_slice(&0i64.to_be_bytes());
                            msg.extend_from_slice(&(orig.len() as u32).to_be_bytes());
                            msg.extend_from_slice(orig);
                            let _ = srv_wr.write_all(&msg).await;
                        }
                        TYPE_SET_CLIPBOARD => {
                            let seq = srv_rd.read_i64().await.unwrap();
                            let _ = srv_rd.read_u8().await;
                            let len = srv_rd.read_u32().await.unwrap() as usize;
                            let mut buf = vec![0u8; len];
                            let _ = srv_rd.read_exact(&mut buf).await;
                            let mut ack = vec![DEVICE_MSG_ACK_CLIPBOARD];
                            ack.extend_from_slice(&seq.to_be_bytes());
                            let _ = srv_wr.write_all(&ack).await;
                        }
                        TYPE_INJECT_KEYCODE => {
                            let mut rest = [0u8; 13];
                            let _ = srv_rd.read_exact(&mut rest).await;
                        }
                        _ => {}
                    }
                }
            });

            if with_unicode_paste {
                ctrl.type_text("你好", true).await.unwrap();
            }
            drop(ctrl);

            tokio::time::timeout(Duration::from_secs(2), async {
                while weak.tx.upgrade().is_some() {
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            })
            .await
            .expect("writer task did not exit after external ControlHandle drop");

            let saw_eof = tokio::time::timeout(Duration::from_secs(1), eof_task)
                .await
                .expect("server did not observe control socket EOF")
                .unwrap();
            assert!(saw_eof);
        }
    }
}

#[cfg(test)]
mod action_executor_tests {
    use super::*;

    #[tokio::test]
    async fn right_click_injects_long_press_and_scroll_honors_explicit_coords() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let client = tokio::net::TcpStream::connect(addr).await.unwrap();
        let (server, _) = listener.accept().await.unwrap();
        let (rd, wr) = client.into_split();
        let ctrl = ControlHandle::new(rd, wr, true);
        let (mut srv_rd, _srv_wr) = server.into_split();

        let server_task = tokio::spawn(async move {
            let mut touches: Vec<(std::time::Instant, u8, u32, u32, u16, u16)> = Vec::new();
            while let Ok(ty) = srv_rd.read_u8().await {
                assert_eq!(ty, TYPE_INJECT_TOUCH_EVENT);
                let action = srv_rd.read_u8().await.unwrap();
                let _pointer = srv_rd.read_i64().await.unwrap();
                let x = srv_rd.read_u32().await.unwrap();
                let y = srv_rd.read_u32().await.unwrap();
                let w = srv_rd.read_u16().await.unwrap();
                let h = srv_rd.read_u16().await.unwrap();
                let _pressure = srv_rd.read_u16().await.unwrap();
                let mut rest = [0u8; 8];
                srv_rd.read_exact(&mut rest).await.unwrap();
                touches.push((std::time::Instant::now(), action, x, y, w, h));
            }
            touches
        });

        let geometry =
            GeometryTracker::new(crate::geometry::GeometrySnapshot::passthrough(480, 1056));
        let mut ex = ActionExecutor::new(ctrl, geometry);
        let keepalive = ex.control_handle();
        let abs = |v: f64| Coord::Absolute { absolute: v };

        ex.execute(&ComputerCommand::Move {
            x: abs(10.0),
            y: abs(20.0),
        })
        .unwrap();
        ex.execute(&ComputerCommand::Scroll {
            dx: Some(abs(0.0)),
            dy: Some(abs(200.0)),
            x: Some(abs(120.0)),
            y: Some(abs(800.0)),
        })
        .unwrap();

        let right_start = std::time::Instant::now();
        ex.execute(&ComputerCommand::Click {
            button: Some("right".to_owned()),
            x: Some(abs(300.0)),
            y: Some(abs(400.0)),
        })
        .unwrap();

        tokio::time::sleep(Duration::from_millis(850)).await;
        ex.execute(&ComputerCommand::Click {
            button: Some("left".to_owned()),
            x: None,
            y: None,
        })
        .unwrap();

        tokio::time::sleep(Duration::from_millis(50)).await;
        drop(ex);
        drop(keepalive);
        let touches = tokio::time::timeout(Duration::from_secs(2), server_task)
            .await
            .unwrap()
            .unwrap();

        assert_eq!(
            touches.len(),
            15,
            "11 scroll + 2 long-press + 2 tap: {touches:?}"
        );
        // Scroll must start at explicit (120, 800), not stale cursor (10, 20).
        assert_eq!(
            (touches[0].1, touches[0].2, touches[0].3),
            (ACTION_DOWN, 120, 800)
        );
        assert_eq!(
            (touches[10].1, touches[10].2, touches[10].3),
            (ACTION_UP, 120, 600)
        );
        // Right-click must hold for >=600ms between DOWN and UP at (300, 400).
        let (down_t, down_a, dx, dy, _, _) = touches[11];
        let (up_t, up_a, ux, uy, _, _) = touches[12];
        assert_eq!((down_a, dx, dy), (ACTION_DOWN, 300, 400));
        assert_eq!((up_a, ux, uy), (ACTION_UP, 300, 400));
        assert!(
            up_t.duration_since(down_t) >= Duration::from_millis(600)
                && up_t.duration_since(right_start) >= Duration::from_millis(600),
            "right-click must map to long-press, got {:?}",
            up_t.duration_since(down_t)
        );
        // Subsequent cursor click reuses clamped right-click position.
        assert_eq!(
            (touches[13].1, touches[13].2, touches[13].3),
            (ACTION_DOWN, 300, 400)
        );
        assert_eq!(
            (touches[14].1, touches[14].2, touches[14].3),
            (ACTION_UP, 300, 400)
        );
    }

    #[tokio::test]
    async fn hold_hotkey_and_unknown_keys_track_modifiers_and_emit_exact_packets() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let client = tokio::net::TcpStream::connect(addr).await.unwrap();
        let (server, _) = listener.accept().await.unwrap();
        let (rd, wr) = client.into_split();
        let ctrl = ControlHandle::new(rd, wr, true);
        let (mut srv_rd, _srv_wr) = server.into_split();

        let server_task = tokio::spawn(async move {
            let mut keys = Vec::new();
            while let Ok(ty) = srv_rd.read_u8().await {
                assert_eq!(ty, TYPE_INJECT_KEYCODE);
                let action = srv_rd.read_u8().await.unwrap();
                let keycode = srv_rd.read_u32().await.unwrap();
                let repeat = srv_rd.read_u32().await.unwrap();
                let meta = srv_rd.read_u32().await.unwrap();
                assert_eq!(repeat, 0);
                keys.push((action, keycode, meta));
            }
            keys
        });

        let geometry =
            GeometryTracker::new(crate::geometry::GeometrySnapshot::passthrough(480, 1056));
        let mut ex = ActionExecutor::new(ctrl, geometry);
        let keepalive = ex.control_handle();

        let hold = |k: &str| ComputerCommand::Hold {
            key: Some(k.to_owned()),
            button: None,
            x: None,
            y: None,
        };
        let release = |k: Option<&str>| ComputerCommand::Release {
            key: k.map(str::to_owned),
            button: None,
        };
        let hotkey = |n: &str| ComputerCommand::Hotkey { name: n.to_owned() };

        assert_eq!(ex.held_modifiers(), Vec::<String>::new());
        ex.execute(&hold("LEFT_CTRL")).unwrap();
        assert_eq!(ex.held_modifiers(), vec!["ctrl".to_owned()]);
        assert_eq!(
            ex.execute(&hold("ctrl")),
            Err("invalid_modifier_transition".to_owned())
        );
        assert_eq!(
            ex.execute(&release(Some("shift"))),
            Err("invalid_modifier_transition".to_owned())
        );
        assert_eq!(
            ex.execute(&hotkey("nonexistent")),
            Err("unsupported_hotkey".to_owned())
        );
        assert_eq!(
            ex.execute(&ComputerCommand::Press {
                key: Some("f13".to_owned()),
                name: None,
                character: None,
            }),
            Err("unsupported_hotkey".to_owned())
        );

        ex.execute(&hotkey("select_all")).unwrap();
        ex.execute(&hotkey("copy")).unwrap();
        ex.execute(&hotkey("paste")).unwrap();
        ex.execute(&hotkey("undo")).unwrap();
        ex.execute(&release(Some("ctrl"))).unwrap();
        assert_eq!(ex.held_modifiers(), Vec::<String>::new());
        assert_eq!(
            ex.execute(&ComputerCommand::Press {
                key: Some("f13".to_owned()),
                name: None,
                character: None,
            }),
            Err("unsupported_key".to_owned())
        );
        ex.execute(&hotkey("redo")).unwrap();

        ex.execute(&hold("Alt")).unwrap();
        ex.execute(&hold("Command")).unwrap();
        assert_eq!(
            ex.held_modifiers(),
            vec!["option".to_owned(), "cmd".to_owned()]
        );
        ex.execute(&release(None)).unwrap();
        assert_eq!(ex.held_modifiers(), Vec::<String>::new());

        // Expired virtual holds are pruned instead of sticking forever.
        ex.execute(&hold("shift")).unwrap();
        ex.modifiers_held_since =
            Some(Instant::now() - MODIFIER_HOLD_TIMEOUT - Duration::from_millis(1));
        assert_eq!(
            ex.execute(&hotkey("copy")),
            Err("modifier_hold_expired".to_owned())
        );
        assert_eq!(ex.held_modifiers(), Vec::<String>::new());

        tokio::time::sleep(Duration::from_millis(30)).await;
        drop(ex);
        drop(keepalive);
        let keys = tokio::time::timeout(Duration::from_secs(2), server_task)
            .await
            .unwrap()
            .unwrap();
        let expected_flat: Vec<(u8, u32, u32)> = [
            (KEYCODE_A, META_CTRL_ON),
            (KEYCODE_C, META_CTRL_ON),
            (KEYCODE_V, META_CTRL_ON),
            (KEYCODE_Z, META_CTRL_ON),
            (KEYCODE_Z, META_CTRL_ON | META_SHIFT_ON),
        ]
        .into_iter()
        .flat_map(|(kc, meta)| [(ACTION_DOWN, kc, meta), (ACTION_UP, kc, meta)])
        .collect();
        assert_eq!(keys, expected_flat);
    }

    #[tokio::test]
    async fn copy_hotkey_cancels_pending_unicode_clipboard_restore() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let client = tokio::net::TcpStream::connect(addr).await.unwrap();
        let (server, _) = listener.accept().await.unwrap();
        let (rd, wr) = client.into_split();
        let ctrl = ControlHandle::new(rd, wr, true);
        let (mut srv_rd, mut srv_wr) = server.into_split();

        let server_task = tokio::spawn(async move {
            let mut observed = Vec::new();
            while let Ok(ty) = srv_rd.read_u8().await {
                match ty {
                    TYPE_GET_CLIPBOARD => {
                        let _ = srv_rd.read_u8().await.unwrap();
                        let orig = b"before-paste";
                        let mut msg = vec![DEVICE_MSG_CLIPBOARD];
                        msg.extend_from_slice(&0i64.to_be_bytes());
                        msg.extend_from_slice(&(orig.len() as u32).to_be_bytes());
                        msg.extend_from_slice(orig);
                        srv_wr.write_all(&msg).await.unwrap();
                    }
                    TYPE_SET_CLIPBOARD => {
                        let seq = srv_rd.read_i64().await.unwrap();
                        let _paste = srv_rd.read_u8().await.unwrap();
                        let len = srv_rd.read_u32().await.unwrap() as usize;
                        let mut buf = vec![0u8; len];
                        srv_rd.read_exact(&mut buf).await.unwrap();
                        observed.push(format!("set:{seq}:{}", String::from_utf8(buf).unwrap()));
                        let mut ack = vec![DEVICE_MSG_ACK_CLIPBOARD];
                        ack.extend_from_slice(&seq.to_be_bytes());
                        srv_wr.write_all(&ack).await.unwrap();
                    }
                    TYPE_INJECT_KEYCODE => {
                        let action = srv_rd.read_u8().await.unwrap();
                        let kc = srv_rd.read_u32().await.unwrap();
                        let _repeat = srv_rd.read_u32().await.unwrap();
                        let meta = srv_rd.read_u32().await.unwrap();
                        if action == ACTION_DOWN {
                            observed.push(format!("key:{kc}:{meta}"));
                        }
                    }
                    other => observed.push(format!("other:{other}")),
                }
            }
            observed
        });

        let geometry =
            GeometryTracker::new(crate::geometry::GeometrySnapshot::passthrough(480, 1056));
        let mut ex = ActionExecutor::with_options(ctrl, geometry, true);
        let keepalive = ex.control_handle();
        ex.execute(&ComputerCommand::Text {
            text: "你好".to_owned(),
        })
        .unwrap();
        // Copy before the 250ms background restore fires: the newly copied text must not
        // be overwritten by the stale pre-paste snapshot.
        tokio::time::sleep(Duration::from_millis(60)).await;
        ex.execute(&ComputerCommand::Hotkey {
            name: "copy".to_owned(),
        })
        .unwrap();
        tokio::time::sleep(Duration::from_millis(450)).await;
        drop(ex);
        drop(keepalive);
        let observed = tokio::time::timeout(Duration::from_secs(2), server_task)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            observed,
            vec![
                "set:1:你好".to_owned(),
                format!("key:{KEYCODE_PASTE}:0"),
                format!("key:{KEYCODE_C}:{META_CTRL_ON}"),
            ]
        );
    }
}
