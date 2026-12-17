// The main window, for the custom title bar. Onda draws its own window
// controls because the native frame is off (decorations: false).

import { getCurrentWindow } from "@tauri-apps/api/window";
import type { UnlistenFn } from "@tauri-apps/api/event";

const appWindow = () => getCurrentWindow();

export const minimize = () => appWindow().minimize();
export const toggleMaximize = () => appWindow().toggleMaximize();
export const close = () => appWindow().close();
export const isMaximized = () => appWindow().isMaximized();

/** Calls `handler` with the maximized state whenever the window is resized. */
export const onMaximizedChange = (handler: (maximized: boolean) => void): Promise<UnlistenFn> =>
  appWindow().onResized(async () => handler(await isMaximized()));
