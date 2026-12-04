import { ref } from 'vue';

/** 独占全屏里挂的是哪一个组件；null = 没进全屏。 */
export type FullscreenKind = 'editor' | 'debugger';
export const fullscreenKind = ref<FullscreenKind | null>(null);

/** 压进 history.state 的标记，用来认出我们自己加的那条历史。 */
const HISTORY_KEY = 'dpr-fullscreen';

/**
 * 进入独占全屏。同时往浏览历史压一条记录：安卓返回键在 WebView 能后退时
 * 会走 history.back() 而不是关掉整个 App，于是我们能用 popstate 接住并退出全屏。
 */
export function enterFullscreen(kind: FullscreenKind): void {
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
