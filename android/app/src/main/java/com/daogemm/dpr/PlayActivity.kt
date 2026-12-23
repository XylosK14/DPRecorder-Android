package com.daogemm.dpr

import android.app.Activity
import android.content.Context
import android.media.AudioManager
import android.os.Bundle
import android.os.Process
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.SurfaceHolder
import android.view.SurfaceView
import android.view.View
import android.view.Window
import android.view.WindowManager
import quad_native.QuadNative

/**
 * 「游玩 / 预览」用的全屏 GL 画面。
 *
 * 就是一块铺满的 SurfaceView，把 Surface 的创建 / 尺寸变化与触摸、按键原样转给 Rust 里的
 * miniquad 后端。画面比例不在这里摆弄：引擎拿到的就是 Surface 的真实像素尺寸，
 * 排版、判定线位置、安全区全按这个尺寸算，所以任何屏幕都不会被拉伸。
 */
private class PlaySurface(context: Context) : SurfaceView(context),
  View.OnTouchListener, View.OnKeyListener, SurfaceHolder.Callback {

  init {
    holder.addCallback(this)
    isFocusable = true
    isFocusableInTouchMode = true
    requestFocus()
    setOnTouchListener(this)
    setOnKeyListener(this)
  }

  override fun surfaceCreated(holder: SurfaceHolder) {
    QuadNative.surfaceOnSurfaceCreated(holder.surface)
  }

  override fun surfaceDestroyed(holder: SurfaceHolder) {
    QuadNative.surfaceOnSurfaceDestroyed(holder.surface)
  }

  override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) {
    QuadNative.surfaceOnSurfaceChanged(holder.surface, width, height)
  }

  override fun onTouch(v: View, event: MotionEvent): Boolean {
    val count = event.pointerCount
    when (event.actionMasked) {
      MotionEvent.ACTION_MOVE -> {
        for (i in 0 until count) {
          QuadNative.surfaceOnTouch(
            event.getPointerId(i), 0, event.getX(i), event.getY(i), event.eventTime
          )
        }
      }
      MotionEvent.ACTION_DOWN -> QuadNative.surfaceOnTouch(
        event.getPointerId(0), 2, event.getX(0), event.getY(0), event.eventTime
      )
      MotionEvent.ACTION_UP -> QuadNative.surfaceOnTouch(
        event.getPointerId(0), 1, event.getX(0), event.getY(0), event.eventTime
      )
      MotionEvent.ACTION_POINTER_DOWN -> {
        val index = event.actionIndex
        QuadNative.surfaceOnTouch(
          event.getPointerId(index), 2, event.getX(index), event.getY(index), event.eventTime
        )
      }
      MotionEvent.ACTION_POINTER_UP -> {
        val index = event.actionIndex
        QuadNative.surfaceOnTouch(
          event.getPointerId(index), 1, event.getX(index), event.getY(index), event.eventTime
        )
      }
      MotionEvent.ACTION_CANCEL -> {
        for (i in 0 until count) {
          QuadNative.surfaceOnTouch(
            event.getPointerId(i), 3, event.getX(i), event.getY(i), event.eventTime
          )
        }
      }
      else -> Unit
    }
    return true
  }

  override fun onKey(v: View, keyCode: Int, event: KeyEvent): Boolean {
    // 音量键按音乐流调（引擎音频走 oboe 的 STREAM_MUSIC），交回系统处理即可弹出音量条。
    if (keyCode == KeyEvent.KEYCODE_VOLUME_UP ||
      keyCode == KeyEvent.KEYCODE_VOLUME_DOWN ||
      keyCode == KeyEvent.KEYCODE_VOLUME_MUTE
    ) {
      return false
    }
    if (event.action == KeyEvent.ACTION_DOWN && keyCode != 0) {
      QuadNative.surfaceOnKeyDown(keyCode)
    }
    if (event.action == KeyEvent.ACTION_UP && keyCode != 0) {
      QuadNative.surfaceOnKeyUp(keyCode)
    }
    return true
  }
}

/**
 * 独占全屏的游玩 / 预览窗口。
 *
 * 这个 Activity 跑在独立的 `:play` 进程里（见清单里的 `android:process`）：GL 崩了也不会
 * 把主界面带走，退出时整个进程一起结束，不占后台内存。
 *
 * 参数来自 Intent 的 `params` extra（`{"mode":"play"|"preview","params":{…}}`），由主进程的
 * 「游玩 / 预览」按钮通过 JNI 起出来。
 */
class PlayActivity : Activity() {
  companion object {
    // `:play` 是独立进程，新的 JVM，库要在这里先装上：
    // 紧接着 onCreate 里第一次调 QuadNative 就要用到它，晚了就是 UnsatisfiedLinkError。
    init {
      System.loadLibrary("dpr_lib")
    }
  }

  private lateinit var view: PlaySurface

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    requestWindowFeature(Window.FEATURE_NO_TITLE)
    window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
    // 音量键按音乐流调，和引擎 oboe 的输出流一致，系统音量条才会跟着出来。
    volumeControlStream = AudioManager.STREAM_MUSIC
    window.setFlags(
      WindowManager.LayoutParams.FLAG_FULLSCREEN,
      WindowManager.LayoutParams.FLAG_FULLSCREEN
    )

    view = PlaySurface(this)
    setContentView(view)

    val params = intent?.getStringExtra("params") ?: return
    // 顺序不能换：先给 native 上下文（miniquad 的 Activity / ndk_context 都靠它），
    // 再把参数塞进 Rust，最后由 activityOnCreate 拉起事件循环（它内部会调 quad_main）。
    QuadNative.initializeContext(this)
    PlayBridge.start(params)
    QuadNative.activityOnCreate(this)
  }

  override fun onResume() {
    super.onResume()
    QuadNative.activityOnResume()
  }

  override fun onPause() {
    super.onPause()
    QuadNative.activityOnPause()
  }

  override fun onDestroy() {
    super.onDestroy()
    QuadNative.activityOnDestroy()
    // 这个进程只为这一个窗口活着：窗口关了（比如按返回键）就把整个进程收掉，
    // 不然 miniquad 的线程退出了、Activity 没了，进程还挂在那儿占内存。
    if (isFinishing) {
      Process.killProcess(Process.myPid())
    }
  }
}
