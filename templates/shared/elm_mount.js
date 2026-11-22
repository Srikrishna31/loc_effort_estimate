(function () {
  if (!window.Elm || !window.Elm.Main) {
    return;
  }
  var mounts = [
    { root: 'monthly-trends-chart-root', data: 'monthly-trends-chart-data', section: 'monthly_trends' },
    { root: 'weighted-breakdown-chart-root', data: 'weighted-breakdown-chart-data', section: 'weighted_breakdown' },
    { root: 'delivered-charts-chart-root', data: 'delivered-charts-chart-data', section: 'delivered_charts' },
    { root: 'loc-velocity-chart-root', data: 'loc-velocity-chart-data', section: 'loc_velocity' },
    { root: 'churn-table-root', data: 'churn-table-data', section: 'churn' },
    { root: 'weighted-breakdown-table-root', data: 'weighted-breakdown-table-data', section: 'weighted_breakdown_table' },
    { root: 'report-table-root', data: 'report-table-data', section: 'report_table' },
    { root: 'open-prs-table-root', data: 'open-prs-table-data', section: 'open_prs_table' }
  ];
  mounts.forEach(function (mount) {
    var node = document.getElementById(mount.root);
    var dataEl = document.getElementById(mount.data);
    if (!node || !dataEl) {
      return;
    }
    window.Elm.Main.init({ node: node, flags: { section: mount.section, rows: dataEl.textContent } });
  });
})();
