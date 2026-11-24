(function () {
  if (!window.Elm || !window.Elm.DashboardMain) {
    return;
  }
  var node = document.getElementById('dashboard-app-root');
  if (!node) {
    return;
  }
  // Plain `data-*` attributes on the mount node itself rather than a
  // `#page-data` JSON tag (`elm_mount.js`'s own pattern), since there's
  // no `rows`/`weights`-shaped payload to decode here at all:
  // `DashboardMain.elm` fetches its own rows/trends from `GET /api/prs`/
  // `GET /api/trends/*` (see its module doc comment). `page`/
  // `stateFilter` are Slice 6b's addition: `server.rs`'s
  // `render_dashboard_shell` renders the same mount for `GET /`
  // (`page="board"`, no filter) and `GET /history` (`page="history"`,
  // `stateFilter` set when `?state=merged`/`closed` was on the request)
  // -- `DashboardMain.elm` branches its fetch endpoint/view on these
  // instead of having a second compiled program. `bucket` is Slice 6c's
  // addition, set only on `GET /trends` (`page="trends"`) from its own
  // `?bucket=week`/`?bucket=month`, mirroring `parse_bucket`'s
  // month-default on the Rust side.
  var theme = document.documentElement.getAttribute('data-theme') || 'light';
  var flags = {
    workspace: node.getAttribute('data-workspace') || '',
    version: node.getAttribute('data-version') || '',
    theme: theme,
    page: node.getAttribute('data-page') || 'board',
    stateFilter: node.getAttribute('data-state-filter') || null,
    bucket: node.getAttribute('data-bucket') || 'month'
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
