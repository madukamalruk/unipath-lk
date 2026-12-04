// Mockup-only theme toggle: System -> Light -> Dark. Sets <html data-theme>.
(function () {
  var order = ["system", "light", "dark"];
  var root = document.documentElement;
  var saved = localStorage.getItem("unipath-theme") || "system";
  function apply(mode) {
    if (mode === "system") root.removeAttribute("data-theme");
    else root.setAttribute("data-theme", mode);
    var label = document.querySelector("[data-theme-label]");
    if (label) label.textContent = mode.charAt(0).toUpperCase() + mode.slice(1);
  }
  apply(saved);
  document.addEventListener("click", function (e) {
    var btn = e.target.closest(".theme-toggle");
    if (!btn) return;
    saved = order[(order.indexOf(saved) + 1) % order.length];
    localStorage.setItem("unipath-theme", saved);
    apply(saved);
  });
})();
