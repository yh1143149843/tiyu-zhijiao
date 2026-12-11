const catalogue = "https://openlibrary.org";
const maxResults = 12;
const maxQueryLength = 160;
const cacheLifetime = 10 * 60_000;
const cache = new Map<string, { books: CatalogueBook[]; expires: number }>();
let requestStarted = -Infinity;

export type BookSearchField = "title" | "author" | "isbn";
export interface CatalogueBook {
  title: string;
  authors: string[];
  firstPublished: number | null;
  url: string;
}

function normalizeIsbn(value: string): string {
  const isbn = value.normalize("NFKC").replace(/^ISBN(?:[- ]?(?:10|13))?\s*[:：]?\s*/i, "")
    .replace(/[\s‐‑–—-]/g, "").toUpperCase();
  const digits = [...isbn].map(digit => digit === "X" ? 10 : Number(digit));
  const valid = /^\d{9}[\dX]$/.test(isbn)
    ? digits.reduce((sum, digit, i) => sum + digit * (10 - i), 0) % 11 === 0
    : /^(?:978|979)\d{10}$/.test(isbn)
      && digits.reduce((sum, digit, i) => sum + digit * (i % 2 ? 3 : 1), 0) % 10 === 0;
  if (!valid) throw new Error("请输入有效的 10 位或 13 位 ISBN（可带连字符）。");
  return isbn;
}

export function bookSearchUrl(value: string, field: BookSearchField): URL {
  const query = value.trim().replace(/\s+/g, " ");
  if (!query || [...query].length > maxQueryLength) throw new Error("请输入 1–160 字的书名、作者或 ISBN。");
  const url = new URL("/search.json", catalogue);
  url.searchParams.set(field, field === "isbn" ? normalizeIsbn(query) : query);
  url.searchParams.set("fields", "key,title,author_name,first_publish_year");
  url.searchParams.set("limit", String(maxResults));
  return url;
}

function tidy(value: unknown, limit: number): string {
  return typeof value === "string" ? [...value.replace(/\s+/g, " ").trim()].slice(0, limit).join("") : "";
}

export function readBookResults(payload: unknown, isbn?: string): CatalogueBook[] {
  const docs = (payload as { docs?: unknown } | null)?.docs;
  if (!Array.isArray(docs)) throw new Error("图书目录返回了无法读取的结果，请稍后重试。");
  const books: CatalogueBook[] = [];
  const seen = new Set<string>();
  for (const doc of docs) {
    if (typeof doc !== "object" || doc === null) continue;
    const { key, title: rawTitle, author_name: rawAuthors, first_publish_year: year } = doc;
    const title = tidy(rawTitle, 250);
    const path = typeof key === "string" && /^(?:\/works\/)?OL\d+W$/.test(key)
      ? "/works/" + key.split("/").pop()
      : null;
    if (!title || !path || seen.has(path)) continue;
    seen.add(path);
    const authors = Array.isArray(rawAuthors) ? [...new Set(rawAuthors.slice(0, 12)
      .map((author: unknown) => tidy(author, 100)).filter(Boolean))].slice(0, 6) : [];
    const firstPublished = Number.isInteger(year) && year >= 1 && year <= 9999 ? Number(year) : null;
    const exactIsbn = isbn && /^(?:\d{9}[\dX]|\d{13})$/.test(isbn);
    books.push({ title, authors, firstPublished, url: new URL(exactIsbn ? "/isbn/" + isbn : path, catalogue).href });
    // An ISBN identifies one edition even if the catalog returns multiple work records.
    if (exactIsbn || books.length === maxResults) break;
  }
  if (docs.length && !books.length) throw new Error("图书目录返回了无法读取的结果，请稍后重试。");
  return books;
}

export async function searchBookCatalogue(value: string, field: BookSearchField): Promise<CatalogueBook[]> {
  const url = bookSearchUrl(value, field);
  const cached = cache.get(url.href);
  if (cached && cached.expires > Date.now()) return cached.books;
  if (performance.now() - requestStarted < 1_100) throw new Error("查询太快，请等一秒再试。");
  requestStarted = performance.now();
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), 10_000);
  try {
    const response = await fetch(url, { credentials: "omit", redirect: "error", referrerPolicy: "no-referrer", signal: controller.signal });
    if (response.status === 429) throw new Error("图书目录请求过多，请稍后再试。");
    if (response.status === 422) throw new Error("目录不接受这组关键词，请试试更完整的书名、作者或 ISBN。");
    if (!response.ok) throw new Error("图书目录暂时不可用，请稍后重试（HTTP " + response.status + "）。");
    let payload: unknown;
    try { payload = await response.json(); }
    catch (e) { if (controller.signal.aborted) throw e; throw new Error("图书目录返回了无法读取的结果，请稍后重试。"); }
    const books = readBookResults(payload, url.searchParams.get("isbn") ?? undefined);
    cache.delete(url.href);
    if (cache.size >= 24) {
      const oldest = cache.keys().next().value;
      if (oldest) cache.delete(oldest);
    }
    cache.set(url.href, { books, expires: Date.now() + cacheLifetime });
    return books;
  } catch (e) {
    if (controller.signal.aborted) throw new Error("图书查询超时，请检查网络后重试。");
    if (e instanceof TypeError) throw new Error("无法连接 Open Library 图书目录，请检查网络后重试。");
    throw e;
  } finally {
    clearTimeout(timeout);
  }
}
