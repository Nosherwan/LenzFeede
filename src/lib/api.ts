import { invoke } from "@tauri-apps/api/core";

export type FeedProvider = "direct" | "google" | "bing";

export interface Source {
  id: number;
  title: string;
  feedUrl: string;
  siteUrl: string | null;
  addedAt: number;
  provider: FeedProvider;
  unreadCount: number;
}

export interface Article {
  id: number;
  sourceId: number;
  sourceTitle: string;
  sourceProvider: FeedProvider;
  title: string;
  link: string;
  summary: string;
  content: string | null;
  imageUrl: string | null;
  publishedAt: number | null;
  read: boolean;
  starred: boolean;
}

export interface ExportSummary {
  sources: number;
  articles: number;
}

export interface ImportSummary {
  sourcesAdded: number;
  sourcesExisting: number;
  articlesAdded: number;
  articlesExisting: number;
}

export interface PopularFeed {
  rank: number;
  title: string;
  host: string;
  feedUrl: string;
  siteUrl: string | null;
  iconUrl: string | null;
}

export interface PreviewArticle {
  title: string;
  imageUrl: string | null;
  publishedAt: number | null;
}

export interface Preview {
  title: string;
  feedUrl: string;
  siteUrl: string | null;
  provider: FeedProvider;
  articles: PreviewArticle[];
}

export interface SourceError {
  sourceId: number;
  sourceTitle: string;
  message: string;
}

export interface RefreshReport {
  updated: number;
  errors: SourceError[];
}

export type ArticleFilter = "all" | "unread" | "starred" | "read";

export interface AppError {
  kind: string;
  message: string;
}

export interface ArticleQuery {
  sourceId?: number | null;
  filter?: ArticleFilter;
}

export function toAppError(value: unknown): AppError {
  if (typeof value === "object" && value !== null) {
    const candidate = value as Partial<AppError>;
    if (typeof candidate.message === "string") {
      return {
        kind: typeof candidate.kind === "string" ? candidate.kind : "unknown",
        message: candidate.message,
      };
    }
  }
  if (typeof value === "string" && value.trim() !== "") {
    return { kind: "unknown", message: value };
  }
  return { kind: "unknown", message: "Something went wrong." };
}

export function previewSource(url: string): Promise<Preview> {
  return invoke<Preview>("preview_source", { url });
}

export function addSource(url: string): Promise<Source> {
  return invoke<Source>("add_source", { url });
}

export function quitApp(): Promise<void> {
  return invoke<void>("quit_app");
}

export function exportData(path: string): Promise<ExportSummary> {
  return invoke<ExportSummary>("export_data", { path });
}

export function importData(path: string): Promise<ImportSummary> {
  return invoke<ImportSummary>("import_data", { path });
}

export function getPopularFeeds(): Promise<PopularFeed[]> {
  return invoke<PopularFeed[]>("popular_feeds");
}

export function getSources(): Promise<Source[]> {
  return invoke<Source[]>("get_sources");
}

export function removeSource(id: number): Promise<void> {
  return invoke<void>("remove_source", { id });
}

export function renameSource(id: number, title: string): Promise<Source> {
  return invoke<Source>("rename_source", { id, title });
}

export function getArticles(query: ArticleQuery = {}): Promise<Article[]> {
  return invoke<Article[]>("get_articles", {
    query: {
      sourceId: query.sourceId ?? null,
      filter: query.filter ?? "all",
    },
  });
}

export function getArticle(id: number): Promise<Article> {
  return invoke<Article>("get_article", { id });
}

export function markRead(id: number): Promise<void> {
  return invoke<void>("mark_read", { id });
}

export function reorderSources(ids: number[]): Promise<void> {
  return invoke<void>("reorder_sources", { ids });
}

export function setRead(id: number, read: boolean): Promise<void> {
  return invoke<void>("set_read", { id, read });
}

export function markAllRead(): Promise<void> {
  return invoke<void>("mark_all_read");
}

export function markSourceRead(id: number): Promise<void> {
  return invoke<void>("mark_source_read", { id });
}

export function setStarred(id: number, starred: boolean): Promise<void> {
  return invoke<void>("set_starred", { id, starred });
}

export function refresh(): Promise<RefreshReport> {
  return invoke<RefreshReport>("refresh");
}

export function clearData(): Promise<void> {
  return invoke<void>("clear_data");
}

export function ogImage(articleId: number, url: string): Promise<string | null> {
  return invoke<string | null>("og_image", { id: articleId, url });
}
