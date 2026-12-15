import "./styles.css";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { api, errorMessage } from "./api";
import { IMAGE_EXTENSIONS, isPhotoPath, isVideoPath } from "./lib/links";
import { startProgressRouter } from "./progress";
import { chooseAndOpen, initSession, newMedia, openVideo } from "./session";
import { store } from "./store";
import { canRedo, canUndo, initUndo, onUndoChange, redo, undo } from "./undo";
import { initUpdateUi, launchCheck, launchGate } from "./updates";
import { ensureTextFont } from "./lib/textRender";
import { refreshTextStyles } from "./textOps";
import { importWatermark, refreshLibrary } from "./watermarkOps";
import { $ } from "./ui/dom";
import { addToBatch, initBatchDialog, isBatchOpen, openBatch } from "./ui/batchDialog";
import { initExportBar } from "./ui/exportBar";
import { initHistoryDialog } from "./ui/historyDialog";
import { initLogDialog } from "./ui/logDialog";
import { initCropPanel, initOutputPanel, initTrimPanel } from "./ui/panels";
import { initSettingsDialog } from "./ui/settingsDialog";
import { initStage } from "./ui/stage";
import { initQueue } from "./ui/queue";
import { initStart } from "./ui/start";
import { initTextPanel } from "./ui/textPanel";
import { initFillPanel } from "./ui/fillPanel";
import "./fillOps";
import { shortcut } from "./lib/platform";
import { toast } from "./ui/toast";
import { initWatermarkPanel } from "./ui/watermarkPanel";

async function boot(): Promise<void> {
  // Outside Tauri (plain `npm run dev` in a browser) fall back to a fake backend.
  if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
    await import("./dev/mockTauri");
  }

  const [settings, info, queue] = await Promise.all([api.getSettings(), api.appInfo(), api.queueGet().catch(() => [])]);
  store.settings = settings;
  store.queue = queue;
  store.appVersion = info.version;
  store.encoder = info.encoder;
  store.encoders = info.encoders;
  store.platform = info.platform;
  document.body.dataset.platform = info.platform;
  // Shortcut hints in tooltips follow the OS (⌘Z on a Mac, Ctrl+Z on Windows).
  document.querySelectorAll<HTMLElement>("[title*='⌘']").forEach((el) => (el.title = shortcut(el.title, info.platform)));

  // Splash screen: with automatic updates on, check (and install) BEFORE the app opens.
  await launchGate();

  await refreshLibrary().catch((e) => console.warn("library", e));
  await refreshTextStyles().catch((e) => console.warn("text styles", e));
  store.modules = await api.modulesList().catch(() => []);
  // The text font loads in the background; text is drawn again once it is there.
  void ensureTextFont();
  await startProgressRouter();

  const stage = initStage();
  initSession(stage);
  const { fetchLink } = initStart(openVideo);
  initQueue(fetchLink);
  initCropPanel();
  initTrimPanel(stage);
  initWatermarkPanel();
  initFillPanel(stage);
  initTextPanel();
  initOutputPanel();
  initExportBar();
  initSettingsDialog();
  initHistoryDialog(openVideo);
  initBatchDialog();
  initLogDialog();
  initUpdateUi();
  initUndoUi();

  // While a job runs, the editing panels are frozen.
  store.on("busy", () => {
    document.querySelectorAll<HTMLElement>("#view-editor .card, #view-editor .stage-wrap").forEach((el) => el.toggleAttribute("inert", store.busy));
    ($("#btn-new") as HTMLButtonElement).disabled = store.busy;
  });

  // Space toggles playback.
  document.addEventListener("keydown", (e) => {
    if (e.code !== "Space" || !store.video || e.metaKey || e.ctrlKey || e.altKey) return;
    if ((e.target as HTMLElement)?.matches?.("input[type=text], select, textarea, button, [role=menuitem]")) return;
    e.preventDefault();
    stage.toggle();
  });

  await setupDragAndDrop();

  if (!info.ffmpegFound) {
    toast("ffmpeg wasn't found. Reinstall FillernCut; exporting and previews need it.", { kind: "error", timeout: 0 });
  }

  document.body.classList.remove("booting");
  // Notify mode: check in the background, without holding up the app.
  void launchCheck();
}

/** Undo / Redo: header buttons, ⌘Z / ⇧⌘Z, and the Edit menu items. */
function initUndoUi(): void {
  initUndo();
  const undoBtn = $<HTMLButtonElement>("#btn-undo");
  const redoBtn = $<HTMLButtonElement>("#btn-redo");
  const refresh = () => {
    undoBtn.disabled = store.busy || !canUndo();
    redoBtn.disabled = store.busy || !canRedo();
  };
  onUndoChange(refresh);
  store.on("busy", refresh);
  undoBtn.addEventListener("click", undo);
  redoBtn.addEventListener("click", redo);

  document.addEventListener("keydown", (e) => {
    if (e.key === "F5") return e.preventDefault(); // a reload would throw the edit away
    if (!(e.metaKey || e.ctrlKey) || e.altKey || e.shiftKey && e.key.toLowerCase() !== "z") return;
    if (document.querySelector("dialog[open]")) return;
    const key = e.key.toLowerCase();
    // ⌘N or ⌘R: start over with a new video or photo; ⌘O: open one.
    if (key === "n" || key === "r") {
      e.preventDefault(); // also stops the webview opening a new window / reloading
      if (store.video) void newMedia();
      return;
    }
    if (key === "o") {
      e.preventDefault();
      void chooseAndOpen();
      return;
    }
    if (!store.video) return;
    if (key === "z") {
      e.preventDefault();
      e.shiftKey ? redo() : undo();
    } else if (key === "y" && e.ctrlKey) {
      e.preventDefault();
      redo();
    }
  });
  // On macOS the Edit menu owns ⌘Z and forwards it here.
  void listen("menu-new", () => !document.querySelector("dialog[open]") && void newMedia());
  void listen("menu-open", () => !document.querySelector("dialog[open]") && void chooseAndOpen());
  void listen("menu-undo", () => store.video && !document.querySelector("dialog[open]") && undo());
  void listen("menu-redo", () => store.video && !document.querySelector("dialog[open]") && redo());
}

async function setupDragAndDrop(): Promise<void> {
  const hint = $("#drop-hint");
  try {
    await getCurrentWebview().onDragDropEvent(async (event) => {
      const p = event.payload;
      if (p.type === "enter" || p.type === "over") {
        document.body.classList.add("dragging");
        hint.classList.remove("hidden");
      } else if (p.type === "leave") {
        document.body.classList.remove("dragging");
        hint.classList.add("hidden");
      } else if (p.type === "drop") {
        document.body.classList.remove("dragging");
        hint.classList.add("hidden");
        const videos = p.paths.filter(isVideoPath);
        const images = p.paths.filter((f) => IMAGE_EXTENSIONS.includes(f.slice(f.lastIndexOf(".") + 1).toLowerCase()));
        const photos = images.filter(isPhotoPath);
        const media = [...videos, ...(store.video ? [] : photos)];
        if (isBatchOpen()) addToBatch([...videos, ...photos]);
        else if (media.length > 1 && store.video) openBatch(media);
        else if (media.length > 1) {
          // Several files and nothing open yet: edit the first, then offer to repeat it on the rest.
          if (await openVideo(media[0])) {
            const rest = media.slice(1);
            toast(`Dropped ${media.length} files. Set up the first, then apply it to the other ${rest.length}.`, {
              kind: "info",
              timeout: 20000,
              action: { label: "Batch the rest", onClick: () => openBatch(rest) },
            });
          }
        } else if (media.length === 1) await openVideo(media[0]);
        // Images that weren't opened as the photo to edit become watermarks. (With something
        // already open that is every image: press ⌘N first to edit a photo instead.)
        if (!isBatchOpen()) for (const img of images.filter((f) => !media.includes(f))) await importWatermark(img);
        if (p.paths.length > 0 && videos.length === 0 && images.length === 0) toast("That file type isn\'t supported. Drop a video or a JPG/PNG photo.", { kind: "error" });
      }
    });
  } catch (e) {
    console.warn("Drag & drop unavailable:", errorMessage(e));
  }
}

boot().catch((e) => {
  document.body.classList.remove("booting");
  console.error(e);
  toast(`FillernCut failed to start: ${errorMessage(e)}`, { kind: "error", timeout: 0 });
});
