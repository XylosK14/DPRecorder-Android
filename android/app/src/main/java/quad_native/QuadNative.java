package quad_native;

import android.view.Surface;

/**
 * miniquad 的 JNI 回调集中点：Java 侧只是把 Activity / Surface 的事件转给 Rust，
 * 真正的实现在 `libdpr_lib.so` 里（符号名里带 `quad_1native` 是 miniquad 约定的写法）。
 *
 * 只有「游玩 / 预览」窗口（`PlayActivity`，独占全屏的 GL 界面）会用到这个类；
 * Tauri 主界面（WebView）完全不碰它。
 */
public class QuadNative {
    public native static void initializeContext(Object activity);
    public native static void releaseContext();

    public native static void activityOnCreate(Object activity);
    public native static void activityOnResume();
    public native static void activityOnPause();
    public native static void activityOnDestroy();

    public native static void surfaceOnSurfaceCreated(Surface surface);
    public native static void surfaceOnSurfaceDestroyed(Surface surface);
    public native static void surfaceOnSurfaceChanged(Surface surface, int width, int height);
    public native static void surfaceOnTouch(int id, int phase, float x, float y, long time);
    public native static void surfaceOnKeyDown(int keycode);
    public native static void surfaceOnKeyUp(int keycode);
    public native static void surfaceOnCharacter(int character);
}
