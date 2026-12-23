import { ref } from 'vue';

/** 独占全屏里挂的是哪一个组件；null = 没进全屏。 */
export type FullscreenKind = 'editor' | 'debugger';
export const fullscreenKind = ref<FullscreenKind | null>(null);

/**
 * 全屏层的「逻辑画布」尺寸与缩放比。
 *
 * 全屏层 Teleport 到 body，脱离了 `index.html` 里 #app 那套缩放，所以这里照同一套算法
 * 再算一遍：逻辑画布 = 屏幕尺寸 / 缩放比，再 `scale(s)` 画满屏幕。这样编辑器拿到的是
 * 与屏幕**同比例**的画布（宽 = 高 × 屏幕宽高比），既不会被拉伸，也不会溢出被裁；
 * 换横竖屏、分屏、改窗口大小都会重算。
 */
export const stage = ref({ width: 1280, height: 720, scale: 1 });

/** 与 `index.html` 保持一致：逻辑宽度基准值越大字越小。 */
const BASE_W = 1500;
const MIN_SCALE = 0.45;
const MAX_SCALE = 1;

export function refreshStage(): void {
  const vw = document.documentElement.clientWidth || window.innerWidth || 0;
  const vh = document.documentElement.clientHeight || window.innerHeight || 0;
  if (!vw || !vh) return;
  const scale = Math.min(MAX_SCALE, Math.max(MIN_SCALE, vw / BASE_W));
  stage.value = {
    width: Math.round(vw / scale),
    height: Math.round(vh / scale),
    scale,
  };
}

window.addEventListener('resize', () => refreshStage());
window.addEventListener('orientationchange', () => setTimeout(refreshStage, 300));

/** 压进 history.state 的标记，用来认出我们自己加的那条历史。 */
const HISTORY_KEY = 'dpr-fullscreen';

/**
 * 进入独占全屏。同时往浏览历史压一条记录：安卓返回键在 WebView 能后退时
 * 会走 history.back() 而不是关掉整个 App，于是我们能用 popstate 接住并退出全屏。
 */
export function enterFullscreen(kind: FullscreenKind): void {
  refreshStage();
  fullscreenKind.value = kind;
  window.history.pushState({ [HISTORY_KEY]: kind }, '');
}

/**
 * 退出全屏（界面上的关闭按钮走这里）。先清状态，再把压进去的那条历史退掉；
 * 后退会触发 popstate，但那时状态已是 null，监听里不会重复处理。
 */
export function closeFullscreen(): void {
  if (!fullscreenKind.value) return;
  fullscreenKind.value = null;
  if (window.history.state?.[HISTORY_KEY]) {
    window.history.back();
  }
}

// 系统返回键（或任何 history 后退）：只要还在全屏里，就退出全屏，不退出 App。
window.addEventListener('popstate', () => {
  if (fullscreenKind.value) fullscreenKind.value = null;
});
