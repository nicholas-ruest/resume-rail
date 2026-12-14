import { expect, test } from "@playwright/test";

function observeBrowserFailures(page: import("@playwright/test").Page): string[] {
  const failures: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") failures.push(`console: ${message.text()}`);
  });
  page.on("pageerror", (error) => failures.push(`page: ${error.message}`));
  page.on("requestfailed", (request) => {
    failures.push(`request: ${request.method()} ${request.url()} ${request.failure()?.errorText ?? "unknown"}`);
  });
  return failures;
}

test("happy path shows effect-safe frontier and real semantic viewport", async ({ page }) => {
  const failures = observeBrowserFailures(page);
  await page.goto("");
  await expect(page.getByRole("heading", { name: /resume the work/i })).toBeVisible();
  await expect(page.locator("nv-viewport")).toBeVisible();
  await expect(page.getByText("run-tests", { exact: true })).toBeVisible();
  await expect(page.getByText("36/36 correct")).toBeVisible();
  expect(failures).toEqual([]);
  await page.screenshot({ path: "evidence/screenshots/desktop.png", fullPage: true, animations: "disabled" });
});

test("adversarial input is rejected and preserves the accepted session", async ({ page }) => {
  await page.goto("");
  const before = await page.locator(".status-card strong").textContent();
  await page.locator("#trace-file").setInputFiles({ name: "bad.json", mimeType: "application/json", buffer: Buffer.from('{"version":999}') });
  await expect(page.getByRole("status")).toContainText("Import rejected; accepted trace preserved");
  await expect(page.locator(".status-card strong")).toHaveText(before ?? "run-tests");
});

test("reload restores deterministic demo receipt", async ({ page }) => {
  await page.goto("");
  const receipt = await page.locator(".status-card small").textContent();
  await page.reload();
  await expect(page.locator(".status-card small")).toHaveText(receipt ?? "");
});

test("a valid imported envelope is accepted through the Rust boundary", async ({ page }) => {
  await page.goto("");
  const trace = {
    version: 1,
    source: "browser-test",
    session_id: "imported-browser-42",
    captured_root: "/workspace/cognitum",
    current_root: "/workspace/cognitum",
    steps: [
      { id: "read-config", label: "Read deployment contract", kind: "read", status: "succeeded", dependencies: [], resources: ["deploy.toml"], receipt_id: null },
      { id: "write-fix", label: "Write bounded retry fix", kind: "mutation", status: "succeeded", dependencies: ["read-config"], resources: ["src/retry.rs"], receipt_id: "receipt-fix" },
      { id: "run-tests", label: "Run exact-head tests", kind: "verify", status: "failed", dependencies: ["write-fix"], resources: ["src/retry.rs"], receipt_id: null },
      { id: "publish", label: "Publish only after verification", kind: "external", status: "planned", dependencies: ["run-tests"], resources: [], receipt_id: null }
    ],
    resources: [
      { id: "deploy.toml", captured_digest: "a1", current_digest: "a1", trusted_root: "/workspace/cognitum" },
      { id: "src/retry.rs", captured_digest: "b2", current_digest: "b2", trusted_root: "/workspace/cognitum" }
    ],
    receipts: [{ id: "receipt-fix", step_id: "write-fix", effect_hash: "sha256:8f7e", confirmed: true }]
  };
  const provider_evidence = [
    { provider: "copilot", payload: { directoryGranted: "/workspace/cognitum", logicalRequestId: "browser-42", websocketAttemptIndex: 1, mcpDeadlineMs: 300000, compactionFrontier: 2 } },
    { provider: "ruflo", payload: { taskId: "browser-task", event: "failed", stepId: "run-tests", sequence: 4 } },
    { provider: "metaharness", payload: { genome: { id: "browser-g1" }, evaluationDigest: "sha256:bbbbbbbbbbbbbbbb", stepId: "run-tests", evaluator: "stable-exact-head" } },
    { provider: "dream-machine", payload: { readSet: ["deploy.toml"], writeSet: ["src/retry.rs"], evaluationSha: "browser-candidate" } }
  ];

  await page.locator("#trace-file").setInputFiles({
    name: "accepted-envelope.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify({ trace, provider_evidence }))
  });

  await expect(page.getByRole("status")).toHaveText("Trace accepted and re-evaluated in Rust.");
  await expect(page.getByText("Session imported-browser-42", { exact: true })).toBeVisible();
  await expect(page.locator(".status-card strong")).toHaveText("run-tests");
  await expect(page.locator(".integration.bad")).toHaveCount(0);
});

test("rail nodes retain visible keyboard focus order", async ({ page }) => {
  await page.goto("");
  const nodes = page.locator(".rail-node");
  await expect(nodes).toHaveCount(4);
  await nodes.first().focus();
  await expect(nodes.first()).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(nodes.nth(1)).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(nodes.nth(2)).toBeFocused();
  await expect(nodes.nth(2)).toHaveAttribute("aria-label", /safe resume frontier/);
});

test("reduced-motion preference collapses decorative animation", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.goto("");
  await expect(page.locator(".runner")).toBeVisible();
  const motion = await page.locator(".runner").evaluate((element) => {
    const style = getComputedStyle(element);
    return { duration: style.animationDuration, iterations: style.animationIterationCount };
  });
  expect(motion.duration).not.toBe("5s");
  expect(motion.iterations).toBe("1");
});

test("mobile workflow remains usable and has no horizontal overflow", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("");
  await expect(page.getByRole("heading", { name: /resume the work/i })).toBeVisible();
  const overflow = await page.evaluate(() => ({
    pixels: document.documentElement.scrollWidth - document.documentElement.clientWidth,
    elements: [...document.querySelectorAll("body *")]
      .filter((element) => element.getBoundingClientRect().right > document.documentElement.clientWidth)
      .map((element) => `${element.tagName.toLowerCase()}.${element.className}`)
      .slice(0, 8)
  }));
  expect(overflow, `overflowing elements: ${overflow.elements.join(", ")}`).toEqual({ pixels: 0, elements: [] });
  await page.screenshot({ path: "evidence/screenshots/mobile.png", fullPage: true, animations: "disabled" });
});

