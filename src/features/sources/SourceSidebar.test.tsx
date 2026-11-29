import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import SourceSidebar from "./SourceSidebar";

function renderSidebar(onClearData = vi.fn()) {
  render(
    <SourceSidebar
      sources={[]}
      selectedId={null}
      filter="all"
      refreshing={false}
      onSelectSource={vi.fn()}
      onSelectFilter={vi.fn()}
      onAdd={vi.fn()}
      onRefresh={vi.fn()}
      onRemove={vi.fn()}
      onRename={vi.fn()}
      onMarkSourceRead={vi.fn()}
      onClearData={onClearData}
      refreshMinutes={0}
      onRefreshMinutesChange={vi.fn()}
    />,
  );
  return onClearData;
}

describe("SourceSidebar actions", () => {
  it("marks every article in a source as read", async () => {
    const user = userEvent.setup();
    const onMarkSourceRead = vi.fn();

    render(
      <SourceSidebar
        sources={[
          {
            id: 7,
            title: "Example Source",
            feedUrl: "https://example.com/feed.xml",
            siteUrl: "https://example.com",
            addedAt: 0,
            provider: "direct",
            unreadCount: 3,
          },
        ]}
        selectedId={null}
        filter="all"
        refreshing={false}
        onSelectSource={vi.fn()}
        onSelectFilter={vi.fn()}
        onAdd={vi.fn()}
        onRefresh={vi.fn()}
        onRemove={vi.fn()}
        onRename={vi.fn()}
        onMarkSourceRead={onMarkSourceRead}
        onClearData={vi.fn()}
        refreshMinutes={0}
        onRefreshMinutesChange={vi.fn()}
      />,
    );

    await user.click(screen.getByRole("button", { name: "Mark Example Source as read" }));
    expect(onMarkSourceRead).toHaveBeenCalledWith(7);
  });
});

describe("SourceSidebar data reset", () => {
  it("requires confirmation before deleting", async () => {
    const user = userEvent.setup();
    const onClearData = renderSidebar();

    await user.click(screen.getByRole("button", { name: "Clear all data" }));
    expect(onClearData).not.toHaveBeenCalled();

    await user.click(screen.getByRole("button", { name: "Cancel" }));
    expect(onClearData).not.toHaveBeenCalled();
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Clear all data" }));
    await user.click(screen.getByRole("button", { name: "Delete" }));
    expect(onClearData).toHaveBeenCalledTimes(1);
  });
});
