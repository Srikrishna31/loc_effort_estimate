(function () {
  if (!window.Elm || !window.Elm.DashboardMain) {
    return;
  }
  var node = document.getElementById('dashboard-app-root');
  if (!node) {
    return;
  }
  // Rust provides only route metadata. Elm fetches the live rows and trends.
  function load(key) {
    try {
      return localStorage.getItem(key);
    } catch (e) {
      return null;
    }
  }
  var flags = {
    workspace: node.getAttribute('data-workspace') || '',
    version: node.getAttribute('data-version') || '',
    savedTheme: load('bb_loc_report_theme'),
    savedWeights: load('bb_loc_report_saved_weights'),
    systemDark: !!(window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches),
    page: node.getAttribute('data-page') || 'board',
    stateFilter: node.getAttribute('data-state-filter') || null,
    bucket: node.getAttribute('data-bucket') || 'month'
  };

  var app = window.Elm.DashboardMain.init({ node: node, flags: flags });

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
