/** The log (Settings → Troubleshooting → Show log): what the app did, to copy and send along when something fails. */
import { api, errorMessage } from "../api";
import { fileManager } from "../lib/platform";
import { store } from "../store";
import { $, h } from "./dom";
import { toast } from "./toast";

let dialog: HTMLDialogElement;

export async function openLog(): Promise<void> {
  if (!dialog) return;
  const text = h("pre", { class: "log-text", tabindex: 0 }, "Loading…");
  let path = "";
  const load = async () => {
    try {
      const log = await api.logRead();
      path = log.path;
      text.textContent = log.text.trim() || "The log is empty.";
      // The newest entries are at the bottom.
      requestAnimationFrame(() => (text.scrollTop = text.scrollHeight));
    } catch (e) {
      text.textContent = errorMessage(e);
    }
  };
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text.textContent ?? "");
      toast("The log is copied. Paste it where you want to send it.", { kind: "success" });
    } catch {
      // Clipboard refused: select it so ⌘C / Ctrl+C works.
      const range = document.createRange();
      range.selectNodeContents(text);
      getSelection()?.removeAllRanges();
      getSelection()?.addRange(range);
      toast("Press ⌘C (Ctrl+C on Windows) to copy the selected log.", { kind: "info" });
    }
  };
  dialog.replaceChildren(
    h("div", { class: "dialog-head" }, h("h2", {}, "Log"), h("button", { class: "icon-btn", "aria-label": "Close", onclick: () => dialog.close() }, "×")),
    h(
      "p",
      { class: "muted small log-note" },
      "What the app did, newest at the bottom. When something goes wrong, copy it and send it along. It stays on your computer; it holds the links you opened and the downloader's messages, never passwords or cookies.",
    ),
    text,
    h(
      "div",
      { class: "dialog-foot" },
      h("button", { class: "btn small", onclick: () => void load() }, "Refresh"),
      h("button", { class: "btn small", onclick: () => path && void api.revealInFinder(path).catch(() => {}) }, `Show in ${fileManager(store.platform)}`),
      h(
        "button",
        {
          class: "btn small",
          onclick: async () => {
            await api.logClear();
            await load();
          },
        },
        "Clear",
      ),
      h("span", { class: "grow" }),
      h("button", { class: "btn small primary", onclick: () => void copy() }, "Copy log"),
    ),
  );
  if (!dialog.open) dialog.showModal();
  await load();
}

export function initLogDialog(): void {
  dialog = $<HTMLDialogElement>("#log-dialog");
  dialog.addEventListener("click", (e) => e.target === dialog && dialog.close());
}
