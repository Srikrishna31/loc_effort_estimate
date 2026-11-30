(function () {
  if (!window.Elm || !window.Elm.DashboardMain) {
    return;
  }
  var node = document.getElementById('dashboard-app-root');
  if (!node) {
    return;
  }
  // Rust provides only route metadata. Elm fetches the live rows and trends.
  var savedTheme = null;
  try {
    savedTheme = localStorage.getItem('bb_loc_report_theme');
  } catch (e) {}
  var flags = {
    workspace: node.getAttribute('data-workspace') || '',
    version: node.getAttribute('data-version') || '',
    savedTheme: savedTheme,
    systemDark: !!(window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches),
    page: node.getAttribute('data-page') || 'board',
    stateFilter: node.getAttribute('data-state-filter') || null,
    bucket: node.getAttribute('data-bucket') || 'month'
  };

  var app = window.Elm.DashboardMain.init({ node: node, flags: flags });

  if (app.ports && app.ports.setTheme) {
    app.ports.setTheme.subscribe(function (next) {
      try {
        localStorage.setItem('bb_loc_report_theme', next);
      } catch (e) {}
    });
  }
})();
