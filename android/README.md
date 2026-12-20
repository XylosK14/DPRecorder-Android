# android/ —— 安卓工程定制层

`DPR/src-tauri/gen/android` 是 `tauri android init` **本地生成**的目录（含 170MB+ 的 `.so` 与资源副本），
按上游惯例不提交仓库。这里只保存**手写改动**的那几个文件，配合 `apply.sh` 覆盖回新生成的工程：

| 文件 | 作用 |
| --- | --- |
| `app/src/main/java/com/daogemm/dpr/MainActivity.kt` | edge-to-edge 内边距适配、系统栏配色、启动前台服务、申请忽略电池优化 |
| `app/src/main/java/com/daogemm/dpr/KeepAliveService.kt` | 前台服务 + WakeLock，避免后台渲染被冻结 |
| `app/src/main/AndroidManifest.xml` | 权限、`extractNativeLibs`、`sensorLandscape`、前台服务与 FileProvider 注册 |
| `app/src/main/res/values{,-night}/{colors,themes}.xml` | 深色底（`#FF01030B`）与浅色系统栏图标，去掉启动白闪 |
| `app/build.gradle.kts` | `jniLibs.useLegacyPackaging = true`（内置 FFmpeg 必须解压才能 exec）、SDK 版本 |

```bash
# 1) 首次生成安卓工程
pnpm --dir DPR tauri android init

# 2) 把定制文件 + jniLibs 铺回去（FFBIN 指向安卓版 ffmpeg/ffprobe 所在目录）
FFBIN=$HOME/ffbuild/out/ffmpeg/bin ./android/apply.sh

# 3) 打包
pnpm --dir DPR tauri android build --apk --target aarch64
```

> 覆盖 `app/build.gradle.kts` 假定 Tauri CLI 为 `2.12.x`（见 `DPR/package.json`）。
> 换大版本时请先 `tauri android init` 生成新模板，再对着本目录的文件手工合并差异。
