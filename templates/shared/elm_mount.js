(function () {
  if (!window.Elm || !window.Elm.Main) {
    return;
  }
  var mounts = [
    { root: 'monthly-trends-chart-root', data: 'monthly-trends-chart-data', section: 'monthly_trends' },
    { root: 'weighted-breakdown-chart-root', data: 'weighted-breakdown-chart-data', section: 'weighted_breakdown' }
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
