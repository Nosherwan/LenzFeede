import { describe, expect, it } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import SourceIcon, { faviconUrl } from "./SourceIcon";

const source = {
  title: "Example Source",
  siteUrl: "https://example.com/section",
  feedUrl: "https://example.com/feed.xml",
};

describe("SourceIcon", () => {
  it("derives the favicon from the site origin", () => {
    expect(faviconUrl(source)).toBe("https://example.com/favicon.ico");
    expect(faviconUrl({ ...source, siteUrl: null })).toBe("https://example.com/favicon.ico");
  });

  it("uses a supplied icon before the derived favicon", () => {
    const { container } = render(
      <SourceIcon source={source} iconUrl="https://icons.example.com/source.png" />,
    );

    expect(container.querySelector("img")?.getAttribute("src")).toBe(
      "https://icons.example.com/source.png",
    );
  });

  it("falls back to DuckDuckGo, then to the source initial", () => {
    const { container } = render(<SourceIcon source={source} />);

    const first = container.querySelector("img");
    expect(first?.getAttribute("src")).toBe("https://example.com/favicon.ico");

    fireEvent.error(first!);
    const second = container.querySelector("img");
    expect(second?.getAttribute("src")).toBe("https://icons.duckduckgo.com/ip3/example.com.ico");

    fireEvent.error(second!);
    expect(screen.getByText("E")).toBeInTheDocument();
  });
});
