import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import SourceSidebar from "./SourceSidebar";

function renderSidebar(onDeleteData = vi.fn()) {
  render(
    <SourceSidebar
      sources={[]}
      selectedId={null}
      filter="all"
      refreshing={false}
      onSelectSource={vi.fn()}
      onSelectFilter={vi.fn()}
      onAdd={vi.fn()}
      onExplorePopular={vi.fn()}
      onRefresh={vi.fn()}
      onRemove={vi.fn()}
      onRename={vi.fn()}
      onMarkSourceRead={vi.fn()}
      onDeleteData={onDeleteData}
      refreshMinutes={0}
      onRefreshMinutesChange={vi.fn()}
      onReorder={vi.fn()}
      hideRead={false}
      onHideReadChange={vi.fn()}
      dataBusy={false}
      onExportData={vi.fn()}
      onImportData={vi.fn()}
      onAbout={vi.fn()}
      onLicense={vi.fn()}
    />,
  );
  return onDeleteData;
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
        onExplorePopular={vi.fn()}
        onRefresh={vi.fn()}
        onRemove={vi.fn()}
        onRename={vi.fn()}
        onMarkSourceRead={onMarkSourceRead}
        onDeleteData={vi.fn()}
        refreshMinutes={0}
        onRefreshMinutesChange={vi.fn()}
        onReorder={vi.fn()}
        hideRead={false}
        onHideReadChange={vi.fn()}
        dataBusy={false}
        onExportData={vi.fn()}
        onImportData={vi.fn()}
        onAbout={vi.fn()}
        onLicense={vi.fn()}
      />,
    );

    await user.click(screen.getByRole("button", { name: "Mark Example Source as read" }));
    expect(onMarkSourceRead).toHaveBeenCalledWith(7);
  });
});

describe("SourceSidebar data reset", () => {
  it("opens the destructive confirmation instead of deleting directly", async () => {
    const user = userEvent.setup();
    const onDeleteData = renderSidebar();

    await user.click(screen.getByRole("button", { name: "Delete all app data" }));
    expect(onDeleteData).toHaveBeenCalledTimes(1);
  });
});

  it("reorders sources on drop", () => {
    const onReorder = vi.fn();
    const sources = [1, 2, 3].map((id) => ({
      id,
      title: `Source ${id}`,
      feedUrl: `https://example.com/${id}`,
      siteUrl: "https://example.com",
      addedAt: 0,
      provider: "direct" as const,
      unreadCount: 0,
    }));

    const { container } = render(
      <SourceSidebar
        sources={sources}
        selectedId={null}
        filter="all"
        refreshing={false}
        onSelectSource={vi.fn()}
        onSelectFilter={vi.fn()}
        onAdd={vi.fn()}
        onExplorePopular={vi.fn()}
        onRefresh={vi.fn()}
        onRemove={vi.fn()}
        onRename={vi.fn()}
        onMarkSourceRead={vi.fn()}
        onDeleteData={vi.fn()}
        refreshMinutes={0}
        onRefreshMinutesChange={vi.fn()}
        onReorder={onReorder}
        hideRead={false}
        onHideReadChange={vi.fn()}
        dataBusy={false}
        onExportData={vi.fn()}
        onImportData={vi.fn()}
        onAbout={vi.fn()}
        onLicense={vi.fn()}
      />,
    );

    const first = container.querySelector('[data-source-id="1"]')!;
    const third = container.querySelector('[data-source-id="3"]')!;
    const payload = new Map<string, string>();
    const dataTransfer = {
      effectAllowed: "",
      dropEffect: "",
      setData: (type: string, value: string) => payload.set(type, value),
      getData: (type: string) => payload.get(type) ?? "",
    } as unknown as DataTransfer;

    fireEvent.dragStart(first, { dataTransfer });
    fireEvent.dragOver(third, { dataTransfer });
    fireEvent.drop(third, { dataTransfer });

    expect(payload.get("text/plain")).toBe("1");
    expect(onReorder).toHaveBeenCalledWith([2, 3, 1]);
  });

  it("toggles hide-read and selects the Read filter", async () => {
    const user = userEvent.setup();
    const onHideReadChange = vi.fn();
    const onSelectFilter = vi.fn();

    render(
      <SourceSidebar
        sources={[]}
        selectedId={null}
        filter="all"
        refreshing={false}
        onSelectSource={vi.fn()}
        onSelectFilter={onSelectFilter}
        onAdd={vi.fn()}
        onExplorePopular={vi.fn()}
        onRefresh={vi.fn()}
        onRemove={vi.fn()}
        onRename={vi.fn()}
        onMarkSourceRead={vi.fn()}
        onDeleteData={vi.fn()}
        refreshMinutes={0}
        onRefreshMinutesChange={vi.fn()}
        onReorder={vi.fn()}
        hideRead={false}
        onHideReadChange={onHideReadChange}
        dataBusy={false}
        onExportData={vi.fn()}
        onImportData={vi.fn()}
        onAbout={vi.fn()}
        onLicense={vi.fn()}
      />,
    );

    await user.click(screen.getByLabelText("Hide read in All"));
    expect(onHideReadChange).toHaveBeenCalledWith(true);

    await user.click(screen.getByRole("button", { name: "Read" }));
    expect(onSelectFilter).toHaveBeenCalledWith("read");
  });

  it("opens the popular feeds picker", async () => {
    const user = userEvent.setup();
    const onExplorePopular = vi.fn();

    render(
      <SourceSidebar
        sources={[]}
        selectedId={null}
        filter="all"
        refreshing={false}
        onSelectSource={vi.fn()}
        onSelectFilter={vi.fn()}
        onAdd={vi.fn()}
        onExplorePopular={onExplorePopular}
        onRefresh={vi.fn()}
        onRemove={vi.fn()}
        onRename={vi.fn()}
        onMarkSourceRead={vi.fn()}
        onDeleteData={vi.fn()}
        refreshMinutes={0}
        onRefreshMinutesChange={vi.fn()}
        onReorder={vi.fn()}
        hideRead={false}
        onHideReadChange={vi.fn()}
        dataBusy={false}
        onExportData={vi.fn()}
        onImportData={vi.fn()}
        onAbout={vi.fn()}
        onLicense={vi.fn()}
      />,
    );

    await user.click(screen.getByRole("button", { name: /Popular feeds/ }));
    expect(onExplorePopular).toHaveBeenCalled();
  });

  it("exposes export, import and about actions", async () => {
    const user = userEvent.setup();
    const onExportData = vi.fn();
    const onImportData = vi.fn();
    const onAbout = vi.fn();
    const onLicense = vi.fn();

    render(
      <SourceSidebar
        sources={[]}
        selectedId={null}
        filter="all"
        refreshing={false}
        onSelectSource={vi.fn()}
        onSelectFilter={vi.fn()}
        onAdd={vi.fn()}
        onExplorePopular={vi.fn()}
        onRefresh={vi.fn()}
        onRemove={vi.fn()}
        onRename={vi.fn()}
        onMarkSourceRead={vi.fn()}
        onDeleteData={vi.fn()}
        refreshMinutes={0}
        onRefreshMinutesChange={vi.fn()}
        onReorder={vi.fn()}
        hideRead={false}
        onHideReadChange={vi.fn()}
        dataBusy={false}
        onExportData={onExportData}
        onImportData={onImportData}
        onAbout={onAbout}
        onLicense={onLicense}
      />,
    );

    await user.click(screen.getByRole("button", { name: "Export data" }));
    await user.click(screen.getByRole("button", { name: "Import data" }));
    await user.click(screen.getByRole("button", { name: /About LenzFeede/ }));
    await user.click(screen.getByRole("button", { name: "License" }));

    expect(onExportData).toHaveBeenCalled();
    expect(onImportData).toHaveBeenCalled();
    expect(onAbout).toHaveBeenCalled();
    expect(onLicense).toHaveBeenCalled();
  });
