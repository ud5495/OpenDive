import type { Settings } from "../types";

/**
 * What happens when a confirmation countdown expires with no user response.
 *
 * Skydive-style default: proceed. Strict safety (or explicit config) denies.
 * The Rust safety gate owns the real decision; this mirrors it for the UI.
 */
export function resolveTimeoutAction(
  agent: Pick<Settings["agent"], "safety_level" | "confirmation">,
): "allow" | "deny" {
  if (agent.safety_level === "strict") {
    return "deny";
  }
  return agent.confirmation.timeout_action;
}

/** Whole seconds remaining until `deadlineMs`, clamped at 0. */
export function remainingSeconds(deadlineMs: number, nowMs: number = Date.now()): number {
  return Math.max(0, Math.ceil((deadlineMs - nowMs) / 1000));
}
