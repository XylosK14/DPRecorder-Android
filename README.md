# DPRecorder-Android

**Phigros / RPE 谱面渲染器 —— 安卓版（arm64）**

把 [DPRecorder](https://github.com/DaogeMM/DPRecorder)（原桌面版，Tauri 2 + Rust + Vue 3）完整移植到 Android：
同一个界面、同一套渲染引擎，内置 FFmpeg，装上就能直接出片，不需要电脑。

| 项目 | 信息 |
| --- | --- |
| 上游项目 | [DaogeMM/DPRecorder](https://github.com/DaogeMM/DPRecorder)（作者 **DaogeMM**） |
| Android 移植与维护 | **XylosK14** |
| 许可证 | [GNU GPL-3.0](LICENSE)（与上游一致，移植已获原作者许可） |
| 目标平台 | Android 13–16，arm64-v8a，minSdk 26 |

> [!NOTE]
> 本仓库是 DPRecorder 的**安卓 fork**，上游的桌面端代码（`DPS/`、`DPR/`）原样保留并持续跟随上游，
> 本 fork 的工作集中在 `DPR/src-tauri/src/`、`DPR/src/`、`third_party/` 与安卓移植层。
> 上游声明、代码谱系与第三方素材归属见 [`NOTICE`](NOTICE)。

## 和桌面版的区别

- **内置 FFmpeg**：`libffmpeg.so` / `libffprobe.so` 随 APK 分发，不用再配置路径，也不依赖 `PATH`。
- **主进程内渲染**：安卓不能随意 `exec` 子进程，渲染改成进程内跑 macroquad 离屏渲染 → `glReadPixels` → libx264 → MP4，
  任务进度、取消、暂停都通过原子量与事件回传界面。
- **编辑器 / 调试器为独占全屏**：安卓没有多窗口，`DPEditor` / `DPDebugger` 以覆盖层形式占满整个 WebView，
  关闭按钮与系统返回键都只退出全屏、不退出 App。
- **拖放改成点击**：手机上拖不动，所有导入入口（谱面、批量、编辑器素材/文件夹、Berry、Malody、算分、视频噪域）都支持点击选择文件；
  安卓返回的 `content://` 会先由 Rust 拷进应用私有目录，再交给原有逻辑处理。拖放（外接鼠标/文件管理器）仍然可用。
- **界面自适应**：`#app` 按 1500 逻辑宽度整体缩放，横竖屏都铺满；状态栏、导航栏、挖孔自动避让。
- **后台保活**：前台服务 + WakeLock，熄屏、切后台渲染不被冻结。

## 使用

1. 安装 APK（应用 ID `com.daogemm.dpr`，证书固定，后续版本可直接覆盖安装）。
2. 首次打开会申请「忽略电池优化」，允许后长时间渲染更稳。
3. 谱面、音乐、曲绘都通过**点击导入**选择（也可从文件管理器分享/拖入）。
4. 导入的文件、渲染产物与日志在
   `/storage/emulated/0/Android/data/com.daogemm.dpr/files/`（`import/` 导入、`tmp/preview.mp4` 预览、`render-trace.log` 追踪）。

## 构建

完整的交叉编译步骤（Rust nightly + NDK 27 + FFmpeg 静态库 + jniLibs 打包 + 签名）见
[`docs/android-build.md`](docs/android-build.md)。简要流程：

```bash
pnpm --dir DPR install
pnpm --dir DPR build                                   # 前端（含 vue-tsc 类型检查）
cargo build --release --target aarch64-linux-android -p dpr --lib --features custom-protocol
cd DPR && pnpm tauri android build --apk --target aarch64
```

## 代码谱系与许可

整体以 **GPL-3.0** 发布，与上游一致。桌面端部分的谱系：

```text
Phigros（Pigeon Games，闭源游戏）—— 谱面格式与素材被非官方引用
└─ Phira（TeamFlos，GPL-3.0，prpr 引擎）
   ├─ phira-render（TeamFlos，Apache-2.0，Phira 谱面渲染器）
   │  └─ Phi-Recorder（2278535805，GPL-3.0）
   │     └─ DPR/   ← 本仓库的桌面渲染器，整个目录是它的 fork
   ├─ phire（2278535805，GPL-3.0；crate 原名 phire / phire-ui）
   │  └─ DPS/   ← 本仓库的引擎，整个目录是它的 fork
   └─ Phira-Pro（Phira-Pro，GPL-3.0）
      └─ DPS/dps/src/core/block_area/   ← 噪域（blockArea）实现，逐字移植

RE:CH-RZL-RUST（CHCAT1320，MIT，Rizline 播放器 / 离线渲染器，不在这条谱系上）
└─ DPS/dps/src/rizline/   ← Rizline 谱面的判定线、按键与演出，逐行移植

Mil-Recorder（Maturing-Etern，GPL-3.0，基于 easy-phi 的 Milthm 渲染器，不在上面这条谱系上）
└─ DPS/dps/src/scene/game.rs 的 Milthm UI   ← HUD、判定线、命中特效与背景处理照它改写

PhiZone/player（MPL-2.0，PhiZone 谱面播放器，不在上面这条谱系上）
└─ DPS/dps/src/core/shaders/   ← 10 个基础片段着色器逐字取自 static/game/shaders/
```

| 本仓库 | 直接上游 | 许可证 |
| --- | --- | --- |
| `DPR/`（渲染器，crate `dpr`） | [2278535805/Phi-Recorder](https://github.com/2278535805/Phi-Recorder)（旧名 `phigros-recorder`、`Not-Phira-render`，旧地址会重定向），再往上 [TeamFlos/phira-render](https://github.com/TeamFlos/phira-render) | GPL-3.0（含按 Apache-2.0 提供的上游代码，单向兼容） |
| `DPS/`（引擎，crate `dps` / `dps-ui` / `dps-main` / `prpr-avc` / `prpr-pbc`） | [2278535805/phire](https://github.com/2278535805/phire)，再往上 [TeamFlos/phira](https://github.com/TeamFlos/phira) 的 `prpr` 引擎 | GPL-3.0 |
| `DPS/dps/src/core/block_area/`（噪域） | [Phira-Pro/Phira-Pro](https://github.com/Phira-Pro/Phira-Pro) | GPL-3.0 |
| `DPS/dps/src/rizline/`（Rizline 谱面渲染） | [CHCAT1320/re-ch-rzl-rust](https://github.com/CHCAT1320/re-ch-rzl-rust)（RE:CH-RZL-RUST，Rizline 播放器与离线渲染器）—— 只去掉音频播放、按本仓库的 macroquad fork 调了文字接口，绘制逻辑原样移植 | MIT（`LICENSES/MIT-ch-rzl-rust.txt`；与 GPL-3.0 兼容，并入后整体按 GPL-3.0 分发） |
| `DPS/dps/src/scene/game.rs` 的 Milthm UI、`appendant.milthm.zip` 的素材整理 | [Maturing-Etern/Mil-Recorder](https://github.com/Maturing-Etern/Mil-Recorder)（基于 easy-phi 的 Milthm 自制谱渲染器）—— HUD 布局、判定线与判定圈、打击特效（命中圈 + 散射粒子）、背景压暗糊化、按键音与长条都照它的实现改写（Rust 重写，非逐行拷贝） | GPL-3.0 |
| `DPS/dps/src/core/shaders/` 的 10 个基础着色器 | [PhiZone/player](https://github.com/PhiZone/player) 的 `static/game/shaders/`（commit `5b19054`），仅调整换行与文件名；谱面自带的 `.glsl` 按它的片段着色器约定加载 | MPL-2.0（`LICENSES/MPL-2.0.txt`；与 GPL-3.0 兼容，并入后整体按 GPL-3.0 分发） |

## 致谢

## 构建方式

需要 Windows 10/11 (x64)、Rust（MSVC target）、Microsoft C++ Build Tools、WebView2 Runtime、Node.js 20.19+ 或 22.12+ + pnpm。**出片**用的 `ffmpeg.exe` 不用预装：程序没检测到时会提示「尝试下载 FFmpeg」，自动放进程序目录的 `ffmpeg\`（也可以自己放到程序目录、`PATH`，或在设置里指定路径）。

初次构建按顺序走：

1. **FFmpeg 静态库**（`prpr-avc` 链接用，仓库不带）：到 [prpr-avc-ffmpeg](https://github.com/TeamFlos/prpr-avc-ffmpeg/releases/latest) 下载 `x86_64-pc-windows-msvc.tar.gz`，把里面的 `libavcodec.a`、`libavformat.a`、`libavutil.a`、`libswresample.a`、`libswscale.a` 解压到 `DPS\prpr-avc\static-lib\x86_64-pc-windows-msvc\`。这个预编译包不用 FFmpeg 源码，直接用即可；它不含 zlib，仓库在该目录放了 `z.lib`（缺了链接器会报 `LNK1181: 无法打开输入文件 z.lib`）。想换自己编的一套就设 `PRPR_AVC_LIBS` 指向那个目录。
2. **前端依赖**：`pnpm --dir DPR install`（只需一次）。
3. **网页版引擎**（编辑器预览用，产物不进仓库）：`powershell -NoProfile -ExecutionPolicy Bypass -File DPR\public\player\build.ps1`。需要 `rustup target add wasm32-unknown-unknown`，以及 `cargo install wasm-bindgen-cli --version 0.2.129`（版本要与 `Cargo.lock` 里的 `wasm-bindgen` 一致，脚本从 `%USERPROFILE%\.cargo\bin` 或 `PATH` 找它）。

```powershell
cd <仓库根>

.\run_recorder.bat              # 开发模式启动记录器（等价于在 DPR\ 里 cargo tauri dev）
.\run_simulator.bat             # 开发模式启动 DPSimulator（cargo run -p dps-main）

cd DPR
cargo tauri build               # 出安装包 → <仓库根>\target\release\bundle\
```

- 只编 Rust 后端：`cargo build -p dpr` → `target\debug\DPRecorder.exe`；无界面渲染：`DPRecorder.exe --render -i <谱面.pez|.json> -o <输出目录>`；批量 / 监视：`--batch <目录>` / `--watch <目录>`（可加 `-o` / `-c` 透传给每张谱面）；另有 `--preview` / `--play` / `--tweakoffset`。
- 预览窗口：`cargo build -p dpr` 之后由界面里的「预览」拉起（入口是 `DPRecorder.exe dpe-preview --input <谱面>`，用法见 `DPRecorder.exe dpe-preview --help`）。
- 只要引擎：`cargo build -p dps-main` → `target\debug\DPSimulator.exe`；谱面格式转换：`cargo run -p prpr-pbc -- <输入> <输出.pbc>`。
- Android APK：`DPS\android\` 是 Gradle 工程。先 `cargo build -p dps-ui --release --target aarch64-linux-android`（需 `rustup target add` 该 target 与 Android NDK），把 `libdps_ui.so` 与 NDK 的 `libc++_shared.so` 放进 `app\src\main\jniLibs\arm64-v8a\`，再在 `DPS\android` 里 `gradlew assembleDebug`；SDK 路径写 `local.properties` 的 `sdk.dir`。`.so`、`local.properties`、`build/` 都不进仓库。
- `cargo build -p dpr` 默认是 dev 形态（不把前端打进 exe，加载 `devUrl`，要配合 `pnpm dev`）；正式形态带 `--features custom-protocol`，`cargo tauri build` 就是。改过前端要先 `pnpm build` 才会进 exe。
- `prpr-avc` 需要的 FFmpeg 静态库**不在仓库里**（见上面第 1 步，`DPS/prpr-avc/static-lib/<TARGET>/`，可用 `PRPR_AVC_LIBS` 覆盖），缺了编不过。
- `macroquad`、`miniquad`、`sasa` 三个 fork 的上游仓库已不可访问，源码随仓库放在 `DPS/vendor/`，根 `Cargo.toml` 用 `[patch]` 指过去（来源与 commit 见 `DPS/vendor/README.md`）。各子 crate 不用改依赖写法；升级这几个库时替换 `DPS/vendor/` 内容并更新 `Cargo.lock`。
- `target/` 默认在仓库根、已被 `.gitignore` 排除；用 `CARGO_TARGET_DIR` 或 `.cargo/config.toml` 改到别处也可以，构建脚本会按这两处找产物。DPR 的运行时工作目录跟着 exe 走（`assets/`、`config.toml`、`appendant/`、`output/`、`logs/` 等都在 exe 旁边）。

## 许可与出处

- 整体以 [GNU GPL-3.0](LICENSE) 发布；逐项出处、版权与致谢见 [`NOTICE`](NOTICE)，第三方组件与依赖的许可证见 [`LICENSES/`](LICENSES/)、[`Cargo.lock`](Cargo.lock)、[`DPR/pnpm-lock.yaml`](DPR/pnpm-lock.yaml)。
- **非官方**：与 Pigeon Games（Phigros）、TeamFlos（Phira）均无任何隶属、授权或赞助关系；相关游戏名与商标归各自权利人。请勿用它伪造游玩成绩或官方内容。

界面与配置项仍在变动，细节一律以代码与实测为准。问题与建议直接联系作者（DaogeMM）。
