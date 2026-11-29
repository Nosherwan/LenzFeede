import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import ProviderBadge from "./ProviderBadge";

describe("ProviderBadge", () => {
  it("renders nothing for direct feeds", () => {
    const { container } = render(<ProviderBadge provider="direct" />);
    expect(container).toBeEmptyDOMElement();
  });

  it("labels Google and Bing sources", () => {
    const { rerender } = render(<ProviderBadge provider="google" />);
    expect(screen.getByText("via Google News")).toBeInTheDocument();
    expect(screen.getByTitle(/Google News/)).toBeInTheDocument();

    rerender(<ProviderBadge provider="bing" />);
    expect(screen.getByText("via Bing News")).toBeInTheDocument();
  });

  it("keeps an accessible name in compact mode", () => {
    render(<ProviderBadge provider="google" compact />);
    expect(screen.getByLabelText(/via Google News|Articles come via Google News/)).toBeInTheDocument();
  });
});
