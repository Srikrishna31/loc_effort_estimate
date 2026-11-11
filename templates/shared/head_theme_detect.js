  // Applied synchronously here (before <body> parses/paints) so a repeat
  // visit with a saved preference never flashes the wrong theme for a
  // frame -- `THEME_TOGGLE_SCRIPT`'s button only has to handle the click,
  // not this initial choice. A first-ever visit (nothing in localStorage
  // yet) falls back to the OS/browser's own light-vs-dark preference.
  (function () {
    try {
      var saved = localStorage.getItem('bb_loc_report_theme');
      var theme = saved || ((window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) ? 'dark' : 'light');
      document.documentElement.setAttribute('data-theme', theme);
    } catch (e) {}
  })();

