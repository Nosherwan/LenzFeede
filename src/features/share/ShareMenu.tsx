import { useEffect, useRef, useState } from "react";
import type { Article } from "../../lib/api";
import { openExternal } from "../../lib/open";
import {
  buildShareUrl,
  getMastodonInstance,
  setMastodonInstance,
  shareTargets,
} from "../../lib/shareTargets";

interface Props {
  article: Article;
  onClose: () => void;
}

export default function ShareMenu({ article, onClose }: Props) {
  const [instance, setInstance] = useState(() => getMastodonInstance());
  const [copied, setCopied] = useState(false);
  const menuRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const onPointerDown = (event: MouseEvent) => {
      const menu = menuRef.current;
      if (menu !== null && event.target instanceof Node && !menu.contains(event.target)) {
        onClose();
      }
    };
    document.addEventListener("mousedown", onPointerDown);
    return () => document.removeEventListener("mousedown", onPointerDown);
  }, [onClose]);

  const share = (template: string) => {
    void openExternal(
      buildShareUrl(template, { url: article.link, title: article.title, instance }),
    );
    onClose();
  };

  const copyLink = async (): Promise<boolean> => {
    try {
      await navigator.clipboard.writeText(article.link);
      setCopied(true);
      return true;
    } catch {
      setCopied(false);
      return false;
    }
  };

  const openInstagram = async () => {
    await copyLink();
    void openExternal("https://www.instagram.com/");
    onClose();
  };

  return (
    <div className="share-menu" role="menu" ref={menuRef}>
      <button type="button" role="menuitem" onClick={() => void copyLink()}>
        {copied ? "Copied" : "Copy link"}
      </button>

      {shareTargets.map((target) => (
        <button
          key={target.id}
          type="button"
          role="menuitem"
          onClick={() => share(target.urlTemplate)}
        >
          {target.label}
        </button>
      ))}

      <button
        type="button"
        role="menuitem"
        title="Copies the article link, then opens Instagram"
        onClick={() => void openInstagram()}
      >
        Instagram
      </button>
      <p className="share-menu__hint">
        Instagram has no share URL: the article link is copied for you to paste.
      </p>

      <label className="share-menu__instance">
        Mastodon instance
        <input
          value={instance}
          onChange={(event) => setInstance(event.target.value)}
          onBlur={() => setInstance(setMastodonInstance(instance))}
          spellCheck={false}
        />
      </label>
    </div>
  );
}
