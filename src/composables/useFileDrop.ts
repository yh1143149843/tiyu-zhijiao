import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/** Rust 端转发的拖拽事件负载 */
export interface DropPayload {
  type: "enter" | "over" | "leave" | "drop";
  paths?: string[];
}

/**
 * 统一文件拖拽监听:Rust 端 WindowEvent::DragDrop 已转发为 app-dragdrop 事件,
 * 任何页面注册后即可接收拖入的文件路径。
 * 返回取消监听函数。
 */
export function useFileDrop(onEvent: (ev: DropPayload) => void): () => void {
  let un: UnlistenFn | undefined;
  listen<DropPayload>("app-dragdrop", (e) => {
    try {
      onEvent(e.payload);
    } catch {
      /* 页面已卸载等场景忽略 */
    }
  })
    .then((f) => {
      un = f;
    })
    .catch(() => undefined);
  return () => {
    un?.();
  };
}
