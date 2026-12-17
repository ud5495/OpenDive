import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it } from "vitest";
import { HistoryPanel } from "../components/HistoryPanel";
import { useActionsStore } from "../stores/actions";

describe("HistoryPanel", () => {
  beforeEach(() => {
    useActionsStore.getState().clear();
  });

  it("shows an empty state", () => {
    render(<HistoryPanel />);
    expect(screen.getByText("No actions yet.")).toBeInTheDocument();
  });

  it("renders recorded actions with status", () => {
    useActionsStore.getState().addAction({
      id: "1",
      name: "shell",
      summary: "echo hi",
      status: "executed",
      timestamp: Date.now(),
    });
    render(<HistoryPanel />);
    expect(screen.getByText("shell")).toBeInTheDocument();
    expect(screen.getByText("echo hi")).toBeInTheDocument();
    expect(screen.getByText("executed")).toBeInTheDocument();
  });
});
