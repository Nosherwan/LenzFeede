export interface ShareTarget {
  id: string;
  label: string;
  urlTemplate: string;
}

export const DEFAULT_MASTODON_INSTANCE = "mastodon.social";

const MASTODON_KEY = "mastodonInstance";

export const shareTargets: ShareTarget[] = [
  {
    id: "email",
    label: "Email",
    urlTemplate: "mailto:?subject={title}&body={url}",
  },
  { id: "x", label: "X", urlTemplate: "https://x.com/intent/post?url={url}&text={title}" },
  {
    id: "facebook",
    label: "Facebook",
    urlTemplate: "https://www.facebook.com/sharer/sharer.php?u={url}",
  },
  {
    id: "linkedin",
    label: "LinkedIn",
    urlTemplate: "https://www.linkedin.com/sharing/share-offsite/?url={url}",
  },
  {
    id: "reddit",
    label: "Reddit",
    urlTemplate: "https://www.reddit.com/submit?url={url}&title={title}",
  },
  {
    id: "whatsapp",
    label: "WhatsApp",
    urlTemplate: "https://wa.me/?text={title}%20{url}",
  },
  {
    id: "mastodon",
    label: "Mastodon",
    urlTemplate: "https://{instance}/share?text={title}%20{url}",
  },
];

export interface ShareContext {
  url: string;
  title: string;
  instance?: string;
}

export function buildShareUrl(template: string, context: ShareContext): string {
  const instance = normalizeInstance(context.instance ?? DEFAULT_MASTODON_INSTANCE);

  return template
    .replaceAll("{url}", encodeURIComponent(context.url))
    .replaceAll("{title}", encodeURIComponent(context.title))
    .replaceAll("{instance}", instance);
}

export function normalizeInstance(value: string): string {
  const cleaned = value
    .trim()
    .replace(/^[a-z]+:\/\//i, "")
    .replace(/\/.*$/, "");
  return cleaned === "" ? DEFAULT_MASTODON_INSTANCE : cleaned;
}

export function getMastodonInstance(): string {
  return normalizeInstance(window.localStorage.getItem(MASTODON_KEY) ?? DEFAULT_MASTODON_INSTANCE);
}

export function setMastodonInstance(value: string): string {
  const instance = normalizeInstance(value);
  window.localStorage.setItem(MASTODON_KEY, instance);
  return instance;
}
