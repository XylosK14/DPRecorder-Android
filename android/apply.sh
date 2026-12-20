#!/usr/bin/env bash
# 把本目录里的安卓定制文件铺进 `tauri android init` 生成的工程，并准备好 jniLibs。
#
# 用法（在仓库根执行）：
#   FFBIN=/path/to/ffmpeg/bin ./android/apply.sh
#
# 前提：已执行 `pnpm --dir DPR tauri android init`（生成 DPR/src-tauri/gen/android），
#      并且已经编译出 target/aarch64-linux-android/release/libdpr_lib.so。
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
GEN="$ROOT/DPR/src-tauri/gen/android"
JNI="$GEN/app/src/main/jniLibs/arm64-v8a"
NDK="${ANDROID_NDK_HOME:-${NDK_HOME:-$HOME/android-sdk/ndk/27.0.12077973}}"

[ -d "$GEN" ] || { echo "缺少 $GEN：先执行 pnpm --dir DPR tauri android init" >&2; exit 1; }
[ -n "${FFBIN:-}" ] || { echo "请用 FFBIN=<含 ffmpeg/ffprobe 的目录> 指定安卓版 FFmpeg 可执行文件目录" >&2; exit 1; }

echo "==> 覆盖定制文件（MainActivity / KeepAliveService / 清单 / 主题 / build.gradle.kts）"
cp -a "$ROOT/android/app/." "$GEN/app/"

echo "==> 准备 jniLibs"
mkdir -p "$JNI"

# 主逻辑库：gradle 每次会重新 symlink，这里先建好，省得首次打包找不到
ln -sf "$ROOT/target/aarch64-linux-android/release/libdpr_lib.so" "$JNI/libdpr_lib.so"

# 内置 FFmpeg：改了名塞进 lib/ 才会被解压到 nativeLibraryDir 供 exec
cp -f "$FFBIN/ffmpeg" "$JNI/libffmpeg.so"
cp -f "$FFBIN/ffprobe" "$JNI/libffprobe.so"

# CLI 版同一个 crate 的 bin 产物（进程内渲染用不到，仅备用）
if [ -f "$ROOT/target/aarch64-linux-android/release/DPRecorder" ]; then
  cp -f "$ROOT/target/aarch64-linux-android/release/DPRecorder" "$JNI/libdprcli.so"
fi

# C++ 运行库：NDK 里那份，软链即可
ln -sf "$NDK/toolchains/llvm/prebuilt/linux-x86_64/sysroot/usr/lib/aarch64-linux-android/libc++_shared.so" \
  "$JNI/libc++_shared.so"

echo "==> 完成：$JNI"
ls -la "$JNI"
