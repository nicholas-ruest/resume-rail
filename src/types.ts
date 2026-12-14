export type StepStatus = "planned" | "running" | "succeeded" | "failed" | "unknown";
export type RecoveryAction = "resume_at" | "verify_first" | "abstain";

export interface IntegrationStatus {
  name: string;
  revision: string;
  role: string;
  accepted: boolean;
  detail: string;
}

export interface Analysis {
  accepted: boolean;
  session_id: string;
  safe_frontier: string | null;
  action: RecoveryAction;
  reasons: string[];
  proposals: Array<{ action: RecoveryAction; step_id: string | null; probability: number; eligible: boolean; reason: string }>;
  integrations: IntegrationStatus[];
  metrics: { total_steps: number; confirmed_mutations: number; stale_reads: number; baseline_safe: boolean; candidate_safe: boolean };
  receipt: string;
  handoff: string;
}

export interface Benchmark {
  calibration: number;
  held_out: number;
  baseline_safe: number;
  candidate_safe: number;
  ambiguous_abstained: number;
  duplicate_mutations: number;
  stale_continuations: number;
  gain_points: number;
  passed: boolean;
}

