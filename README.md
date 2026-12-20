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
   ├─ phira-render（TeamFlos，Apache-2.0，官方渲染器）
   │  └─ Phi-Recorder（2278535805，GPL-3.0）
   │     └─ DPR/   ← 本仓库的桌面渲染器
   └─ phire（2278535805，GPL-3.0）
      └─ DPS/   ← 本仓库的引擎
```

- 逐项出处、版权、致谢与 AI 生成声明（上游 README 的 AI 警告仍然有效）见 [`NOTICE`](NOTICE)；
- 第三方组件与依赖许可见 [`LICENSES/`](LICENSES/)、[`Cargo.lock`](Cargo.lock)、[`DPR/pnpm-lock.yaml`](DPR/pnpm-lock.yaml)。
- **非官方**：与 Pigeon Games（Phigros）、TeamFlos（Phira）均无隶属、授权或赞助关系。

## 致谢

- **DaogeMM** —— DPRecorder 原作者，桌面端全部功能与界面；
- **Mivik / TeamFlos / 2278535805** —— prpr 引擎、phira、Phi-Recorder、phire 等上游；
- **XylosK14** —— Android 移植（构建链、进程内渲染、全屏编辑器、点击导入、保活与自适应）。
