# 安卓（arm64）交叉编译指南

本文记录把 DPRecorder 编成 Android APK 的完整流程。整套链路在 **Linux x86_64** 上验证通过（4 核 8GB 也能编，见「内存」一节）。

## 1. 环境要求

| 组件 | 版本 / 说明 |
| --- | --- |
| Rust | `nightly-2026-01-01`（edition 2024，稳定版 1.82 编不了） |
| target | `aarch64-linux-android` |
| JDK | 17 |
| Android SDK | platform 36、build-tools 36.0.0 |
| NDK | `27.0.12077973`（linker 用 `aarch64-linux-android26-clang`） |
| Node | 20 + pnpm |
| FFmpeg | 需要 **aarch64 静态库**（含 libx264），以及 aarch64 的 `ffmpeg` / `ffprobe` 可执行文件 |

```bash
export JAVA_HOME=/path/to/jdk-17
export ANDROID_HOME=$HOME/android-sdk
export NDK_HOME=$ANDROID_HOME/ndk/27.0.12077973
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android26-clang
export PRPR_AVC_LIBS_ANDROID=/path/to/ffmpeg-aarch64/lib   # 含 libavcodec.a 等
export RUSTUP_TOOLCHAIN=nightly-2026-01-01
```

FFmpeg 静态库放到 `DPS/prpr-avc/static-lib/aarch64-linux-android/*.a`，或用上面的
`PRPR_AVC_LIBS_ANDROID` 指向外部目录。**库里必须有 libx264.a**：安卓没有桌面端的硬件编码器，
编码器固定走 libx264。

## 2. 依赖替换（必须保留）

上游 `Cargo.lock` 指向几个 `github.com/2278535805/*` 的私有 fork，公开环境拉不到。本 fork 统一改用公开上游：

- `macroquad` / `sasa` → `https://github.com/Mivik/prpr-macroquad`、`https://github.com/Mivik/sasa`；
- `miniquad` → 仓库内 `third_party/miniquad`（根 `Cargo.toml` 用
  `[patch."https://github.com/Mivik/prpr-miniquad.git"]` 覆盖）。

`third_party/miniquad` 里有一处**关键改动**：`src/native/android.rs` 删掉了进程级 `eglTerminate`。
它会把整个进程的 EGL display 销毁，连带废掉 WebView 的 GL 上下文 —— 表现是「渲染一次之后再渲染必闪退」。

## 3. 编译

```bash
pnpm --dir DPR install
pnpm --dir DPR build        # 前端（含 vue-tsc 类型检查），产物进 DPR/dist 并被嵌进 .so

# 后端 cdylib：APK 里真正跑的就是它
cargo build --release -j 3 --target aarch64-linux-android -p dpr --lib --features custom-protocol

# 可选：CLI 版 bin（无界面渲染/预览），改名后塞进 jniLibs 备用
cargo build --release -j 3 --target aarch64-linux-android -p dpr --bin DPRecorder --features custom-protocol
```

> `--bin` 与 `--lib` 是两个独立产物：只编 bin **不会**刷新 `libdpr_lib.so`。
> 只改了后端逻辑时记得编 `--lib`。

**内存**：`-j 3` 是 8GB 机器的上限，`-j 4` 及以上容易 SIGBUS（并行链接吃掉所有内存）。

## 4. 生成安卓工程并铺 jniLibs

```bash
pnpm --dir DPR tauri android init          # 生成 DPR/src-tauri/gen/android（不提交）
FFBIN=/path/to/aarch64/ffmpeg/bin ./android/apply.sh
```

`android/apply.sh` 会覆盖 MainActivity、KeepAliveService、清单、主题与 `build.gradle.kts`，
并把下面这些文件放进 `app/src/main/jniLibs/arm64-v8a/`：

| 文件 | 来源 | 说明 |
| --- | --- | --- |
| `libdpr_lib.so` | `target/aarch64-linux-android/release/libdpr_lib.so` | Tauri 主逻辑 + 前端资源 |
| `libffmpeg.so` / `libffprobe.so` | 安卓版 `ffmpeg` / `ffprobe` | 改名成 `.so` 才会被解压到 nativeLibraryDir 供 `exec` |
| `libdprcli.so` | `DPRecorder`（bin） | 可选，备用 |
| `libc++_shared.so` | NDK sysroot | 运行库 |

`app/build.gradle.kts` 里必须保留：

```kotlin
packaging { jniLibs.useLegacyPackaging = true }   // 等价于 extractNativeLibs=true
```

否则 `.so` 会被压缩在 APK 里，`exec` 直接失败（Android 10+ 的 W^X 限制）。

## 5. 打包与签名

```bash
pnpm --dir DPR tauri android build --apk --target aarch64
# → DPR/src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release-unsigned.apk

BT=$ANDROID_HOME/build-tools/36.0.0
$BT/zipalign -p -f 4 app-universal-release-unsigned.apk aligned.apk
$BT/apksigner sign --ks my-release.jks --out DPRecorder-Android.apk aligned.apk
$BT/apksigner verify DPRecorder-Android.apk
```

版本号在 `DPR/src-tauri/tauri.conf.json` 的 `version`；每次出包递增，否则覆盖安装会失败。

## 6. 已知坑

- **Gradle 锁**：构建被中断会留下孤儿锁，`gradlew --stop` 后删掉 `~/.gradle/caches/**/fileHashes` 附近的锁再重试。
- **`beforeBuildCommand`**：`DPR/scripts/build-before-tauri.mjs` 里的 pez-icon `.dll` 复制只在 Windows 跑，
  非 Windows 只执行 `pnpm build`（脚本已按平台分支）。
- **资源路径**：`tauri.conf.json` 的 `bundle.resources` 不能包含 `.dll`，安卓侧找不到会直接打包失败。
- **渲染闪退**：让用户回传 `/storage/emulated/0/Android/data/com.daogemm.dpr/files/render-trace.log`；
  崩溃栈用 `adb logcat -d -b crash -v threadtime | grep -A 60 com.daogemm.dpr`。
