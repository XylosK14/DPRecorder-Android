/**
 * 开发者选项的「执行端」。
 *
 * 开关本身由设置页画（`SettingsView.vue` 的 `grp-setting-dev` 组），这里只负责
 * 三件事：保存这些 key、把它们变成界面上的真实效果、以及提供几个一次性动作
 * （复制设备信息 / 重置全部偏好）。
 *
 * 所有 ref 都是**模块级单例**：`App.vue` 与 `SettingsView.vue` 引的是同一份，
 * 所以在设置页拨一下开关，主界面立刻生效，不需要刷新、也不依赖 storage 事件。
 */
import { useStorage } from '@vueuse/core';
import { reactive, watch } from 'vue';

/** 总闸：关着时设置页里下面每一条都锁住 */
export const devUnlocked = useStorage<boolean>('phi.dev.enabled', false);

/** 性能覆盖层（右下角那块小字） */
export const devPerf = useStorage<boolean>('phi.dev.perf', false);
/** 覆盖层详细模式：多出「最长帧 / WebView 版本 / 命令耗时」 */
export const devPerfDetail = useStorage<boolean>('phi.dev.perfDetail', false);
/** 慢帧告警：单帧超过 50ms 记一次，覆盖层变红 */
export const devSlowFrame = useStorage<boolean>('phi.dev.slowFrame', false);
/** 命令耗时日志：每次 IPC 调用在控制台打一行「命令名 + 毫秒」 */
export const devInvokeLog = useStorage<boolean>('phi.dev.invokeLog', false);
/** 禁用界面动画：过渡与关键帧全关，用来看「没有动画时是不是真的更快」 */
export const devNoAnim = useStorage<boolean>('phi.dev.noAnim', false);
/** 布局边界：给每个元素描一圈虚线，量间距、找溢出 */
export const devOutline = useStorage<boolean>('phi.dev.outline', false);
/** 布局栅格：12 列半透明竖条 + 8px 横线，对版心 */
export const devGrid = useStorage<boolean>('phi.dev.grid', false);

/** 覆盖层里要显示的累计量（`App.vue` 的 rAF 循环与这里的 invoke 包装共同写入） */
export const devStats = reactive({
  /** 本刷新周期内超过 50ms 的帧数 */
  slowFrame: 0,
  /** 本刷新周期内最慢的一帧（毫秒） */
  worstFrame: 0,
  /** 已记录的 IPC 调用次数 / 累计耗时 / 最近一条 */
  calls: 0,
  totalMs: 0,
  last: '',
});

const DEV_CSS_ID = 'phi-dev-css';

/** 这三块的样式只在这里出现，而且必须能压住 Vuetify 的过渡与层级，所以用 !important */
function devCss() {
  return `
html.phi-dev-no-anim *, html.phi-dev-no-anim *::before, html.phi-dev-no-anim *::after {
  transition: none !important;
  animation: none !important;
}html.phi-dev-outline :not(html):not(body):not(.phi-dev-outline-skip) {
  outline: 1px dashed rgba(122, 170, 255, 0.32);
  outline-offset: -1px;
}html.phi-dev-grid::after {
  content: '';
  position: fixed;
  inset: 0;
  z-index: 9997;
  pointer-events: none;
  background-image:
    repeating-linear-gradient(to right, rgba(122, 170, 255, 0.30) 0 1px, transparent 1px calc(100% / 12)),
    repeating-linear-gradient(to bottom, rgba(122, 170, 255, 0.16) 0 1px, transparent 1px 8px);
  background-size: calc(100% / 12) 100%, 100% 8px;
}`;
}

let inited = false;

/**
 * 挂一次就够：注入样式、把开关绑到 `<html>` 的 class 上、包一层 invoke 计时。
 * 由 `App.vue` 的 `onMounted` 调用（编辑器 / 调试窗口是另一套根组件，不参与）。
 */
export function initDevtools() {
  if (inited || typeof document === 'undefined') return;
  inited = true;

  if (!document.getElementById(DEV_CSS_ID)) {
    const style = document.createElement('style');
    style.id = DEV_CSS_ID;
    style.textContent = devCss();
    document.head.appendChild(style);
  }

  const classes: [typeof devNoAnim, string][] = [
    [devNoAnim, 'phi-dev-no-anim'],
    [devOutline, 'phi-dev-outline'],
    [devGrid, 'phi-dev-grid'],
  ];
  for (const [source, cls] of classes) {
    watch(source, (on) => document.documentElement.classList.toggle(cls, on), { immediate: true });
  }

  wrapInvoke();

  // Ctrl+Shift+D 在任意页面直接切换总闸，省得先跑一趟设置页
  window.addEventListener('keydown', (event) => {
    if (event.ctrlKey && event.shiftKey && event.key.toLowerCase() === 'd') {
      devUnlocked.value = !devUnlocked.value;
    }
  });
}

/** 给 IPC 加计时。`@tauri-apps/api` 的 `invoke` 每次调用都现取 `__TAURI_INTERNALS__.invoke`，所以这层包装对所有命令都生效。 */
function wrapInvoke() {
  const internals = (window as unknown as { __TAURI_INTERNALS__?: Record<string, unknown> })
    .__TAURI_INTERNALS__;
  if (!internals || typeof internals.invoke !== 'function' || internals.__phiTimed) return;
  const original = (internals.invoke as (cmd: string, args?: unknown, opts?: unknown) => Promise<unknown>).bind(
    internals,
  );
  internals.invoke = async (cmd: string, args?: unknown, opts?: unknown) => {
    const start = performance.now();
    try {
      return await original(cmd, args, opts);
    } finally {
      const ms = performance.now() - start;
      devStats.calls += 1;
      devStats.totalMs += ms;
      devStats.last = `${cmd} ${ms.toFixed(1)}ms`;
      if (devInvokeLog.value) console.log(`[invoke] ${cmd} ${ms.toFixed(1)}ms`, args ?? '');
    }
  };
  internals.__phiTimed = true;
}

/** 版本号由调用方给（`SettingsView` 已经跟后端要过一次），这里的其他字段都从 WebView 里拿 */
export function deviceInfoText(version: string) {
  const ua = navigator.userAgent;
  const webView = /Chrome\/([\d.]+)/.exec(ua)?.[1] ?? '未知';
  const screenText = `${window.screen.width}×${window.screen.height} @${window.devicePixelRatio}x`;
  const heap = (performance as Performance & { memory?: { jsHeapSizeLimit: number } }).memory;
  const lines = [
    `DPRecorder ${version}`,
    `UA: ${ua}`,
    `WebView: ${webView}`,
    `屏幕: ${screenText}（视口 ${window.innerWidth}×${window.innerHeight}）`,
    `CPU 线程: ${navigator.hardwareConcurrency ?? '未知'}`,
    `设备内存: ${(navigator as Navigator & { deviceMemory?: number }).deviceMemory ?? '未知'} GB`,
    `JS 堆上限: ${heap ? (heap.jsHeapSizeLimit / 1048576).toFixed(0) + ' MB' : '未知'}`,
    `语言: ${navigator.language}`,
  ];
  return lines.join('\n');
}

/** 复制到剪贴板：WebView 里 `navigator.clipboard` 可能没有，退回到临时 textarea + execCommand */
export async function copyText(text: string) {
  try {
    if (navigator.clipboard?.writeText) {
      await navigator.clipboard.writeText(text);
      return true;
    }
  } catch {
    /* 落到下面的兜底 */
  }
  const area = document.createElement('textarea');
  area.value = text;
  area.style.cssText = 'position:fixed;top:-1000px;opacity:0;';
  document.body.appendChild(area);
  area.select();
  const ok = document.execCommand('copy');
  area.remove();
  return ok;
}

/**
 * 重置全部本地偏好：`localStorage` 里所有 `phi.` 开头的键 + 侧栏 / 列表那几个历史键。
 * 不碰 `config.toml`、不碰谱面文件 —— 只把界面偏好恢复成初次打开的样子。
 */
export function resetAllPrefs() {
  const keys = Object.keys(localStorage).filter(
    (key) =>
      key.startsWith('phi.') ||
      key.startsWith('TaskStrip.') ||
      key === 'navRailCollapsed' ||
      key === 'navGroupOpen' ||
      key === 'listExpand',
  );
  for (const key of keys) localStorage.removeItem(key);
  return keys.length;
}
