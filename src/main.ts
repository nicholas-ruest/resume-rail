import "@nvidia-elements/viewport/viewport/define.js";
import "@nvidia-elements/viewport/detailset/define.js";
import "@nvidia-elements/viewport/zoom-range/define.js";
import init, { analyze_trace, demo_analysis, held_out_benchmark } from "../pkg/rr_wasm.js";
import { renderWorkspace } from "./render";
import type { Analysis, Benchmark } from "./types";
import "./style.css";

const root = document.querySelector<HTMLElement>("#app");
if (!root) throw new Error("app root is missing");
const appRoot = root;

let lastAccepted: Analysis;
let benchmark: Benchmark;

function bind(): void {
  const file = document.querySelector<HTMLInputElement>("#trace-file");
  const copy = document.querySelector<HTMLButtonElement>("#copy-handoff");
  const reset = document.querySelector<HTMLButtonElement>("#reset-demo");
  const notice = document.querySelector<HTMLElement>("#notice");
  file?.addEventListener("change", async () => {
    const selected = file.files?.[0];
    if (!selected || !notice) return;
    try {
      if (selected.size > 512_000) throw new Error("trace exceeds 512000 bytes");
      const candidate = JSON.parse(analyze_trace(await selected.text())) as Analysis;
      lastAccepted = candidate;
      appRoot.innerHTML = renderWorkspace(lastAccepted, benchmark);
      bind();
      document.querySelector<HTMLElement>("#notice")!.textContent = "Trace accepted and re-evaluated in Rust.";
    } catch (error) {
      notice.textContent = `Import rejected; accepted trace preserved. ${String(error)}`;
      file.value = "";
    }
  });
  copy?.addEventListener("click", async () => {
    await navigator.clipboard.writeText(lastAccepted.handoff);
    if (notice) notice.textContent = "Verified handoff copied.";
  });
  reset?.addEventListener("click", () => {
    lastAccepted = JSON.parse(demo_analysis()) as Analysis;
    appRoot.innerHTML = renderWorkspace(lastAccepted, benchmark);
    bind();
  });
}

async function boot(): Promise<void> {
  appRoot.innerHTML = `<main class="loading"><p class="eyebrow">Loading Rust/WASM recovery engine</p><div class="loading-track"><i></i></div></main>`;
  await init();
  lastAccepted = JSON.parse(demo_analysis()) as Analysis;
  benchmark = JSON.parse(held_out_benchmark()) as Benchmark;
  appRoot.innerHTML = renderWorkspace(lastAccepted, benchmark);
  bind();
}

void boot();

