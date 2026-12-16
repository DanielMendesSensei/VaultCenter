// First visit: open the documentation in the browser language, as the app
// does with the system language. An explicit choice in the selector wins.
(function () {
  var KEY = "vaultcenter-docs-language";
  var links = Array.prototype.slice.call(document.querySelectorAll(".md-select__link[hreflang]"));
  document.addEventListener("click", function (event) {
    var link = event.target.closest && event.target.closest(".md-select__link[hreflang]");
    if (!link) return;
    try { localStorage.setItem(KEY, link.getAttribute("hreflang")); } catch (e) { /* storage off */ }
  });
  var current = document.documentElement.lang;
  var stored = null;
  try { stored = localStorage.getItem(KEY); } catch (e) { return; }
  if (stored || current !== "pt-BR" || links.length === 0) return;
  var codes = links.map(function (link) { return link.getAttribute("hreflang"); });
  var lower = codes.map(function (code) { return code.toLowerCase(); });
  var aliases = { zh: "zh-Hans", pt: "pt-BR", fil: "tl", pa: "pnb", "zh-hk": "yue", "zh-mo": "yue" };
  function match(tag) {
    tag = String(tag || "").toLowerCase();
    if (!tag) return null;
    var exact = lower.indexOf(tag);
    if (exact >= 0) return codes[exact];
    if (aliases[tag]) return aliases[tag];
    var base = tag.split("-")[0];
    if (aliases[base]) return aliases[base];
    var index = lower.indexOf(base);
    return index >= 0 ? codes[index] : null;
  }
  var wanted = null;
  var preferred = navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language];
  for (var i = 0; i < preferred.length && !wanted; i++) wanted = match(preferred[i]);
  wanted = wanted || "en";
  try { localStorage.setItem(KEY, wanted); } catch (e) { return; }
  if (wanted === current) return;
  var target = links[codes.indexOf(wanted)];
  if (target) location.replace(target.href);
})();
