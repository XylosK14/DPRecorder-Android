package com.daogemm.dpr

/**
 * 游玩 / 预览窗口与 Rust 之间的唯一入口。
 *
 * `start(json)` 的实现在 `libdpr_lib.so` 里（`Java_com_daogemm_dpr_PlayBridge_start`）：
 * 它只是把渲染参数记下来，随后 miniquad 的 `activityOnCreate` 会拉起 GL 窗口。
 */
object PlayBridge {
  init {
    System.loadLibrary("dpr_lib")
  }

  /** @param params `{"mode":"play"|"preview","params":{…RenderParams…}}` */
  external fun start(params: String)
}
