(function () {
  var node = document.getElementById('monthly-trends-chart-root');
  var dataEl = document.getElementById('monthly-trends-chart-data');
  if (!node || !dataEl || !window.Elm || !window.Elm.Main) {
    return;
  }
  window.Elm.Main.init({ node: node, flags: dataEl.textContent });
})();
