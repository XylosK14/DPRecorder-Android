package com.daogemm.dpr

import android.annotation.SuppressLint
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)

    // 系统栏（状态栏 / 导航栏 / 挖孔）改成给 WebView 留内边距，
    // 否则 targetSdk 35+ 强制 edge-to-edge，界面上沿和右沿会被状态栏、导航栏压住。
    ViewCompat.setOnApplyWindowInsetsListener(findViewById(android.R.id.content)) { view, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      WindowInsetsCompat.CONSUMED
    }

    // 系统栏配色与应用深色背景一致（#01030B），并强制浅色图标，
    // 防止 enableEdgeToEdge / 系统浅色模式留下白边或深色图标
    val appBg = Color.parseColor("#01030B")
    window.statusBarColor = appBg
    window.navigationBarColor = appBg
    val controller = WindowCompat.getInsetsController(window, window.decorView)
    controller.isAppearanceLightStatusBars = false
    controller.isAppearanceLightNavigationBars = false

    // 后台保活：前台服务常驻 + WakeLock，熄屏/切后台时渲染不被冻结
    KeepAliveService.start(this)
    requestIgnoreBatteryOptimizations()
  }

  /** 让系统别在后台把进程优化掉（部分厂商还要用户在设置里手动放行）。 */
  @SuppressLint("BatteryLife")
  private fun requestIgnoreBatteryOptimizations() {
    try {
      val pm = getSystemService(POWER_SERVICE) as PowerManager
      if (pm.isIgnoringBatteryOptimizations(packageName)) return
      val intent = Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS).apply {
        data = Uri.parse("package:$packageName")
        addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
      }
      startActivity(intent)
    } catch (_: Throwable) {
      // 拿不到就直接跳过，前台服务本身已经能挡住大部分回收
    }
  }
}
