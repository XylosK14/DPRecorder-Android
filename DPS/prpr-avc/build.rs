use std::path::Path;

fn main() {
    let target = std::env::var("TARGET").unwrap();

    // 安卓：FFmpeg 是按 aarch64-linux-android 交叉编译出来的静态库，统一平铺在一个目录里，
    // 没有仓库约定的 `static-lib/<TARGET>/` 结构，这里直接按目录找。
    if target.contains("android") {
        let libs_dir = std::env::var("PRPR_AVC_LIBS_ANDROID").unwrap_or_else(|_| {
            format!("{}/ffbuild/out/ffmpeg/lib", std::env::var("HOME").unwrap())
        });
        println!("cargo:rustc-link-search=native={libs_dir}");
        // 链接顺序：调用方在前、被调用方在后
        for lib in ["avformat", "avcodec", "swscale", "swresample", "avutil", "x264"] {
            println!("cargo:rustc-link-lib=static={lib}");
        }
        for lib in ["z", "m", "log"] {
            println!("cargo:rustc-link-lib=dylib={lib}");
        }
        println!("cargo:rerun-if-changed={libs_dir}");
        println!("cargo:rerun-if-env-changed=PRPR_AVC_LIBS_ANDROID");
        return;
    }

    let libs_dir = std::env::var("PRPR_AVC_LIBS")
        .unwrap_or_else(|_| format!("{}/static-lib", std::env::var("CARGO_MANIFEST_DIR").unwrap()));
    let libs_path = Path::new(&libs_dir).join(&target);
    let libs_path = libs_path.display();
    println!("cargo:rustc-link-search={libs_path}");
    println!("cargo:rustc-link-lib=z");
    println!("cargo:rerun-if-changed={libs_path}");
}
