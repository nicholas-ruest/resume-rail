import type { Analysis, Benchmark } from "./types";

const escape = (value: string): string => value.replace(/[&<>"']/g, (char) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[char] ?? char));

export function renderRail(analysis: Analysis): string {
  const steps: Array<[string, string, string]> = [
    ["read-config", "Read", "observed"],
    ["write-fix", "Mutate", "receipt"],
    ["run-tests", "Verify", "frontier"],
    ["publish", "External", "locked"]
  ];
  const nodes = steps.map(([id, label, state], index) => {
    const x = 105 + index * 220;
    const selected = analysis.safe_frontier === id;
    return `<g class="rail-node ${state} ${selected ? "selected" : ""}" tabindex="0" role="listitem" aria-label="${escape(label)} step ${selected ? "is the safe resume frontier" : state}">
      <circle cx="${x}" cy="154" r="25"></circle>
      <text x="${x}" y="160" text-anchor="middle">${index + 1}</text>
      <text x="${x}" y="208" text-anchor="middle">${escape(label)}</text>
      ${selected ? `<path class="pulse" d="M ${x - 36} 108 h 72" />` : ""}
    </g>`;
  }).join("");
  return `<svg class="rail" viewBox="0 0 880 260" role="list" aria-labelledby="rail-title rail-desc">
    <title id="rail-title">Effect-aware session recovery rail</title>
    <desc id="rail-desc">Observed reads and receipt-confirmed mutations lead to a safe verification frontier. Publication remains locked.</desc>
    <defs><linearGradient id="flow" x1="0" x2="1"><stop stop-color="#58d7c3"/><stop offset=".58" stop-color="#f2c46d"/><stop offset="1" stop-color="#e36b75"/></linearGradient></defs>
    <path class="track" d="M105 154 C230 80 310 228 435 154 S640 82 765 154" />
    <path class="runner" d="M105 154 C230 80 310 228 435 154 S640 82 765 154" />
    ${nodes}
  </svg>`;
}

export function renderWorkspace(analysis: Analysis, benchmark: Benchmark): string {
  const integrationCards = analysis.integrations.map((item) => `<article class="integration ${item.accepted ? "ok" : "bad"}">
    <div><span>${item.accepted ? "connected" : "rejected"}</span><code>${escape(item.revision.slice(0, 9))}</code></div>
    <h3>${escape(item.name)}</h3><p>${escape(item.role)}</p>
  </article>`).join("");
  return `<main id="workspace">
    <section class="hero"><div><p class="eyebrow">Effect-aware recovery studio</p><h1>Resume the work.<br><em>Not the accident.</em></h1><p class="lede">Import an interrupted agent session, recheck what it read, prove what it changed, and continue at the earliest defensible step.</p></div>
      <div class="status-card"><span class="beacon"></span><p>Recovery supported</p><strong>${escape(analysis.safe_frontier ?? "abstain")}</strong><small>receipt ${escape(analysis.receipt.slice(0, 12))}</small></div></section>
    <section class="rail-card" aria-labelledby="rail-heading"><header><div><p class="eyebrow">Session ${escape(analysis.session_id)}</p><h2 id="rail-heading">Intent → effect → safe frontier</h2></div><div class="zoom-key">Scroll or use + / − to inspect detail</div></header>
      <nv-viewport class="semantic-viewport"><nv-detailset min="0" max="0.7"><div class="overview">4 steps · 1 confirmed mutation · 1 failed verification</div></nv-detailset><nv-detailset min="0.7" max="2.2">${renderRail(analysis)}</nv-detailset><nv-detailset min="2.2" max="10"><div class="receipt-detail"><b>Receipt-confirmed mutation</b><code>write-fix · sha256:8f7e</code><p>The next action reruns verification; it does not write the fix again.</p></div></nv-detailset><nv-zoom-range min="0" max="10" value="1"></nv-zoom-range></nv-viewport>
    </section>
    <section class="evidence-grid"><article><p class="eyebrow">Candidate</p><strong>${analysis.metrics.candidate_safe ? "safe frontier found" : "abstained"}</strong><p>Receipt-confirmed predecessors and current read digests.</p></article><article><p class="eyebrow">Naive baseline</p><strong>${analysis.metrics.baseline_safe ? "supported" : "unsafe continuation"}</strong><p>Would continue after the last planned label without effect checks.</p></article><article><p class="eyebrow">Held out</p><strong>${benchmark.candidate_safe}/${benchmark.held_out} correct</strong><p>+${benchmark.gain_points.toFixed(1)} points; zero duplicate mutations.</p></article></section>
    <section class="actions"><label class="upload">Import trace<input id="trace-file" type="file" accept="application/json" /></label><button id="copy-handoff" type="button">Copy verified handoff</button><button id="reset-demo" class="ghost" type="button">Restore demo</button><p id="notice" role="status" aria-live="polite">Demo trace accepted. Failed imports preserve it.</p></section>
    <section class="integrations"><p class="eyebrow">Execution fabric</p><h2>Every badge is an exercised boundary</h2><div class="integration-grid">${integrationCards}</div></section>
    <footer>Resume Rail is MIT licensed. It proves trace consistency, not the truth or safety of unobserved external effects.</footer>
  </main>`;
}

