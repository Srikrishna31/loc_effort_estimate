(function () {
  if (!window.Elm || !window.Elm.Main) {
    return;
  }
  var node = document.getElementById('app-root');
  if (!node) {
    return;
  }
  var dataEl = document.getElementById('page-data');
  if (!dataEl) {
    return;
  }
  // `#page-data` is one JSON object, `{ rows: [...], weights: {...},
  // charts: bool, legends: {...} }` (see `render_elm_page_data_script`),
  // not the bare `rows` array Phase 4/5's per-mount tags used to hold --
  // re-stringify each field separately so `Main.elm`'s own
  // `flags.rows`/`flags.weights`/`flags.legends` still gets the plain
  // JSON string shape `Decode.decodeRows`/`Decode.decodeWeights`/
  // `Decode.decodeLegends` expect; `flags.charts` is already a plain
  // bool, nothing to decode.
  var pageData = JSON.parse(dataEl.textContent);
  var rows = JSON.stringify(pageData.rows);
  var weights = JSON.stringify(pageData.weights);
  var legends = JSON.stringify(pageData.legends || {});
  var notices = JSON.stringify(pageData.notices || {});
  var charts = !!pageData.charts;
  // Read once at mount time, after `head_theme_detect.js`'s synchronous
  // pre-paint script has already set it -- `ThemeToggle.init`'s starting
  // state, so the button's initial label always matches what's already
  // on screen.
  var theme = document.documentElement.getAttribute('data-theme') || 'light';
  var flags = {
    rows: rows,
    weights: weights,
    theme: theme,
    legends: legends,
    notices: notices,
    charts: charts
  };

  // The mount-collapsing phase (`ELM_FRONTEND_IMPLEMENTATION_PLAN.md`)
  // replaced this file's former two mounting passes (one per chart
  // gallery/table/reference section, plus a second pass for the four
  // chart galleries nested inside their owning table section's own DOM)
  // with this single call: `Main.elm`'s own `AppModel`/`viewApp` now
  // render every section, in document order, into this one root --
  // nothing left to mount a second time.
  var app = window.Elm.Main.init({ node: node, flags: flags });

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
})();
