//! 手机上没有「拖放」：点一下调系统文件选择器，拿回来的是 `content://` URI。
//! 后端的 `parse_chart` / `fs_from_file` 只认真实路径，所以这里用 JNI 走一遍
//! `ContentResolver.openInputStream(uri)`，把流拷到 `tmp/import/` 下再交给上层。
//!
//! 不走「Kotlin 写个方法让 Rust 调」那条路：release 开了 R8，按名字反射调用不可靠。

use std::io::Write;
use std::path::PathBuf;

use anyhow::{anyhow, bail, Context, Result};
use jni::objects::{JObject, JString, JValue};
use jni::sys::jobject;
use jni::JNIEnv;

use crate::common;

/// 一次读多少字节（`InputStream.read(byte[])` 的缓冲区大小）。
const CHUNK: usize = 8192;

/// 把 `content://` URI（也接受 `file://` 与普通路径）落到本地文件，返回绝对路径。
pub fn import_uri(uri: &str) -> Result<PathBuf> {
    if let Some(path) = uri.strip_prefix("file://") {
        let path = PathBuf::from(path);
        if path.exists() {
            return Ok(path);
        }
    }
    if uri.starts_with('/') {
        let path = PathBuf::from(uri);
        if path.exists() {
            return Ok(path);
        }
    }

    // 落在「外部私有目录」(/storage/emulated/0/Android/data/<包名>/files/import)，
    // 这样用文件管理器/电脑 USB 就能看到导入的谱面，不是只有 root 才进得去的内部目录。
    let dir = external_import_dir()
        .or_else(|| {
            common::exe_dir()
                .ok_or_else(|| anyhow!("拿不到应用目录"))
                .map(|dir| dir.join("tmp").join("import"))
                .ok()
        })
        .ok_or_else(|| anyhow!("拿不到可写目录"))?;
    std::fs::create_dir_all(&dir).with_context(|| format!("创建导入目录失败：{}", dir.display()))?;

    let name = file_name_of(uri, &dir);
    let out_path = dir.join(name);

    let bytes = read_stream(uri)?;
    if bytes.is_empty() {
        bail!("读取文件内容为空：{uri}");
    }
    let mut file = std::fs::File::create(&out_path)
        .with_context(|| format!("写入导入文件失败：{}", out_path.display()))?;
    file.write_all(&bytes)?;

    Ok(out_path)
}

/// 从 URI 里猜一个带扩展名的文件名；猜不到就用时间戳。
fn file_name_of(uri: &str, _dir: &std::path::Path) -> String {
    let tail = uri.rsplit('/').next().unwrap_or_default();
    let decoded = percent_decode(tail);
    let has_ext = decoded
        .rsplit('/')
        .next()
        .and_then(|s| s.rsplit_once('.'))
        .map(|(_, ext)| ext.len() >= 1 && ext.len() <= 5)
        .unwrap_or(false);
    let cleaned: String = decoded
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect();
    if cleaned.is_empty() {
        return format!("import_{}.bin", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0));
    }
    if has_ext { cleaned } else { format!("{cleaned}.pez") }
}

/// 最小 percent-decode（只处理 %XX，够文件名用）。
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v as char);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

/// 外部私有目录 `<external-files>/import`；拿不到就返回 None 走内部目录兜底。
pub fn external_root() -> Option<PathBuf> {
    if let Some(dir) = external_root_jni() {
        if dir.is_dir() || std::fs::create_dir_all(&dir).is_ok() {
            return Some(dir);
        }
    }
    // 兜底：JNI 任何一步失败（异常挂起、null 等）就直接拼标准外部路径。
    // 包名固定 com.daogemm.dpr，主用户目录是 /storage/emulated/0。
    let fallback = PathBuf::from("/storage/emulated/0/Android/data/com.daogemm.dpr/files");
    if std::fs::create_dir_all(&fallback).is_ok() {
        Some(fallback)
    } else {
        None
    }
}

fn external_root_jni() -> Option<PathBuf> {
    // exec 出来的渲染子进程没有 JVM，`ndk_context::android_context()` 会直接 panic
    // （"android context was not initialized"），必须先兜住。
    let result = std::panic::catch_unwind(|| {
        let ctx = ndk_context::android_context();
        let vm = unsafe { jni::JavaVM::from_raw(ctx.vm() as *mut jni::sys::JavaVM) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let context = unsafe { JObject::from_raw(ctx.context() as jobject) };
        if context.is_null() {
            return None;
        }
        // getExternalFilesDir(null) -> File
        let file = env
            .call_method(
                &context,
                "getExternalFilesDir",
                "(Ljava/lang/String;)Ljava/io/File;",
                &[JValue::Object(&JObject::null())],
            ).ok()?
            .l().ok()?;
        if file.is_null() {
            return None;
        }
        let path = env
            .call_method(&file, "getAbsolutePath", "()Ljava/lang/String;", &[]).ok()?
            .l().ok()?;
        let path: String = env.get_string(&JString::from(path)).ok()?.into();
        Some(PathBuf::from(path))
    });
    // JNI 调用中途抛异常会让后续调用全部失败，这里统一清掉挂起的异常
    if let Ok(inner) = &result {
        if inner.is_none() {
            if let Ok(ctx) = std::panic::catch_unwind(ndk_context::android_context) {
                if let Ok(vm) = unsafe { jni::JavaVM::from_raw(ctx.vm() as *mut jni::sys::JavaVM) } {
                    if let Ok(mut env) = vm.attach_current_thread() {
                        let _ = env.exception_clear();
                    }
                }
            }
        }
    }
    result.ok().flatten()
}

fn external_import_dir() -> Option<PathBuf> {
    external_root().map(|dir| dir.join("import"))
}

fn read_stream(uri: &str) -> Result<Vec<u8>> {
    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm() as *mut jni::sys::JavaVM) }
        .map_err(|e| anyhow!("拿不到 JavaVM：{e}"))?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|e| anyhow!("attach 到 JVM 失败：{e}"))?;

    let resolver = content_resolver(&mut env, ctx.context() as jobject)?;
    let uri_obj = parse_uri(&mut env, uri)?;
    let stream = match env.call_method(
        &resolver,
        "openInputStream",
        "(Landroid/net/Uri;)Ljava/io/InputStream;",
        &[JValue::Object(&uri_obj)],
    ) {
        Ok(v) => v.l().map_err(|e| anyhow!("openInputStream 返回值异常：{e}"))?,
        Err(e) => {
            env.exception_clear().ok();
            bail!("系统打不开这个文件（可能没有读权限）：{e}");
        }
    };
    if stream.is_null() {
        bail!("系统返回了空的输入流：{uri}");
    }

    let mut out = Vec::new();
    let mut buf = env.new_byte_array(CHUNK as i32)?;
    loop {
        let read = env
            .call_method(&stream, "read", "([B)I", &[JValue::Object(&buf)])
            .and_then(|v| v.i())
            .map_err(|e| anyhow!("读取输入流出错：{e}"))?;
        if read < 0 {
            break;
        }
        if read == 0 {
            continue;
        }
        let mut chunk = vec![0i8; read as usize];
        env.get_byte_array_region(&buf, 0, &mut chunk)
            .map_err(|e| anyhow!("读取字节数组失败：{e}"))?;
        out.extend(chunk.iter().map(|v| *v as u8));
    }

    let _ = env.call_method(&stream, "close", "()V", &[]);
    Ok(out)
}

fn content_resolver<'a>(env: &mut JNIEnv<'a>, context: jobject) -> Result<JObject<'a>> {
    if context.is_null() {
        bail!("拿不到 Android Context（ndk-context 未初始化）");
    }
    let ctx = unsafe { JObject::from_raw(context) };
    env.call_method(&ctx, "getContentResolver", "()Landroid/content/ContentResolver;", &[])
        .and_then(|v| v.l())
        .map_err(|e| anyhow!("getContentResolver 失败：{e}"))
}

fn parse_uri<'a>(env: &mut JNIEnv<'a>, uri: &str) -> Result<JObject<'a>> {
    let s: JString = env.new_string(uri)?;
    env.call_static_method(
        "android/net/Uri",
        "parse",
        "(Ljava/lang/String;)Landroid/net/Uri;",
        &[JValue::Object(&s)],
    )
    .and_then(|v| v.l())
    .map_err(|e| anyhow!("Uri.parse 失败：{e}"))
}
