(function () {
  if (!window.Elm || !window.Elm.Main) {
    return;
  }
  var dataEl = document.getElementById('page-data');
  if (!dataEl) {
    return;
  }
  // `#page-data` is one JSON object, `{ rows: [...], weights: {...} }` (see
  // `render_elm_page_data_script`), not the bare `rows` array Phase 4/5's
  // per-mount tags used to hold -- re-stringify each field separately so
  // every mount's `flags.rows`/`flags.weights` still gets the plain JSON
  // string shape `Decode.decodeRows`/`Decode.decodeWeights` expect.
  var pageData = JSON.parse(dataEl.textContent);
  var rows = JSON.stringify(pageData.rows);
  var weights = JSON.stringify(pageData.weights);
  var mounts = [
    { root: 'monthly-trends-chart-root', section: 'monthly_trends' },
    { root: 'weighted-breakdown-chart-root', section: 'weighted_breakdown' },
    { root: 'delivered-charts-chart-root', section: 'delivered_charts' },
    { root: 'loc-velocity-chart-root', section: 'loc_velocity' },
    { root: 'churn-table-root', section: 'churn' },
    { root: 'weighted-breakdown-table-root', section: 'weighted_breakdown_table' },
    { root: 'report-table-root', section: 'report_table' },
    { root: 'open-prs-table-root', section: 'open_prs_table' },
    { root: 'coefficients-root', section: 'coefficients' },
    { root: 'delivered-summary-table-root', section: 'delivered_summary_table' },
    { root: 'module-summary-table-root', section: 'module_summary_table' },
    { root: 'loc-velocity-table-root', section: 'loc_velocity_table' },
    { root: 'kpi-strip-root', section: 'kpi_strip' }
  ];
  mounts.forEach(function (mount) {
    var node = document.getElementById(mount.root);
    if (!node) {
      return;
    }
    window.Elm.Main.init({ node: node, flags: { section: mount.section, rows: rows, weights: weights } });
  });
})();
