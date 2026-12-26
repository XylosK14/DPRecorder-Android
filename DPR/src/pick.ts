// 手机上没法「拖放」谱面，所有拖放入口都改成「点一下调系统文件选择器」。
//
// 安卓的 dialog 插件返回的是 `content://` URI（Android 10 起拿不到真实路径），
// 后端打不开这种地址，所以先交给 Rust 命令 `import_uri` 把流拷进应用自己的
// `tmp/import/` 目录，再把真实路径喂回原来的 `loadChart` / `addChart` 逻辑。
import * as dialog from '@tauri-apps/plugin-dialog';
import { invoke } from '@tauri-apps/api/core';
import { toastError } from './common';

/**
 * 弹系统文件选择器并把选中的谱面变成可用的本地绝对路径。
 * 取消选择时返回 `null`。
 *
 * 不做扩展名过滤：系统选择器列出全部文件，文件是否为合法谱面
 * 交给导入后的 loadChart 检查，不合法时由调用方弹错误提示。
 */
export async function pickChartPath(): Promise<string | null> {
  const picked = await dialog.open({
    title: '选择谱面',
    multiple: false,
    directory: false,
  });
  if (!picked || typeof picked !== 'string') return null;
  return toLocalPath(picked);
}

/** 选文件夹（谱面是文件夹而不是压缩包时用）。安卓上系统不返回目录，直接报错提示。 */
export async function pickChartFolder(): Promise<string | null> {
  const picked = await dialog.open({
    title: '选择谱面文件夹',
    multiple: false,
    directory: true,
  });
  if (!picked || typeof picked !== 'string') return null;
  return toLocalPath(picked);
}

/** 选择器是否正开着（防连点叠窗） */
let picking = false;

async function toLocalPath(picked: string): Promise<string> {
  if (!picked.startsWith('content://') && !picked.startsWith('file://')) {
    return picked;
  }
  try {
    return await invoke<string>('import_uri', { uri: picked });
  } catch (e) {
    toastError(e);
    throw e;
  }
}

/** 通用点击选择：弹系统文件/目录选择器，把选中项（可多个）转成后端能打开的本地路径；取消返回空数组。 */
export async function pickLocalPaths(options?: {
  multiple?: boolean;
  directory?: boolean;
  title?: string;
  filters?: Array<{ name: string; extensions: string[] }>;
}): Promise<string[]> {
  // 同一时刻只允许一个选择器：安卓上连点两下会叠出两个系统选择器，第二个返回时第一个还在等
  if (picking) return [];
  picking = true;
  try {
    const { multiple = false, directory = false, title, filters } = options ?? {};
    const picked = await dialog.open({ multiple, directory, title, filters });
    if (!picked) return [];
    const list = Array.isArray(picked) ? picked : [picked];
    const out: string[] = [];
    for (const item of list) {
      if (typeof item !== 'string') continue;
      // 单个文件拷失败不该把整批都丢掉：提示已经由 toLocalPath 弹过，这里跳过它继续
      try {
        out.push(await toLocalPath(item));
      } catch {
        /* 已提示，忽略这一个 */
      }
    }
    return out;
  } catch (error) {
    // 选择器本身打不开（缺权限、插件异常）：提示一次，返回空数组，别把 rejection 抛给调用方
    toastError(error);
    return [];
  } finally {
    picking = false;
  }
}
