use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum IPCEvent {
    Loading,
    Mixing,
    MixingSfx(u64),
    Sfx,
    RenderFrame(u64),
    Frame,
    Paused,
    Resumed,
    Done(f64),
}

pub mod client {
    use serde::Serialize;
    use std::sync::OnceLock;
    use std::sync::Mutex;

    /// 安卓在主进程里直接渲染（不再 exec 子进程），IPC 消息改走内存通道。
    /// 桌面 / 命令行子进程没有设置 sink，仍然走 stdout。
    static SINK: OnceLock<Mutex<Option<tokio::sync::mpsc::UnboundedSender<String>>>> = OnceLock::new();

    pub fn set_sink(tx: tokio::sync::mpsc::UnboundedSender<String>) {
        let slot = SINK.get_or_init(|| Mutex::new(None));
        *slot.lock().unwrap() = Some(tx);
    }

    pub fn clear_sink() {
        if let Some(slot) = SINK.get() {
            if let Ok(mut guard) = slot.lock() {
                *guard = None;
            }
        }
    }

    pub fn send<T: Serialize>(value: T) {
        let line = serde_json::to_string(&value).unwrap();
        if let Some(slot) = SINK.get() {
            if let Ok(guard) = slot.lock() {
                if let Some(tx) = guard.as_ref() {
                    let _ = tx.send(line);
                    return;
                }
            }
        }
        println!("{line}");
    }
}
