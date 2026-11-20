(function () {
  function cellText(td) {
    return td ? (td.textContent || '').trim() : '';
  }

  function parseNumeric(s) {
    if (s === '') return NaN;
    var t = s.replace(/[,%]/g, '').trim();
    if (t === '' || t === '-') return NaN;
    return Number(t);
  }

  function closePanel(panel) {
    if (panel && panel.parentNode) panel.parentNode.removeChild(panel);
  }

  // A "summary" row (subtotal/total/grand-total/file-row) is itself an
  // already-aggregated rollup of other visible rows, so it must never be
  // counted a second time when a GRAND TOTAL recomputes from "currently
  // visible rows" -- see `row_style_class`/`module_row_style_class` for
  // where each of these classes comes from.
  function isSummaryRow(row) {
    return /(^|\s)(subtotal|total|grand-total|file-row)(\s|$)/.test(row.className || '');
  }

  function isGrandTotalRow(row) {
    return /(^|\s)grand-total(\s|$)/.test(row.className || '');
  }

  // Recomputes every GRAND TOTAL row's `data-agg`-marked cells (see
  // `th_tag`) from the data currently visible in `tbody` -- i.e. every row
  // that isn't itself a GRAND TOTAL/Total/Subtotal/file-row, and isn't
  // hidden by an active filter. A table with no GRAND TOTAL row at all is
  // a no-op. Three `data-agg` grammars: "sum"/"sum2" (plain numeric sum,
  // "sum2" formats to 2 decimals), an "avg:N:D" column (= sum(col N) /
  // sum(col D), its own two source columns), and "ratio" (= sum(data-num)
  // / sum(data-den) * 100 read off each leaf row's own cell attributes,
  // for a derived percentage whose true denominator isn't itself a
  // displayed column).
  function recomputeGrandTotals(table) {
    var thead = table.tHead;
    var tbody = table.tBodies[0];
    if (!thead || !tbody || !thead.rows.length) return;
    var headerRow = thead.rows[0];
    var allRows = Array.prototype.slice.call(tbody.rows);
    var grandRows = allRows.filter(isGrandTotalRow);
    if (!grandRows.length) return;
    var leafRows = allRows.filter(function (r) {
      return !isSummaryRow(r) && r.style.display !== 'none';
    });

    Array.prototype.forEach.call(headerRow.cells, function (th, col) {
      var agg = th.getAttribute('data-agg');
      if (!agg) return;
      var result;
      if (agg === 'sum' || agg === 'sum2') {
        var total = 0;
        leafRows.forEach(function (r) {
          var n = parseNumeric(cellText(r.cells[col]));
          if (!isNaN(n)) total += n;
        });
        result = agg === 'sum2' ? total.toFixed(2) : String(total);
      } else if (agg === 'ratio') {
        var num = 0, den = 0;
        leafRows.forEach(function (r) {
          var cell = r.cells[col];
          if (!cell) return;
          var n = parseFloat(cell.getAttribute('data-num'));
          var d = parseFloat(cell.getAttribute('data-den'));
          if (!isNaN(n)) num += n;
          if (!isNaN(d)) den += d;
        });
        result = (den > 0 ? num / den * 100 : 0).toFixed(2) + '%';
      } else if (agg.indexOf('avg:') === 0) {
        var parts = agg.split(':');
        var numCol = parseInt(parts[1], 10);
        var denCol = parseInt(parts[2], 10);
        var numTotal = 0, denTotal = 0;
        leafRows.forEach(function (r) {
          var n = parseNumeric(cellText(r.cells[numCol]));
          var d = parseNumeric(cellText(r.cells[denCol]));
          if (!isNaN(n)) numTotal += n;
          if (!isNaN(d)) denTotal += d;
        });
        result = (denTotal > 0 ? numTotal / denTotal : 0).toFixed(2);
      } else {
        return;
      }
      grandRows.forEach(function (gr) {
        if (gr.cells[col]) gr.cells[col].textContent = result;
      });
    });
  }

  function enhanceTable(table) {
    var thead = table.tHead;
    var tbody = table.tBodies[0];
    if (!thead || !tbody || !thead.rows.length) return;
    var headerRow = thead.rows[0];
    var ncols = headerRow.cells.length;
    var filters = new Array(ncols).fill(null); // null = no active filter (all values pass)
    var sortState = { col: -1, ascending: true };
    var activePanel = null;
    var activeBtn = null;

    function bodyRows() {
      return Array.prototype.slice.call(tbody.rows);
    }

    function applyFilters() {
      bodyRows().forEach(function (row) {
        // A GRAND TOTAL row is always shown, even when its own cells
        // wouldn't otherwise pass the active filters (e.g. its blank "PR
        // State" cell against a filter that excludes blanks) -- it's the
        // one row whose whole point is to reflect "the rows the filter
        // selected", so recomputeGrandTotals needs somewhere visible to
        // write that number.
        if (isGrandTotalRow(row)) {
          row.style.display = '';
          return;
        }
        var visible = true;
        for (var c = 0; c < ncols; c++) {
          if (filters[c] !== null && !filters[c].has(cellText(row.cells[c]))) {
            visible = false;
            break;
          }
        }
        row.style.display = visible ? '' : 'none';
      });
      recomputeGrandTotals(table);
    }

    function sortByColumn(col, ascending) {
      var rows = bodyRows();
      var numeric = rows.every(function (r) {
        var t = cellText(r.cells[col]);
        return t === '' || !isNaN(parseNumeric(t));
      });
      rows.sort(function (a, b) {
        var ta = cellText(a.cells[col]);
        var tb = cellText(b.cells[col]);
        var cmp;
        if (numeric) {
          var na = parseNumeric(ta);
          var nb = parseNumeric(tb);
          if (isNaN(na)) na = -Infinity;
          if (isNaN(nb)) nb = -Infinity;
          cmp = na - nb;
        } else {
          cmp = ta.localeCompare(tb, undefined, { numeric: true, sensitivity: 'base' });
        }
        return ascending ? cmp : -cmp;
      });
      rows.forEach(function (r) {
        tbody.appendChild(r);
      });
    }

    function closeActivePanel() {
      if (activePanel) {
        closePanel(activePanel);
        activePanel = null;
      }
      if (activeBtn) {
        activeBtn.setAttribute('aria-expanded', 'false');
        activeBtn = null;
      }
    }

    function openFilterPanel(col, btn) {
      if (activeBtn === btn) {
        closeActivePanel();
        return;
      }
      closeActivePanel();

      var values = {};
      bodyRows().forEach(function (row) {
        values[cellText(row.cells[col])] = true;
      });
      var uniq = Object.keys(values).sort(function (a, b) {
        return a.localeCompare(b, undefined, { numeric: true, sensitivity: 'base' });
      });
      var current = filters[col];

      var panel = document.createElement('div');
      panel.className = 'filter-panel';

      var search = document.createElement('input');
      search.type = 'text';
      search.placeholder = 'Search values...';
      panel.appendChild(search);

      var controls = document.createElement('div');
      controls.className = 'filter-controls';
      var selectAll = document.createElement('a');
      selectAll.textContent = 'Select all';
      var clearAll = document.createElement('a');
      clearAll.textContent = 'Clear';
      controls.appendChild(selectAll);
      controls.appendChild(clearAll);
      panel.appendChild(controls);

      var list = document.createElement('div');
      list.className = 'filter-list';
      panel.appendChild(list);

      var entries = uniq.map(function (v) {
        var label = document.createElement('label');
        var cb = document.createElement('input');
        cb.type = 'checkbox';
        cb.checked = current === null || current.has(v);
        label.appendChild(cb);
        label.appendChild(document.createTextNode(' ' + (v === '' ? '(blank)' : v)));
        list.appendChild(label);
        return { cb: cb, value: v, label: label };
      });

      search.addEventListener('input', function () {
        var q = search.value.toLowerCase();
        entries.forEach(function (e) {
          e.label.style.display = e.value.toLowerCase().indexOf(q) === -1 ? 'none' : '';
        });
      });
      selectAll.addEventListener('click', function (ev) {
        ev.preventDefault();
        entries.forEach(function (e) {
          if (e.label.style.display !== 'none') e.cb.checked = true;
        });
      });
      clearAll.addEventListener('click', function (ev) {
        ev.preventDefault();
        entries.forEach(function (e) {
          if (e.label.style.display !== 'none') e.cb.checked = false;
        });
      });

      var actions = document.createElement('div');
      actions.className = 'filter-actions';
      var apply = document.createElement('button');
      apply.type = 'button';
      apply.textContent = 'Apply';
      var cancel = document.createElement('button');
      cancel.type = 'button';
      cancel.textContent = 'Cancel';
      actions.appendChild(cancel);
      actions.appendChild(apply);
      panel.appendChild(actions);

      apply.addEventListener('click', function () {
        var checked = entries.filter(function (e) { return e.cb.checked; }).map(function (e) { return e.value; });
        filters[col] = checked.length === uniq.length ? null : new Set(checked);
        btn.classList.toggle('filter-active', filters[col] !== null);
        applyFilters();
        closeActivePanel();
      });
      cancel.addEventListener('click', function () {
        closeActivePanel();
      });

      document.body.appendChild(panel);
      var btnRect = btn.getBoundingClientRect();
      var panelRect = panel.getBoundingClientRect();
      var left = btnRect.left;
      if (left + panelRect.width > window.innerWidth - 8) {
        left = Math.max(8, window.innerWidth - panelRect.width - 8);
      }
      var top = btnRect.bottom + 4;
      if (top + panelRect.height > window.innerHeight - 8) {
        top = Math.max(8, btnRect.top - panelRect.height - 4);
      }
      panel.style.left = left + 'px';
      panel.style.top = top + 'px';
      btn.setAttribute('aria-expanded', 'true');
      activePanel = panel;
      activeBtn = btn;
    }

    var filterRow = document.createElement('tr');
    filterRow.className = 'filter-row';

    Array.prototype.forEach.call(headerRow.cells, function (th, col) {
      var label = document.createElement('span');
      label.className = 'col-label';
      label.textContent = th.textContent;
      var arrow = document.createElement('span');
      arrow.className = 'sort-arrow';
      th.textContent = '';
      th.appendChild(label);
      th.appendChild(arrow);
      label.addEventListener('click', function () {
        var ascending = sortState.col === col ? !sortState.ascending : true;
        sortState = { col: col, ascending: ascending };
        sortByColumn(col, ascending);
        Array.prototype.forEach.call(headerRow.cells, function (c) {
          var a = c.querySelector('.sort-arrow');
          if (a) a.textContent = '';
        });
        arrow.textContent = ascending ? ' \u25B2' : ' \u25BC';
      });

      var filterCell = document.createElement('th');
      // Mirror the header cell's own `.sticky-col` (see `.sticky-col` in
      // head.html) onto this column's filter cell too, so the two sticky
      // rows -- column labels and filter buttons -- both keep the same
      // column pinned to the left edge instead of just the top one.
      if (th.classList.contains('sticky-col')) filterCell.classList.add('sticky-col');
      var btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'filter-btn';
      btn.textContent = '\u25BC Filter';
      btn.setAttribute('aria-expanded', 'false');
      btn.addEventListener('click', function (ev) {
        ev.stopPropagation();
        openFilterPanel(col, btn);
      });
      filterCell.appendChild(btn);
      filterRow.appendChild(filterCell);
    });

    thead.appendChild(filterRow);

    // Both this row and the column-label row above it are `position:
    // sticky` (see `th` in head.html); left at the shared default of
    // `top: 0` they would both stick to the same spot and overlap, hiding
    // the column titles once the table scrolls. Offsetting this row by
    // the natural (pre-scroll) top-to-top distance between the two rows
    // keeps them stacked instead -- using that gap directly, rather than
    // the label row's own `height`, avoids a few stray pixels of overlap
    // from how table-cell borders are measured.
    var filterRowTop =
      (filterRow.getBoundingClientRect().top - headerRow.getBoundingClientRect().top) + 'px';
    Array.prototype.forEach.call(filterRow.cells, function (cell) {
      cell.style.top = filterRowTop;
    });

    document.addEventListener('click', function (ev) {
      if (activePanel && !activePanel.contains(ev.target)) {
        closeActivePanel();
      }
    });
    window.addEventListener('scroll', function () {
      if (activePanel) closeActivePanel();
    }, true);
  }

  Array.prototype.forEach.call(document.querySelectorAll('table.data-table'), enhanceTable);
})();

