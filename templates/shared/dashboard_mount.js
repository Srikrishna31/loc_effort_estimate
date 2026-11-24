(function () {
  if (!window.Elm || !window.Elm.DashboardMain) {
    return;
  }
  var node = document.getElementById('dashboard-app-root');
  if (!node) {
    return;
  }
  // Just two static strings (the workspace name, this build's own
  // version) -- plain `data-*` attributes on the mount node itself
  // rather than a `#page-data` JSON tag (`elm_mount.js`'s own pattern),
  // since there's no `rows`/`weights`-shaped payload to decode here at
  // all: `DashboardMain.elm` fetches its own rows from `GET /api/prs`
  // (see its module doc comment).
  var theme = document.documentElement.getAttribute('data-theme') || 'light';
  var flags = {
    workspace: node.getAttribute('data-workspace') || '',
    version: node.getAttribute('data-version') || '',
    theme: theme
  };

  var app = window.Elm.DashboardMain.init({ node: node, flags: flags });

  // Direct port-ified translation of `theme_toggle_script.js`'s own
  // `apply`/`localStorage.setItem`, identical to `elm_mount.js`'s own
  // subscriber -- see `ThemeToggle.elm`'s module doc.
  if (app.ports && app.ports.setTheme) {
    app.ports.setTheme.subscribe(function (next) {
      document.documentElement.setAttribute('data-theme', next);
      try {
        localStorage.setItem('bb_loc_report_theme', next);
      } catch (e) {}
    });
  }
})();
