// Run with Node 22.18+ (native TypeScript type stripping).
import assert from "node:assert/strict";
import { test } from "node:test";
import { bookSearchUrl, readBookResults, searchBookCatalogue } from "../src/utils/bookCatalogue.ts";

test("encodes Chinese text without allowing extraneous parameters or changing host", () => {
  const url = bookSearchUrl("  小王子 & fields=evil  ", "title");
  assert.equal(url.origin, "https://openlibrary.org");
  assert.equal(url.pathname, "/search.json");
  assert.equal(url.searchParams.get("title"), "小王子 & fields=evil");
  assert.equal(url.searchParams.get("fields"), "key,title,author_name,first_publish_year");
  assert.equal(url.searchParams.get("limit"), "12");
});

test("normalizes ISBN-10 and ISBN-13 and validates checksums", () => {
  assert.equal(bookSearchUrl("ISBN-13: ９７８‐７‐５４４２‐７０８７‐８", "isbn").searchParams.get("isbn"), "9787544270878");
  assert.equal(bookSearchUrl("ISBN 0-8044-2957-x", "isbn").searchParams.get("isbn"), "080442957X");
  assert.throws(() => bookSearchUrl("9787544270870", "isbn"), /有效/);
  assert.throws(() => bookSearchUrl("  ", "title"), /1–160/);
  assert.throws(() => bookSearchUrl("一".repeat(161), "title"), /1–160/);
});

test("parses optional metadata and only allows Open Library work or ISBN URLs", () => {
  const doc = { key: "/works/OL36417231W", title: " 小王子 ", first_publish_year: 2017, author_name: ["A", "A", null] };
  const payload = { docs: [doc, doc, { title: "remote link", key: "//invalid.example/OL123W" }] };
  assert.deepEqual(readBookResults(payload), [{
    title: "小王子", authors: ["A"], firstPublished: 2017, url: "https://openlibrary.org/works/OL36417231W",
  }]);
  assert.equal(readBookResults(payload, "9787544270878")[0].url, "https://openlibrary.org/isbn/9787544270878");
  assert.equal(readBookResults({ docs: [{ key: "OL1W", title: "Title" }] })[0].firstPublished, null);
  assert.deepEqual(readBookResults({ docs: [] }), []);
  assert.throws(() => readBookResults({ unexpected: true }), /无法读取/);
});

test("search omits credentials, caches repeats, and throttles rapid different requests", async (t) => {
  const fetchMock = t.mock.method(globalThis, "fetch", async (_url, options) => {
    assert.equal(options.credentials, "omit");
    assert.equal(options.redirect, "error");
    assert.equal(options.referrerPolicy, "no-referrer");
    return new Response('{"docs":[]}', { headers: { "Content-Type": "application/json" } });
  });
  assert.deepEqual(await searchBookCatalogue("test low-traffic search", "title"), []);
  assert.deepEqual(await searchBookCatalogue("test low-traffic search", "title"), []);
  await assert.rejects(searchBookCatalogue("test next search", "title"), /查询太快/);
  assert.equal(fetchMock.mock.callCount(), 1);
});
