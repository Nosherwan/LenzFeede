import { describe, expect, it } from "vitest";
import {
  buildShareUrl,
  DEFAULT_MASTODON_INSTANCE,
  normalizeInstance,
  shareTargets,
} from "./shareTargets";

describe("share targets", () => {
  it("encodes the article URL and title into the template", () => {
    const url = buildShareUrl("https://x.com/intent/post?url={url}&text={title}", {
      url: "https://a.example/x?y=1&z=2",
      title: "Hi & bye",
    });

    expect(url).toBe(
      "https://x.com/intent/post?url=https%3A%2F%2Fa.example%2Fx%3Fy%3D1%26z%3D2&text=Hi%20%26%20bye",
    );
  });

  it("uses the configured Mastodon instance", () => {
    const mastodon = shareTargets.find((target) => target.id === "mastodon");
    expect(mastodon).toBeDefined();

    expect(
      buildShareUrl(mastodon!.urlTemplate, {
        url: "https://a.example",
        title: "Post",
        instance: "hachyderm.io",
      }),
    ).toBe("https://hachyderm.io/share?text=Post%20https%3A%2F%2Fa.example");

    expect(
      buildShareUrl(mastodon!.urlTemplate, { url: "https://a.example", title: "Post" }),
    ).toContain(DEFAULT_MASTODON_INSTANCE);
  });

  it("normalizes a user-supplied instance", () => {
    expect(normalizeInstance("https://mastodon.social/")).toBe("mastodon.social");
    expect(normalizeInstance("  ")).toBe(DEFAULT_MASTODON_INSTANCE);
  });

  it("offers every share action from the spec", () => {
    expect(shareTargets.map((target) => target.id)).toEqual([
      "email",
      "x",
      "facebook",
      "linkedin",
      "reddit",
      "whatsapp",
      "mastodon",
    ]);
  });
});
