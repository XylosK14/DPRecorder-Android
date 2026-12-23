fn main() {
    let lib_path = format!(
        "{}/static-lib/{}",
        std::env::var("CARGO_MANIFEST_DIR").unwrap(),
        std::env::var("TARGET").unwrap()
    );
    println!("cargo:rustc-link-search={lib_path}");
    println!("cargo:rustc-link-lib=z");
    println!("cargo:rerun-if-changed={lib_path}");

    // 渲染入口是一大串 async fn（`render_main` 等），debug 构建的状态机很大；
    // Windows 默认主线程栈只有 1 MB，轮询时会把栈顶爆掉（0xC00000FD / has overflowed its stack）。
    // 把主线程栈预留放大到 16 MB，其它进程不受影响。
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-arg-bins=/STACK:16777216");
    }

    // 安卓上 `assets/` 不在文件系统里（它在 APK 内），这里把仓库根的 assets/
    // 整棵目录编进 .so，首次运行时再落到「程序目录」下（见 lib.rs::materialize_assets）。
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = std::path::Path::new(&manifest).join("../../assets");
    println!("cargo:rerun-if-changed={}", root.display());

    let mut table = String::from("pub static ASSETS: &[(&str, &[u8])] = &[\n");
    if root.is_dir() {
        collect(&root, &root, &mut table);
    }
    table.push_str("];\n");

    let out = std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("assets_embed.rs");
    std::fs::write(out, table).unwrap();

    // 安卓：MediaCodec（sasa 的 oboe 后端）与 libandroid 的 API 探测符号要显式带上，
    // 否则 bin / lib 链接时会报 undefined symbol: AMediaCodec_* / android_get_device_api_level。
    let target = std::env::var("TARGET").unwrap();
    if target.contains("android") {
        println!("cargo:rustc-link-lib=dylib=mediandk");
        println!("cargo:rustc-link-lib=dylib=android");
    }

    tauri_build::build();
}

fn collect(root: &std::path::Path, dir: &std::path::Path, out: &mut String) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(root, &path, out);
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            out.push_str(&format!(
                "    ({:?}, include_bytes!({:?})),\n",
                rel,
                path.to_string_lossy()
            ));
        }
    }
}
