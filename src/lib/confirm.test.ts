import { describe, expect, it } from "vitest";
import { remainingSeconds, resolveTimeoutAction } from "./confirm";
import { DEFAULT_SETTINGS } from "./settings";

describe("resolveTimeoutAction", () => {
  it("proceeds on timeout in normal mode (Skydive-style default)", () => {
    expect(
      resolveTimeoutAction({
        safety_level: "normal",
        confirmation: { timeout_seconds: 3, timeout_action: "allow" },
      }),
    ).toBe("allow");
  });

  it("denies on timeout under strict regardless of config", () => {
    expect(
      resolveTimeoutAction({
        safety_level: "strict",
        confirmation: { timeout_seconds: 3, timeout_action: "allow" },
      }),
    ).toBe("deny");
  });

  it("respects explicit deny in normal mode", () => {
    expect(
      resolveTimeoutAction({
        safety_level: "normal",
        confirmation: { timeout_seconds: 3, timeout_action: "deny" },
      }),
    ).toBe("deny");
  });

  it("default settings are Skydive-style", () => {
    expect(DEFAULT_SETTINGS.agent.confirmation.timeout_action).toBe("allow");
    expect(DEFAULT_SETTINGS.agent.confirmation.timeout_seconds).toBe(3);
  });
});

describe("remainingSeconds", () => {
  it("rounds up and clamps at zero", () => {
    expect(remainingSeconds(3000, 0)).toBe(3);
    expect(remainingSeconds(3000, 1000)).toBe(2);
    expect(remainingSeconds(3000, 5000)).toBe(0);
  });
});
