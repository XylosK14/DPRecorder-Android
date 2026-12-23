//! 安卓的「游玩 / 预览」窗口：把 macroquad 的 GL 窗口放进一个**独立进程**的 Activity。
//!
//! 桌面版是 `preview_play` / `preview_chart` 各起一个 `current_exe()` 子进程，那个子进程里
//! macroquad 自己建窗口。安卓没法这么干：Tauri 的 Activity 里只有 WebView，没有可用的
//! Surface，而且厂商 GPU 驱动在「exec 出来的进程里 eglGetDisplay」会卡死（实测）。
//!
//! 所以这里的做法是：
//! 1. 主进程（WebView 那个）通过 JNI 起 [`PLAY_ACTIVITY`]，把渲染参数以 JSON 塞进 Intent；
//! 2. 那个 Activity 声明在 `:play` 进程里（见 `AndroidManifest.xml` 的 `android:process`），
//!    进程互不影响 —— 玩崩了主界面也还在；
//! 3. Activity 建好 SurfaceView 后调 [`PlayBridge`] 的 native（就是本文件里的 `start`），
//!    Rust 侧把参数放好；随后 miniquad 的 JNI 入口 `activityOnCreate` 会调 `quad_main`
//!    （见 `android_shims::quad_main`），由 [`run_pending`] 在这个进程里跑 `preview::main`，
//!    窗口用 Activity 交给 miniquad 的那个 Surface —— 全屏、宽高比由 Surface 实际尺寸决定。
//!
//! 参数格式（`start` 收的那个字符串）：
//! ```json
//! { "mode": "play" | "preview", "params": { …RenderParams… } }
//! ```

#![cfg(target_os = "android")]

use anyhow::{Context, Result};
use std::sync::{Mutex, OnceLock};

/// 渲染参数放这里，等 `quad_main` 来取（同一个进程、同一个 UI 线程，只用一次）。
fn slot() -> &'static Mutex<Option<String>> {
    static SLOT: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

/// Java 侧要起的 Activity（`:play` 进程）。
const PLAY_ACTIVITY: &str = "com.daogemm.dpr.PlayActivity";

/// 主进程：起 `:play` 进程的 Activity，把参数带过去。
///
/// `mode` 是 `"play"`（交互游玩）或 `"preview"`（AUTOPLAY 预览）。
pub fn start(params: &serde_json::Value, mode: &str) -> Result<()> {
    let request = serde_json::json!({ "mode": mode, "params": params });
    let request = request.to_string();

    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }
        .context("拿不到 JavaVM")?;
    let mut env = vm.attach_current_thread().context("attach 线程失败")?;

    let activity = unsafe { jni::objects::JObject::from_raw(ctx.context().cast()) };
    let intent_class = env
        .find_class("android/content/Intent")
        .context("找不到 android.content.Intent")?;
    let intent = env
        .new_object(intent_class, "()V", &[])
        .context("创建 Intent 失败")?;

    // 用 `setClassName(包名, 类名)` 而不是 Class.forName：native 线程里 FindClass 找不到
    // 应用自己的类（它按调用方的 class loader 找），但按名字交给系统就没这个问题。
    let package = env
        .call_method(&activity, "getPackageName", "()Ljava/lang/String;", &[])
        .and_then(|v| v.l())
        .context("取包名失败")?;
    let class_name = env.new_string(PLAY_ACTIVITY)?;
    env.call_method(
        &intent,
        "setClassName",
        "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
        &[
            jni::objects::JValue::Object(&package),
            jni::objects::JValue::Object(&jni::objects::JObject::from(class_name)),
        ],
    )
    .context("setClassName 失败")?;

    let key = env.new_string("params")?;
    let value = env.new_string(&request)?;
    env.call_method(
        &intent,
        "putExtra",
        "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
        &[
            jni::objects::JValue::Object(&jni::objects::JObject::from(key)),
            jni::objects::JValue::Object(&jni::objects::JObject::from(value)),
        ],
    )
    .context("putExtra 失败")?;

    // FLAG_ACTIVITY_NEW_TASK：从非 Activity 的 Context 起 Activity 必须带这一位。
    env.call_method(
        &intent,
        "addFlags",
        "(I)Landroid/content/Intent;",
        &[jni::objects::JValue::Int(0x1000_0000)],
    )
    .context("addFlags 失败")?;
    env.call_method(
        &activity,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[jni::objects::JValue::Object(&intent)],
    )
    .context("startActivity 失败")?;
    Ok(())
}

/// `com.daogemm.dpr.PlayBridge.start(json)` 的实现（Java 侧在 `activityOnCreate` 之前调）。
#[no_mangle]
pub extern "system" fn Java_com_daogemm_dpr_PlayBridge_start(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    json: jni::objects::JString,
) {
    let request: String = match env.get_string(&json) {
        Ok(it) => it.into(),
        Err(err) => {
            crate::trace_cli(&format!("play: params 读取失败 {err}"));
            return;
        }
    };
    crate::trace_cli(&format!("play: params len={}", request.len()));
    if let Ok(mut slot) = slot().lock() {
        *slot = Some(request);
    }
}

/// `quad_main()`（miniquad 的 JNI 入口）里调用：有请求就开窗口跑，没有就什么都不做。
///
/// 运行的是**本进程自己的**事件循环：`macroquad::Window::from_config` 只是把循环甩到内部
/// 线程上就返回，所以这里不会阻塞 UI 线程。
pub fn run_pending() {
    let Some(request) = slot().lock().ok().and_then(|mut it| it.take()) else {
        return;
    };
    crate::trace_cli("play: quad_main");
    if let Err(err) = run(&request) {
        crate::trace_cli(&format!("play: 启动失败 {}", crate::common::error_chain(&err)));
    }
}

fn run(request: &str) -> Result<()> {
    let value: serde_json::Value = serde_json::from_str(request)?;
    let mode = value["mode"].as_str().unwrap_or("play").to_owned();
    let params = value["params"].to_string();

    crate::prepare_android_app()?;
    crate::inline_render::prepare_params(params);
    crate::trace_cli(&format!("play: mode={mode} 准备就绪"));

    let autoplay = mode == "preview";
    // 与桌面版 `preview` / `play` 角色一致；`false` 表示参数来自 inline 槽位而不是 stdin。
    let future = async move {
        if let Err(err) = crate::preview::main(false, false, autoplay).await {
            let msg = crate::common::error_chain(&err);
            crate::trace_cli(&format!("play: preview 失败 {msg}"));
            crate::console!(error, "[窗口] 打开失败：{msg}");
        }
        crate::exit_program(0);
    };
    // 非 headless：窗口就是 Activity 交给 miniquad 的那个 Surface（全屏、实际尺寸）。
    macroquad::Window::from_config(crate::build_conf(false), future);
    Ok(())
}
