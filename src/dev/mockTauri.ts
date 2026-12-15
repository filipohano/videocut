/**
 * A fake backend so the UI can be developed and screenshot-tested in a normal
 * browser (`npm run dev`, then open http://localhost:1420). Only ever loaded in
 * dev builds, and only when not running inside Tauri.
 *
 * Sample media comes from `npm run dev:assets` (needs ffmpeg).
 * Query flags:  ?update=1  pretend a newer release exists
 *               ?mode=notify|manual  start with that update mode
 *               ?styles=some  start with a few saved text styles
 *               ?addons=installed  the "Remove text" add-on is already downloaded
 *                 (a TikTok link with /photo/ opens a 3-photo slideshow)
 *               ?queue=items|one|empty  Telegram queues: three channels with links, one
 *                 channel, or channels without links (default: none yet; any name works,
 *                 "private_one" fails)
 */
import { emit } from "@tauri-apps/api/event";
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import type { Channel } from "@tauri-apps/api/core";
import type { MediaInfo, Settings, TextPreset, WatermarkEntry } from "../api";

const params = new URLSearchParams(location.search);
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

const mockPlatform = (params.get("platform") as "macos" | "windows") ?? "macos";
function mockAppInfo() {
  const encoders =
    mockPlatform === "windows"
      ? [{ id: "nvenc", label: "NVIDIA NVENC (GPU)" }, { id: "amf", label: "AMD AMF (GPU)" }, { id: "libx264", label: "CPU (libx264)" }]
      : [{ id: "videotoolbox", label: "Apple VideoToolbox (GPU)" }, { id: "libx264", label: "CPU (libx264)" }];
  const choice = settings.encoder;
  const first = encoders.find((e) => e.id === choice) ?? encoders[0];
  return { version: "0.1.0", platform: mockPlatform, encoder: first.id, encoders, ffmpegFound: true };
}

let settings: Settings = {
  updateMode: (params.get("mode") as Settings["updateMode"]) ?? "notify",
  autoUpdateYtdlp: true,
  cookiesBrowser: null,
  exportDir: null,
  askExportLocation: false,
  exportQuality: 60,
  exportImageQuality: 90,
  encoder: "auto",
};

const entry = (id: string, name: string, file: string, aspect: number, nx: number, ny: number, scale: number, opacity: number, content = { l: 0, t: 0, r: 1, b: 1 }): WatermarkEntry => ({
  id, name, fileName: file, aspect, nx, ny, scale, opacity, content, text: null, path: `/dev/${file}`,
});
let library: WatermarkEntry[] = [
  entry("a", "Brand logo", "logo-a.png", 0.35, 0.74, 0.88, 0.2, 0.9),
  // Wide PNG with lots of transparent margin around the visible part
  entry("p", "Padded logo", "logo-padded.png", 0.5, 0.3, 0.3, 0.5, 1, { l: 0.3, t: 0.3, r: 0.7, b: 0.7 }),
  entry("b", "@filippohano handle", "logo-b.png", 0.2, 0.05, 0.05, 0.3, 0.6),
];

let mockLog = [
  "2026-12-15 10:58:02 [app] FillernCut 0.12.3 started on macos aarch64",
  "2026-12-15 10:58:04 [downloader] Up to date: yt-dlp 2026.12.12",
  "2026-12-15 11:02:11 [download] Link: https://www.instagram.com/reel/DgR-F1ulS-q/?igsh=abc",
  '2026-12-15 11:02:11 [download] Read as: Instagram { url: "https://www.instagram.com/reel/DgR-F1ulS-q/" }',
  "2026-12-15 11:02:11 [download] Running /Users/you/Library/Application Support/FillernCut/bin/yt-dlp --verbose --no-playlist … -- https://www.instagram.com/reel/DgR-F1ulS-q/",
  "2026-12-15 11:02:14 [download] yt-dlp finished (exit status: 1), file: none",
  "    [debug] yt-dlp version stable@2026.12.12 from yt-dlp/yt-dlp [d1e2f3a] (darwin_exe)",
  "    [Instagram] Extracting URL: https://www.instagram.com/reel/DgR-F1ulS-q/",
  "    ERROR: [Instagram] DgR-F1ulS-q: Video info extraction failed: HTTP Error 400: Bad Request",
  "2026-12-15 11:02:14 [download] Failed: Instagram refused the request (HTTP 400), also without your browser login.",
];

// ?addons=installed: the "Remove text" add-on is already downloaded.
let modules = [
  {
    id: "remove-text",
    name: "Remove text (AI)",
    description: "Removes captions and other text from photos and from videos where the picture stands still (photo posts with music, slideshows), and fills in what was behind them. Runs on your computer; nothing is uploaded. Uses MI-GAN by Picsart AI Research (MIT license).",
    bytes: 29_546_882,
    installed: params.get("addons") === "installed",
  },
];

let textPresets: TextPreset[] = params.get("styles") === "some"
  ? [
      { id: "s1", name: "TikTok classic", style: { color: "#ffffff", background: "#000000", bold: true, align: "center", size: 7 } },
      { id: "s2", name: "Yellow note", style: { color: "#000000", background: "#ffd60a", bold: true, align: "left", size: 6 } },
      { id: "s3", name: "Plain white", style: { color: "#ffffff", background: null, bold: true, align: "center", size: 8 } },
    ]
  : [];

let history = [
  { id: "h1", kind: "export", path: "/dev/sample.webm", createdAt: Math.floor(Date.now() / 1000) - 300, title: null, sourceUrl: null, platform: null, bytes: 1_200_000, duration: 9.7, exists: true, thumbPath: "/dev/logo-a.png" },
  { id: "h2", kind: "download", path: "/dev/sample.webm", createdAt: Math.floor(Date.now() / 1000) - 3600, title: "Funny cat", sourceUrl: "https://www.tiktok.com/@a/video/1234567890123456789", platform: "tiktok", bytes: 3_100_000, duration: null, exists: true, thumbPath: "/dev/logo-b.png" },
  { id: "h3", kind: "download", path: "/dev/gone.mp4", createdAt: Math.floor(Date.now() / 1000) - 90000, title: null, sourceUrl: "https://x.com/jack/status/20", platform: "twitter", bytes: 800_000, duration: null, exists: false, thumbPath: null },
];

const nowSeconds = () => Math.floor(Date.now() / 1000);
const queueMode = params.get("queue") ?? "fresh";
const sampleItems = [
  { id: 1, url: "https://www.instagram.com/reel/C1a2B3c4D5e", platform: "instagram", addedAt: nowSeconds() - 120 },
  { id: 2, url: "https://www.tiktok.com/@someone/video/7123456789012345678", platform: "tiktok", addedAt: nowSeconds() - 3 * 3600 },
  { id: 3, url: "https://x.com/jack/status/20", platform: "twitter", addedAt: nowSeconds() - 30 * 3600 },
  { id: 4, url: "https://www.youtube.com/watch?v=dQw4w9WgXcQ", platform: "youtube", addedAt: nowSeconds() - 2 * 86400 },
];
type MockQueue = { id: number; channel: string; items: typeof sampleItems; lastRefreshed: number | null };
// ?queue=items: three channels with links; ?queue=one: one channel; ?queue=empty: channels without links.
let queues: MockQueue[] = [];
let nextQueueId = 1;
const mockQueue = (channel: string, items: typeof sampleItems, ago: number): MockQueue => ({ id: nextQueueId++, channel, items, lastRefreshed: nowSeconds() - ago });
if (queueMode === "items" || queueMode === "one" || queueMode === "empty") {
  queues.push(mockQueue("my_links", queueMode === "empty" ? [] : sampleItems.slice(0, 3), 60));
}
if (queueMode === "items" || queueMode === "empty") {
  queues.push(mockQueue("work_clips", queueMode === "empty" ? [] : [sampleItems[3], { ...sampleItems[0], id: 9, url: "https://www.instagram.com/reel/Zx9Qw8ErTyU" }], 600));
  queues.push(mockQueue("funny_stuff", queueMode === "empty" ? [] : [sampleItems[1]], 900));
}
const findQueue = (id: number) => {
  const q = queues.find((x) => x.id === id);
  if (!q) throw "That queue isn't there any more.";
  return q;
};

const cancelled = new Set<string>();

async function simulate(job: string, message: string, ms: number): Promise<void> {
  cancelled.delete(job);
  const steps = 24;
  for (let i = 0; i <= steps; i++) {
    if (cancelled.has(job)) throw "Cancelled";
    await emit("job-progress", { job, fraction: i / steps, message });
    await sleep(ms / steps);
  }
}

function probe(url: string): Promise<MediaInfo> {
  if (/\.(jpe?g|png|webp)$/i.test(url)) {
    return new Promise((resolve, reject) => {
      const img = new Image();
      img.onload = () =>
        resolve({ width: img.naturalWidth, height: img.naturalHeight, duration: 0, fps: null, isImage: true, bitrate: null, videoCodec: "mjpeg", hasAudio: false, audioCodec: null });
      img.onerror = () => reject("Couldn't read that file as a photo. Run `npm run dev:assets` to create sample media.");
      img.src = url;
    });
  }
  return new Promise((resolve, reject) => {
    const v = document.createElement("video");
    v.preload = "metadata";
    v.onloadedmetadata = () =>
      resolve({ width: v.videoWidth, height: v.videoHeight, duration: v.duration, fps: 30, isImage: false, bitrate: 600_000, videoCodec: "h264", hasAudio: true, audioCodec: "aac" });
    v.onerror = () => reject("Couldn't read that file as a video. Run `npm run dev:assets` to create sample media.");
    v.src = url;
  });
}

mockWindows("main");
mockIPC(
  async (cmd, args) => {
    const a = (args ?? {}) as Record<string, any>;
    switch (cmd) {
      case "app_info":
        return mockAppInfo();
      case "get_settings":
        return settings;
      case "save_settings":
        settings = a.settings;
        return settings;
      case "library_list":
        return library;
      case "library_add": {
        const e = entry(crypto.randomUUID(), "New watermark", "logo-a.png", 0.35, 0.77, 0.85, 0.2, 1);
        library = [...library, e];
        return e;
      }
      case "library_update": {
        library = library.map((e) => (e.id === a.id ? { ...e, ...a.patch } : e));
        return library.find((e) => e.id === a.id);
      }
      case "library_remove":
        library = library.filter((e) => e.id !== a.id);
        return null;
      case "probe_media":
        return probe(a.path);
      case "make_preview":
        return a.path;
      case "default_save_path":
        return `/Users/you/Movies/FillernCut/Finished/2026-10-01_15-42-07.${a.ext ?? "mp4"}`;
      case "export_dir":
        return "/Users/you/Movies/FillernCut/Finished";
      case "estimate_export": {
        const s = a.spec;
        const c = s.crop ?? { w: s.sourceWidth, h: s.sourceHeight };
        if (s.imageFormat) return { videoBitrate: 0, bytes: Math.round(c.w * c.h * (s.imageFormat === "png" ? 1.6 : 0.04 + 0.5 * Math.pow(s.quality / 100, 2.2))) };
        const secs = (s.trimEnd ?? s.sourceDuration) - (s.trimStart ?? 0);
        const rate = (s.sourceBitrate ?? 2_000_000) * Math.pow((c.w * c.h) / (s.sourceWidth * s.sourceHeight), 0.85) * Math.pow(2, (s.quality - 50) / 25);
        return { videoBitrate: Math.round(rate), bytes: Math.round(((rate + 128_000) * secs) / 8) };
      }
      case "library_add_text": {
        const e = { ...entry(crypto.randomUUID(), String(a.style.text).split("\n")[0].slice(0, 28), "logo-b.png", 0.2, 0.5, 0.85, 0.4, 1), text: a.style };
        library = [...library, e];
        return e;
      }
      case "library_replace_text": {
        library = library.map((e) => (e.id === a.id ? { ...e, text: a.style, name: String(a.style.text).split("\n")[0].slice(0, 28) } : e));
        return library.find((e) => e.id === a.id);
      }
      case "export_video":
        // Tests read back what would have been exported.
        (window as unknown as { __lastExport?: unknown }).__lastExport = a.spec;
        await simulate("export", "Exporting…", 3000);
        return a.spec.output;
      case "log_read":
        return { text: mockLog.join("\n"), path: "/Users/you/Library/Application Support/FillernCut/logs/fillerncut.log" };
      case "log_clear":
        mockLog = ["2026-12-15 11:00:00 [app] Log cleared (FillernCut 0.12.3)"];
        return null;
      case "log_note":
        mockLog.push(`2026-12-15 11:05:00 [${a.area}] ${a.message}`);
        return null;
      case "modules_list":
        return modules;
      case "module_install": {
        await simulate(`module-${a.id}`, "Downloading…", 2500);
        modules = modules.map((m) => (m.id === a.id ? { ...m, installed: true } : m));
        return modules.find((m) => m.id === a.id);
      }
      case "module_remove":
        modules = modules.map((m) => (m.id === a.id ? { ...m, installed: false } : m));
        return modules.find((m) => m.id === a.id);
      case "analyze_stills":
        await sleep(400);
        if (String(a.path).includes("slides")) return { kind: "slides", segments: [{ start: 0, end: 2 }, { start: 2, end: 4 }, { start: 4, end: 6 }] };
        if (String(a.path).includes("still")) return { kind: "still" };
        return { kind: "moving" };
      case "inpaint_fill": {
        await sleep(900);
        // Pretend: a translucent patch over the box (the real fill is tested in Rust).
        const b = a.boxes[0];
        (window as unknown as { __fills?: unknown[] }).__fills = [...((window as unknown as { __fills?: unknown[] }).__fills ?? []), a];
        return { path: "/dev/fill-patch.png", x: b.x, y: b.y, w: b.w, h: b.h, wholeBox: !a.letters ? false : b.w * b.h < 400 };
      }
      case "save_text_image": {
        // The pictures of text boxes, kept so a test can look at what would be burned in.
        const w = window as unknown as { __textImages?: string[] };
        (w.__textImages ??= []).push(String(a.pngBase64));
        return `/dev/texts/${w.__textImages.length}.png`;
      }
      case "text_presets_list":
        return textPresets;
      case "text_presets_save": {
        const name = String(a.name).trim();
        if (!name) throw "Give the style a name";
        const saved = { id: crypto.randomUUID(), name, style: a.style };
        textPresets = [...textPresets.filter((p) => p.name.toLowerCase() !== name.toLowerCase()), saved];
        return saved;
      }
      case "text_presets_remove":
        textPresets = textPresets.filter((p) => p.id !== a.id);
        return null;
      case "download_link":
        await simulate("download", "Downloading…", 2400);
        // A TikTok photo post (…/photo/…) comes as a slideshow, like the real app builds it.
        if (String(a.url).includes("/photo/")) return { path: "/dev/slides.mp4", platform: "tiktok", title: null, note: null };
        return { path: "/dev/sample.webm", platform: "tiktok", title: null, note: null };
      case "queue_get":
        return queues;
      case "queue_refresh": {
        const q = findQueue(a.id);
        q.lastRefreshed = nowSeconds();
        return { view: q, added: 0 };
      }
      case "queue_add": {
        await sleep(500);
        const name = String(a.input).trim().replace(/^@|^https?:\/\/t\.me\/(s\/)?/, "");
        if (!/^[A-Za-z][A-Za-z0-9_]{4,31}$/.test(name)) throw "That isn't a Telegram channel name. It should look like @my_links or https://t.me/my_links (5–32 letters, digits or underscores).";
        const existing = queues.find((q) => q.channel.toLowerCase() === name.toLowerCase());
        if (existing) throw `t.me/${existing.channel} is already one of your queues.`;
        if (queues.length >= 20) throw "You can have at most 20 queues. Remove one you don't use first.";
        if (name === "private_one") throw `Couldn't read any posts from t.me/${name}. The channel has to be public (it needs a username: Channel settings → Channel type → Public) and have at least one post.`;
        const q = mockQueue(name, sampleItems.slice(0, 2).map((i) => ({ ...i })), 0);
        queues = [...queues, q];
        return { view: q, added: 2 };
      }
      case "queue_remove_item": {
        const q = findQueue(a.queue);
        q.items = q.items.filter((i) => i.id !== a.item);
        return q;
      }
      case "queue_restore_item": {
        const q = findQueue(a.queue);
        if (!q.items.some((i) => i.url === a.item.url)) q.items = [...q.items, a.item].sort((x, y) => x.addedAt - y.addedAt);
        return q;
      }
      case "queue_fetch_older": {
        await sleep(700);
        const q = findQueue(a.id);
        const older = { id: 900 + q.id, url: "https://www.instagram.com/reel/OldOne123/", platform: "instagram", addedAt: nowSeconds() - 40 * 86400 };
        const added = q.items.some((i) => i.url === older.url) ? 0 : 1;
        if (added) q.items = [older, ...q.items];
        return { view: q, added };
      }
      case "queue_backups":
        return [
          { name: "queue-2026-12-15.json", savedAt: nowSeconds() - 3600, queues: 3, links: 6 },
          { name: "queue-2026-12-14_18-02-11-before-remove.json", savedAt: nowSeconds() - 86400, queues: 4, links: 31 },
          { name: "queue-2026-12-14.json", savedAt: nowSeconds() - 30 * 3600, queues: 4, links: 29 },
        ];
      case "queue_restore_backup": {
        if (!queues.some((q) => q.channel === "old_channel")) queues = [...queues, mockQueue("old_channel", sampleItems.slice(1, 3), 99)];
        return { restored: { queues: 1, links: 2 }, queues };
      }
      case "queue_delete":
        queues = queues.filter((q) => q.id !== a.id);
        return null;
      case "history_list":
        return history;
      case "history_remove":
        history = history.filter((e) => e.id !== a.id);
        return null;
      case "history_clear":
        history = [];
        return null;
      case "discard_download":
        return true;
      case "cancel_job":
        cancelled.add(a.job);
        return null;
      case "ytdlp_version":
        return "2026.09.28";
      case "update_ytdlp":
        await sleep(800);
        return "2026.09.30";
      case "reveal_in_finder":
      case "open_url":
      case "plugin:process|restart":
      case "plugin:resources|close":
        return null;
      case "plugin:dialog|open":
        if (a.options?.multiple) return ["/dev/sample2.webm", "/dev/sample3.webm"];
        return (a.options?.filters?.[0]?.name === "Image" ? "/dev/logo-a.png" : "/dev/sample.webm") as string;
      case "plugin:dialog|save":
        return "/Users/you/Movies/sample-cut.mp4";
      case "plugin:dialog|ask":
        return true;
      case "plugin:dialog|message":
        // The real dialog answers with the label of the button pressed (custom labels, or "Yes").
        return a.buttons?.OkCancelCustom?.[0] ?? a.buttons?.OkCustom ?? "Yes";
      case "plugin:updater|check":
        if (params.get("slow")) await sleep(Number(params.get("slow")));
        if (params.get("fail")) throw "network unreachable";
        return params.get("update")
          ? { rid: 1, currentVersion: "0.1.0", version: "0.2.0", date: "2026-10-01T10:00:00Z", body: "Faster exports and a bigger preview.", rawJson: {} }
          : null;
      case "plugin:updater|download": {
        const ch = a.onEvent as Channel<any>;
        ch.onmessage({ event: "Started", data: { contentLength: 1000 } });
        for (let i = 0; i < 10; i++) {
          await sleep(120);
          ch.onmessage({ event: "Progress", data: { chunkLength: 100 } });
        }
        ch.onmessage({ event: "Finished" });
        return null;
      }
      case "plugin:updater|install":
        return null;
      default:
        console.warn("[mock] unhandled command", cmd, args);
        return null;
    }
  },
  { shouldMockEvents: true },
);

// Serve /dev/* assets as-is; anything else would be a real file path.
(window as any).__TAURI_INTERNALS__.convertFileSrc = (p: string) => (p.startsWith("/dev/") ? p : `/missing${p}`);
