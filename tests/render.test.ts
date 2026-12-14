import { describe, expect, it } from "vitest";
import { renderRail } from "../src/render";
import type { Analysis } from "../src/types";

const analysis: Analysis = { accepted: true, session_id: "s", safe_frontier: "run-tests", action: "resume_at", reasons: [], proposals: [], integrations: [], metrics: { total_steps: 4, confirmed_mutations: 1, stale_reads: 0, baseline_safe: false, candidate_safe: true }, receipt: "abc", handoff: "{}" };

describe("recovery rail", () => {
  it("marks the Rust-selected frontier", () => expect(renderRail(analysis)).toContain("safe resume frontier"));
  it("escapes presentation labels", () => expect(renderRail({ ...analysis, session_id: "<x>" })).not.toContain("<x>"));
});

