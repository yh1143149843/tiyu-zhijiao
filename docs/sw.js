const CACHE = "tiyu-zhijiao-mobile-4";
const ENTRY = "./index.html";
const FILES = [ENTRY, "./style.css?v=4", "./app.js?v=4", "./cloud.js?v=4",
  "./materials.js?v=4", "./standards-data.js?v=4", "./app.webmanifest", "./icon-192.png", "./icon-512.png"];

self.addEventListener("install", event => {
  const requests = FILES.map(path => new Request(new URL(path, self.registration.scope), {cache:"reload"}));
  event.waitUntil(caches.open(CACHE).then(cache => cache.addAll(requests)).then(() => self.skipWaiting()));
});
self.addEventListener("activate", event => {
  event.waitUntil(self.clients.claim());
});
self.addEventListener("fetch", event => {
  const {request} = event;
  if (request.method !== "GET" || !request.url.startsWith(self.registration.scope)) return;
  event.respondWith((async () => {
    const cache = await caches.open(CACHE);
    if (request.mode === "navigate") return await cache.match(ENTRY) ?? fetch(request);
    return await cache.match(request) ?? fetch(request);
  })());
});
