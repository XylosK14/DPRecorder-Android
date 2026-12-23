//! 安卓（bionic）里缺几个 FFmpeg 会引用的符号：`glob` / `globfree` / `iconv*`，
//! 还有 NDK API 26 的 `libandroid.so` 不含的 `android_get_device_api_level`。
//!
//! 这些只出现在 FFmpeg 极少走到的路径上（文件通配、字幕/字符集转换），
//! 这里给一份「老实失败」的实现：够链接，异常路径也不会把进程带崩。

use std::ffi::CStr;
use std::os::raw::{c_char, c_int, c_void};

extern "C" {
    fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
    fn __errno() -> *mut c_int;
}

const EINVAL: c_int = 22;

/// `libandroid.so` 的 `android_get_device_api_level`（API 29 才有，我们 minSdk 是 26）。
#[no_mangle]
pub extern "C" fn android_get_device_api_level() -> c_int {
    // 问系统属性，别写死数字：报高了会让调用方以为能用上更高 API 的东西。
    let mut buf = [0 as c_char; 92];
    let name = b"ro.build.version.sdk\0";
    let n = unsafe { __system_property_get(name.as_ptr() as *const c_char, buf.as_mut_ptr()) };
    if n <= 0 {
        return 0;
    }
    let value = unsafe { CStr::from_ptr(buf.as_ptr()) }
        .to_str()
        .unwrap_or_default();
    value.trim().parse().unwrap_or(0)
}

/// glibc `glob_t` 的前三个字段（bionic 没实现 `glob`）。
#[repr(C)]
struct GlobHead {
    gl_pathc: usize,
    gl_pathv: *mut *mut c_char,
    gl_offs: usize,
}

const GLOB_NOMATCH: c_int = 3;

#[no_mangle]
pub extern "C" fn glob(
    _pattern: *const c_char,
    _flags: c_int,
    _errfunc: Option<extern "C" fn(*const c_char, c_int) -> c_int>,
    pglob: *mut GlobHead,
) -> c_int {
    // 「没匹配到」：调用方按空列表处理，不会去碰后面的字段。
    if !pglob.is_null() {
        unsafe {
            (*pglob).gl_pathc = 0;
            (*pglob).gl_pathv = std::ptr::null_mut();
            (*pglob).gl_offs = 0;
        }
    }
    GLOB_NOMATCH
}

#[no_mangle]
pub extern "C" fn globfree(_pglob: *mut GlobHead) {}

type IconvT = *mut c_void;
type IconvFn = unsafe extern "C" fn(
    IconvT,
    *mut *mut c_char,
    *mut usize,
    *mut *mut c_char,
    *mut usize,
) -> usize;

const ICONV_FAIL: usize = usize::MAX;

#[no_mangle]
pub extern "C" fn iconv_open(_tocode: *const c_char, _fromcode: *const c_char) -> IconvT {
    unsafe { *__errno() = EINVAL };
    ICONV_FAIL as IconvT
}

#[no_mangle]
pub extern "C" fn iconv_close(_cd: IconvT) -> c_int {
    // 打开就失败了，关一个无效句柄按成功返回，免得 FFmpeg 再报一次错。
    0
}

#[no_mangle]
pub extern "C" fn iconv(
    _cd: IconvT,
    _inbuf: *mut *mut c_char,
    _inbytesleft: *mut usize,
    _outbuf: *mut *mut c_char,
    _outbytesleft: *mut usize,
) -> usize {
    unsafe { *__errno() = EINVAL };
    ICONV_FAIL
}

/// miniquad 的 JNI 入口（`QuadNative.activityOnCreate`）期望「主 crate」提供 `quad_main`
/// 符号——正常由 cargo-quad 注入（`native/android/mod_inject.rs`）。我们不走 QuadNative
/// Activity（Tauri 用自己的 WryActivity，渲染只在 headless 进程里走 `Window::from_config`），
/// 但这个未定义符号会让整个 `libdpr_lib.so` 在 dlopen 时直接失败，所以给个空实现。
#[no_mangle]
pub extern "C" fn quad_main() {
    // 游玩 / 预览窗口是 :play 进程里的独立 Activity：参数由 PlayBridge 放好，
    // 这里在 UI 线程上把 GL 窗口拉起来（没请求时直接返回，不给 Tauri 主进程添乱）。
    crate::play_window::run_pending();
}

/// 只是让上面那个函数指针类型有个落点，避免 unused 警告。
#[allow(dead_code)]
const _ICONV_FN_TYPO_GUARD: Option<IconvFn> = None;
