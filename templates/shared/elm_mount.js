(function () {
  if (!window.Elm || !window.Elm.Main) {
    return;
  }
  var dataEl = document.getElementById('page-data');
  if (!dataEl) {
    return;
  }
  // `#page-data` is one JSON object, `{ rows: [...], weights: {...},
  // charts: bool, legends: {...} }` (see `render_elm_page_data_script`),
  // not the bare `rows` array Phase 4/5's per-mount tags used to hold --
  // re-stringify each field separately so every mount's
  // `flags.rows`/`flags.weights`/`flags.legends` still gets the plain
  // JSON string shape `Decode.decodeRows`/`Decode.decodeWeights`/
  // `Decode.decodeLegends` expect; `flags.charts` is already a plain
  // bool, nothing to decode.
  var pageData = JSON.parse(dataEl.textContent);
  var rows = JSON.stringify(pageData.rows);
  var weights = JSON.stringify(pageData.weights);
  var legends = JSON.stringify(pageData.legends || {});
  var charts = !!pageData.charts;
  // Read once at mount time, after `head_theme_detect.js`'s synchronous
  // pre-paint script has already set it -- `ThemeToggle.init`'s starting
  // state, so the button's initial label always matches what's already
  // on screen. Every mount gets the same flag regardless of whether its
  // own section uses it, same as `weights` above.
  var theme = document.documentElement.getAttribute('data-theme') || 'light';
  var flags = { rows: rows, weights: weights, theme: theme, legends: legends, charts: charts };

  function mount(root, section) {
    var node = document.getElementById(root);
    if (!node) {
      return;
    }
    var sectionFlags = { section: section };
    for (var key in flags) {
      sectionFlags[key] = flags[key];
    }
    var app = window.Elm.Main.init({ node: node, flags: sectionFlags });
    // Only the `theme_toggle` mount's own `Main.elm` instance actually
    // sends on this port (`ThemeToggle.elm`'s `onClick` is the only thing
    // that ever triggers `update`'s `ThemeToggleMsg` branch), but every
    // mount compiles the same `Elm.Main` bundle, so `app.ports.setTheme`
    // exists on all of them regardless -- subscribing here unconditionally
    // is simpler than threading a "is this the theme mount" flag through.
    // Direct port-ified translation of `theme_toggle_script.js`'s own
    // `apply`/`localStorage.setItem` -- see `ThemeToggle.elm`'s module doc.
    if (app.ports && app.ports.setTheme) {
      app.ports.setTheme.subscribe(function (next) {
        document.documentElement.setAttribute('data-theme', next);
        try {
          localStorage.setItem('bb_loc_report_theme', next);
        } catch (e) {}
      });
    }
  }

  [
    { root: 'weighted-breakdown-chart-root', section: 'weighted_breakdown' },
    { root: 'loc-velocity-chart-root', section: 'loc_velocity' },
    { root: 'churn-table-root', section: 'churn' },
    { root: 'weighted-breakdown-table-root', section: 'weighted_breakdown_table' },
    { root: 'report-table-root', section: 'report_table' },
    { root: 'open-prs-table-root', section: 'open_prs_table' },
    { root: 'coefficients-root', section: 'coefficients' },
    { root: 'delivered-summary-table-root', section: 'delivered_summary_table' },
    { root: 'module-summary-table-root', section: 'module_summary_table' },
    { root: 'loc-velocity-table-root', section: 'loc_velocity_table' },
    { root: 'kpi-strip-root', section: 'kpi_strip' },
    { root: 'theme-toggle-root', section: 'theme_toggle' }
  ].forEach(function (m) {
    mount(m.root, m.section);
  });

  // `#monthly-trends-chart-root`/`#delivered-charts-chart-root` are no
  // longer placeholders already present in the server-rendered document --
  // `DeliveredSummaryTable.elm` renders them itself, as children of
  // `#delivered-summary-table-root`, only once that mount above has
  // actually run and only when `flags.charts` and the underlying data say
  // there's something to draw (see `DeliveredSummaryTable.elm`'s own
  // `chartsSection`). So they're mounted in this second pass, after the
  // loop above, rather than being mixed into that same array where
  // `document.getElementById` would always find them missing.
  [
    { root: 'monthly-trends-chart-root', section: 'monthly_trends' },
    { root: 'delivered-charts-chart-root', section: 'delivered_charts' }
  ].forEach(function (m) {
    mount(m.root, m.section);
  });
})();
