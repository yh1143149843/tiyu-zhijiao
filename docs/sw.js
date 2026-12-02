const CACHE = "tiyu-zhijiao-mobile-3";
const FILES = ["./", "./index.html", "./style.css", "./app.js", "./cloud.js", "./materials.js", "./standards-data.js", "./app.webmanifest", "./icon-192.png", "./icon-512.png"];

self.addEventListener("install", event => {
  event.waitUntil(caches.open(CACHE).then(cache => cache.addAll(FILES)));
});
self.addEventListener("activate", event => {
  event.waitUntil(caches.keys().then(keys => Promise.all(
    keys.filter(key => key.startsWith("tiyu-zhijiao-mobile-") && key !== CACHE).map(key => caches.delete(key))
  )).then(() => self.clients.claim()));
});
self.addEventListener("fetch", event => {
  if (event.request.method !== "GET" || !event.request.url.startsWith(self.registration.scope)) return;
  event.respondWith((async () => {
    const cache = await caches.open(CACHE);
    if (event.request.mode === "navigate") {
      return await cache.match("./index.html") ?? fetch(event.request);
    }
    return await cache.match(event.request) ?? fetch(event.request);
  })());
});
