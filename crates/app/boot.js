// Runs before first paint on every page: apply the saved colour theme, then
// register the offline copy of the site. External (not inline) so the
// Content-Security-Policy needs no 'unsafe-inline'.
try {
  var t = localStorage.getItem("unipath-theme");
  if (t === "light" || t === "dark") document.documentElement.setAttribute("data-theme", t);
} catch (e) {}
if ("serviceWorker" in navigator && window.isSecureContext) {
  addEventListener("load", function () {
    navigator.serviceWorker.register("/sw.js").catch(function () {});
  });
}
