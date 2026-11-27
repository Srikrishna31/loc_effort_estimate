(function () {
  // The modern report UI's only hand-written JavaScript (see
  // MODERN_HTML_UI_PLAN.md section 4): start `Elm.ReportApp` with the raw
  // `#page-data` text (Elm decodes it), the browser-saved preferences, and
  // the OS colour scheme; then serve the app's one `persist` port.
  var node = document.getElementById('report-root');
  var dataEl = document.getElementById('page-data');
  if (!window.Elm || !window.Elm.ReportApp || !node || !dataEl) {
    return;
  }
  function load(key) {
    try {
      return localStorage.getItem(key);
    } catch (e) {
      return null;
    }
  }
  var app = window.Elm.ReportApp.init({
    node: node,
    flags: {
      pageData: dataEl.textContent,
      savedTheme: load('bb_loc_report_theme'),
      savedWeights: load('bb_loc_report_saved_weights'),
      systemDark: !!(window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches)
    }
  });
  if (app.ports && app.ports.persist) {
    app.ports.persist.subscribe(function (entry) {
      try {
        if (entry.value === null) {
          localStorage.removeItem(entry.key);
        } else {
          localStorage.setItem(entry.key, entry.value);
        }
        app.ports.storageResult.send({ key: entry.key, value: entry.value, ok: true });
      } catch (e) {
        app.ports.storageResult.send({ key: entry.key, value: null, ok: false });
      }
    });
  }
})();
