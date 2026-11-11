(function () {
  var KEY = 'bb_loc_report_theme';
  var btn = document.getElementById('theme-toggle');
  if (!btn) return;

  function label(theme) {
    return theme === 'dark' ? '\u2600 Light mode' : '\u{1F319} Dark mode';
  }

  function apply(theme) {
    document.documentElement.setAttribute('data-theme', theme);
    btn.textContent = label(theme);
    btn.setAttribute('aria-pressed', theme === 'dark' ? 'true' : 'false');
  }

  apply(document.documentElement.getAttribute('data-theme') || 'light');

  btn.addEventListener('click', function () {
    var next = document.documentElement.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
    try { localStorage.setItem(KEY, next); } catch (e) {}
    apply(next);
  });
})();

