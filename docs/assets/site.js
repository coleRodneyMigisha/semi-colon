// Drawer on narrow screens, and search over the index in search-index.js (no network).
(function () {
  var body = document.body;
  var menu = document.getElementById('menu'), scrim = document.getElementById('scrim');
  if (menu) menu.onclick = function () { body.classList.add('drawer'); };
  if (scrim) scrim.onclick = function () { body.classList.remove('drawer'); };
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape') { body.classList.remove('drawer'); hide(); } });

  var q = document.getElementById('q'), hits = document.getElementById('hits');
  function hide() { if (hits) hits.hidden = true; }
  function esc(s) { return s.replace(/[&<>"]/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]; }); }
  function search(term) {
    var words = term.toLowerCase().split(/\s+/).filter(Boolean), found = [];
    (window.SEARCH || []).forEach(function (p) {
      var title = p.title.toLowerCase(), heads = p.heads.join(' ').toLowerCase(), text = p.text.toLowerCase(), score = 0;
      for (var i = 0; i < words.length; i++) {
        var w = words[i], s = 0;
        if (title.indexOf(w) >= 0) s += 10;
        if (heads.indexOf(w) >= 0) s += 4;
        if (text.indexOf(w) >= 0) s += 1;
        if (!s) return;
        score += s;
      }
      var at = text.indexOf(words[0]);
      found.push({ p: p, score: score, snip: at >= 0 ? p.text.slice(Math.max(0, at - 30), at + 90) : p.text.slice(0, 100) });
    });
    return found.sort(function (a, b) { return b.score - a.score; }).slice(0, 8);
  }
  if (q && hits) {
    q.addEventListener('input', function () {
      var term = q.value.trim();
      if (!term) return hide();
      var found = search(term);
      hits.innerHTML = found.length
        ? found.map(function (f) { return '<a href="' + f.p.id + '.html">' + esc(f.p.title) + '<small>' + esc(f.snip) + '</small></a>'; }).join('')
        : '<a href="#" onclick="return false">Nothing found. Try another word.</a>';
      hits.hidden = false;
    });
    document.addEventListener('click', function (e) { if (!e.target.closest('.search')) hide(); });
  }
})();
