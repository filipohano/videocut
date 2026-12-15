/** Typed wrappers around the Rust commands (src-tauri/src). */
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Platform = "tiktok" | "instagram" | "twitter" | "youtube";
export type UpdateMode = "auto" | "notify" | "manual";
export type CookieBrowser = "safari" | "chrome" | "firefox" | "brave" | "edge";

export interface MediaInfo {
  width: number;
  height: number;
  duration: number;
  fps: number | null;
  /** a still photo (JPG/PNG/WebP), not a video */
  isImage: boolean;
  /** video bitrate, bits/s */
  bitrate: number | null;
  videoCodec: string | null;
  hasAudio: boolean;
  audioCodec: string | null;
}

export interface ContentBox {
  l: number;
  t: number;
  r: number;
  b: number;
}

export interface TextStyle {
  text: string;
  fontFamily: string;
  bold: boolean;
  italic: boolean;
  color: string;
  outline: boolean;
  outlineColor: string;
  shadow: boolean;
  align: "left" | "center" | "right";
}

export interface WatermarkEntry {
  id: string;
  name: string;
  fileName: string;
  /** image height / width */
  aspect: number;
  /** where the visible (non-transparent) part sits inside the image */
  content: ContentBox;
  /** set for text watermarks */
  text: TextStyle | null;
  nx: number;
  ny: number;
  scale: number;
  opacity: number;
  path: string;
}

export interface WatermarkPatch {
  name?: string;
  nx?: number;
  ny?: number;
  scale?: number;
  opacity?: number;
}

export interface Settings {
  updateMode: UpdateMode;
  autoUpdateYtdlp: boolean;
  cookiesBrowser: CookieBrowser | null;
  exportDir: string | null;
  askExportLocation: boolean;
  exportQuality: number;
  exportImageQuality: number;
  /** "auto" or an encoder id from `AppInfo.encoders`. */
  encoder: string;
}

export interface AppInfo {
  version: string;
  platform: "macos" | "windows" | "linux";
  /** The encoder exports use first: an encoder id, or "none". */
  encoder: string;
  /** Encoders that work on this machine. */
  encoders: { id: string; label: string }[];
  ffmpegFound: boolean;
}

export interface DownloadResult {
  path: string;
  platform: Platform;
  title: string | null;
  /** Something worth telling the user about how the download went (e.g. music left out). */
  note: string | null;
}

export interface QueueItem {
  id: number;
  url: string;
  platform: Platform;
  /** When it was posted in the channel, Unix seconds */
  addedAt: number;
}

/** A copy of the Telegram queues kept by the app (every day, and before big changes). */
export interface QueueBackup {
  name: string;
  /** Unix seconds */
  savedAt: number;
  queues: number;
  links: number;
}

export interface QueueView {
  /** Never reused, so it always means the same queue. */
  id: number;
  /** The Telegram channel this queue reads. */
  channel: string;
  items: QueueItem[];
  /** Unix seconds */
  lastRefreshed: number | null;
}

export interface QueueRefresh {
  view: QueueView;
  /** Links that weren't in the queue before. */
  added: number;
}

/** A picture burned into the video: a watermark, or the picture of a text box. */
export interface OverlaySpec {
  path: string;
  nx: number;
  ny: number;
  scale: number;
  opacity: number;
  content: ContentBox;
}

/** A saved look for text boxes. */
export interface TextPreset {
  id: string;
  name: string;
  style: { color: string; background: string | null; bold: boolean; align: "left" | "center" | "right"; size: number };
}

/** A downloadable add-on (Settings → Add-ons). */
export interface ModuleView {
  id: string;
  name: string;
  description: string;
  bytes: number;
  installed: boolean;
}

/** A rectangle in pixels of the full (uncropped) frame. */
export interface PixelRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** Whether a video's picture stands still, and where each photo of a slideshow is. */
export type Stillness = { kind: "still" } | { kind: "moving" } | { kind: "slides"; segments: { start: number; end: number }[] };

export interface FillResult {
  /** PNG (with transparency) of the filled area */
  path: string;
  x: number;
  y: number;
  w: number;
  h: number;
  /** No caption letters were found, so the whole box was filled */
  wholeBox: boolean;
}

/** A filled area for the exporter: laid over the uncropped frame, from `start` until just before `end`. */
export interface FillPatchSpec {
  path: string;
  x: number;
  y: number;
  start: number | null;
  end: number | null;
}

export interface ExportSpec {
  input: string;
  output: string;
  sourceWidth: number;
  sourceHeight: number;
  sourceDuration: number;
  hasAudio: boolean;
  audioCodec: string | null;
  crop: { x: number; y: number; w: number; h: number } | null;
  trimStart: number | null;
  trimEnd: number | null;
  /** Watermarks, then text boxes, drawn in this order. */
  watermarks: OverlaySpec[];
  /** Filled-in areas ("Remove text"), laid over the picture before it is cropped. */
  fills: FillPatchSpec[];
  sourceBitrate: number | null;
  fps: number | null;
  /** set for photos: export a single JPG/PNG */
  imageFormat: "jpg" | "png" | null;
  /** video: 1..100, 50 ≈ the source's own bitrate. photo (JPG): JPEG quality */
  quality: number;
}

export interface HistoryEntry {
  id: string;
  kind: "download" | "export";
  path: string;
  /** unix seconds */
  createdAt: number;
  title: string | null;
  sourceUrl: string | null;
  platform: string | null;
  bytes: number | null;
  duration: number | null;
  /** does the video file still exist? */
  exists: boolean;
  thumbPath: string | null;
}

export interface Estimate {
  videoBitrate: number;
  bytes: number;
}

export interface JobProgress {
  job: "download" | "export" | "preview" | "slideshow" | `module-${string}`;
  fraction: number | null;
  message: string | null;
}

/** The error text the backend uses when the user pressed Cancel. */
export const CANCELLED = "Cancelled";

export function errorMessage(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return String(e);
}

export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
  probeMedia: (path: string) => invoke<MediaInfo>("probe_media", { path }),
  makePreview: (path: string, hasAudio: boolean, duration: number) =>
    invoke<string>("make_preview", { path, hasAudio, duration }),
  defaultSavePath: (ext?: "mp4" | "jpg" | "png") => invoke<string>("default_save_path", { ext: ext ?? null }),
  exportDir: () => invoke<string>("export_dir"),
  estimateExport: (spec: ExportSpec) => invoke<Estimate>("estimate_export", { spec }),
  exportVideo: (spec: ExportSpec) => invoke<string>("export_video", { spec }),
  cancelJob: (job: string) => invoke<void>("cancel_job", { job }),
  revealInFinder: (path: string) => invoke<void>("reveal_in_finder", { path }),
  logRead: () => invoke<{ text: string; path: string }>("log_read"),
  logClear: () => invoke<void>("log_clear"),
  logNote: (area: string, message: string) => invoke<void>("log_note", { area, message }),
  openUrl: (url: string) => invoke<void>("open_url", { url }),

  downloadLink: (url: string) => invoke<DownloadResult>("download_link", { url }),
  discardDownload: (path: string) => invoke<boolean>("discard_download", { path }),

  queueGet: () => invoke<QueueView[]>("queue_get"),
  queueAdd: (input: string) => invoke<QueueRefresh>("queue_add", { input }),
  queueRefresh: (id: number) => invoke<QueueRefresh>("queue_refresh", { id }),
  queueRemoveItem: (queue: number, item: number) => invoke<QueueView>("queue_remove_item", { queue, item }),
  queueDelete: (id: number) => invoke<void>("queue_delete", { id }),
  queueRestoreItem: (queue: number, item: QueueItem) => invoke<QueueView>("queue_restore_item", { queue, item }),
  queueFetchOlder: (id: number) => invoke<QueueRefresh>("queue_fetch_older", { id }),
  queueBackups: () => invoke<QueueBackup[]>("queue_backups"),
  queueRestoreBackup: (name: string) =>
    invoke<{ restored: { queues: number; links: number }; queues: QueueView[] }>("queue_restore_backup", { name }),

  libraryList: () => invoke<WatermarkEntry[]>("library_list"),
  libraryAdd: (path: string) => invoke<WatermarkEntry>("library_add", { path }),
  libraryUpdate: (id: string, patch: WatermarkPatch) =>
    invoke<WatermarkEntry>("library_update", { id, patch }),
  libraryRemove: (id: string) => invoke<void>("library_remove", { id }),
  libraryAddText: (pngBase64: string, style: TextStyle) => invoke<WatermarkEntry>("library_add_text", { pngBase64, style }),
  libraryReplaceText: (id: string, pngBase64: string, style: TextStyle) =>
    invoke<WatermarkEntry>("library_replace_text", { id, pngBase64, style }),

  modulesList: () => invoke<ModuleView[]>("modules_list"),
  moduleInstall: (id: string) => invoke<ModuleView>("module_install", { id }),
  moduleRemove: (id: string) => invoke<ModuleView>("module_remove", { id }),
  analyzeStills: (path: string, duration: number) => invoke<Stillness>("analyze_stills", { path, duration }),
  inpaintFill: (path: string, time: number | null, boxes: PixelRect[], letters: boolean, under: FillPatchSpec[]) =>
    invoke<FillResult>("inpaint_fill", { path, time, boxes, letters, under }),

  saveTextImage: (pngBase64: string) => invoke<string>("save_text_image", { pngBase64 }),
  textPresetsList: () => invoke<TextPreset[]>("text_presets_list"),
  textPresetsSave: (name: string, style: TextPreset["style"]) => invoke<TextPreset>("text_presets_save", { name, style }),
  textPresetsRemove: (id: string) => invoke<void>("text_presets_remove", { id }),

  historyList: () => invoke<HistoryEntry[]>("history_list"),
  historyRemove: (id: string) => invoke<void>("history_remove", { id }),
  historyClear: () => invoke<void>("history_clear"),

  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<Settings>("save_settings", { settings }),
  ytdlpVersion: () => invoke<string>("ytdlp_version"),
  updateYtdlp: () => invoke<string>("update_ytdlp"),
};

export function onProgress(cb: (p: JobProgress) => void): Promise<UnlistenFn> {
  return listen<JobProgress>("job-progress", (e) => cb(e.payload));
}
