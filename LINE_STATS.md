# `--line-stats`: comment/source/blank line classification

This document explains how `--line-stats` decides whether an added/removed
diff line is a **comment**, **source**, or **blank** line, what it
deliberately does *not* try to do, and which parts of the heuristic are
configurable versus hard-coded. It's a companion to the main
[README](./README.md), not a replacement — read that first for the overall
CLI/output format.

The algorithm is identical between the Rust (`src/comments/`, primary)
and Python (`python/bb_loc_report/comments.py`, secondary — `COMMENT_STYLES` /
`classify_line` / `parse_unified_diff_line_stats`) implementations, line
for line in behavior. Everything below applies to both.

---

## 1. What it is: a line-prefix heuristic, not a parser

`--line-stats` does **not** parse any language's actual grammar. It never
tokenizes code, never understands string literals, and never builds an AST.
It only does two cheap, per-line checks against the *raw text* of each
added/removed diff line:

1. Is the line blank after trimming whitespace?
2. Does it start with a known **line-comment prefix** for that file's
   extension (e.g. `//`, `#`, `--`), or does it look like it's inside — or
   opening/closing — a **block comment** (e.g. `/* ... */`, `<!-- ... -->`)?

Anything that's neither is counted as **source**. This is intentionally the
simplest thing that gets the common cases right, in exchange for being
wrong on edge cases a real parser would handle correctly (see §4).

## 2. How a diff is classified end to end

For each PR with `--line-stats` set, the tool makes **one extra API call**
per PR — `GET /2.0/repositories/{workspace}/{repo}/pullrequests/{id}/diff`
— to fetch the full unified diff text (the default diffstat-only run never
needs this; it costs one more HTTP round trip per PR, hence the flag being
opt-in).

The diff text is then walked line by line:

1. **File boundaries** — a line starting with `diff --git ` starts a new
   file entry; everything between two such markers belongs to that file.
2. **Paths** — the `--- a/...` and `+++ b/...` lines give the old-side and
   new-side paths (`a/`/`b/` prefixes stripped; `/dev/null` means
   added/deleted file). Each side's path independently determines that
   side's **comment style** via its extension (§3) — relevant for renames
   where the extension changes, or added/deleted files where only one side
   exists.
3. **Hunk headers** (`@@ ... @@`) and the `\ No newline at end of file`
   marker are skipped; they carry no content to classify.
4. **Content lines** — every remaining line starts with `+`, `-`, or a
   space (context):
   - `+content` → classify `content` using the **new-side** style and
     in-block state, increment `comment_added` / `source_added` /
     `blank_added`.
   - `-content` → classify using the **old-side** style and in-block
     state, increment the matching `*_removed` counter.
   - ` content` (context, unchanged) → classify on *both* sides to advance
     each side's in-block-comment state correctly, but **don't count it**
     anywhere — context lines are neither added nor removed.

### In-block-comment state

Because a diff hunk can start or end in the middle of a multi-line block
comment, the tool tracks one boolean per side (`old_in_block`,
`new_in_block`) per file, carried from line to line:

- If already inside a block comment and the line contains the block's end
  token (e.g. `*/`), the line is a comment and the state flips back to "not
  in block".
- If already inside a block comment and the end token isn't found, the
  line is a comment and the state stays "in block".
- If not inside a block comment: check line-comment prefixes first, then
  whether the line *starts with* the block-open token (e.g. `/*`); if the
  same line also contains the close token, the block is considered closed
  immediately (single-line `/* ... */`) and state doesn't persist.
- Otherwise: **source**.

This state is **per file, per side, reset at each `diff --git` boundary** —
it does not persist across files, and the old-side and new-side states are
completely independent of each other (they can be in different nesting
states if e.g. a block comment was added on one side only).

### What counts as "blank"

A line counts as blank if it is empty **after `.strip()`/`.trim()`** —
so a line with only whitespace is blank, regardless of comment state. This
check happens *before* the in-block-comment check, so a blank line inside a
block comment is still counted as blank, not as a comment line.

## 3. The comment-style table (what's configurable, what isn't)

Each file gets a `CommentStyle` looked up by **basename or extension**,
case-insensitively:

| Style | Line prefixes | Block start/end | Extensions |
|---|---|---|---|
| C-style | `//` | `/*` … `*/` | `.c .h .cpp .cc .cxx .hpp .hxx .java .js .jsx .ts .tsx .go .rs .cs .swift .kt .kts .scala .mm .php .proto .v .sv` |
| Hash-only | `#` | — | `.py .rb .sh .bash .zsh .yaml .yml .toml .pl .pm .r`, and the special filenames `Dockerfile`, `Makefile` |
| SQL | `--` | `/*` … `*/` | `.sql` |
| Lua | `--` | `--[[` … `]]` | `.lua` |
| HTML | *(none)* | `<!--` … `-->` | `.html .htm .xml .vue .svelte` |
| CSS | *(none)* | `/*` … `*/` | `.css .scss .less` |
| PowerShell | `#` | `<#` … `#>` | `.ps1` |
| VHDL | `--` | — | `.vhd .vhdl` |
| INI | `#` `;` | — | `.ini .cfg` |

Notes on the table:
- It's matched by **file extension** (the part after the last `.` in the
  basename) or by **exact basename** for `Dockerfile`/`Makefile` (no
  extension to key off). Matching is case-insensitive on both.
- An extension/filename **not** in this table resolves to `style = None`,
  and every line in that file — comment-looking or not — is counted as
  **source**. This is deliberate: the tool never guesses at a comment
  syntax it doesn't know, to avoid false positives being worse than false
  negatives.
- There's no generic fallback like "assume `#` for anything unknown" — an
  unrecognized extension always means 100% source lines for that file.

### What is and isn't currently configurable

The table above is built in, but it can be **extended or overridden per
project** via an optional `comment_styles:` section in
`report_settings.yaml`, instead of editing the source:

```yaml
comment_styles:
  # A key starting with "." overrides/adds an extension (case-insensitive,
  # leading dot stripped at lookup time).
  ".myext":
    line_prefixes: ["//"]   # optional; omit or [] for a block-only style
    block_start: "/*"       # optional
    block_end: "*/"         # optional; only meaningful with block_start

  # A key with no leading "." overrides/adds an exact special-filename
  # match instead, the same way Dockerfile/Makefile are matched today.
  "Jenkinsfile":
    line_prefixes: ["//"]
```

Each entry **fully replaces** any built-in style for the same
extension/filename (fields aren't merged field-by-field) and is merged on
top of the built-in table at startup — extensions/filenames not
mentioned keep their built-in style (or stay unrecognized, i.e. "always
source", if they had none). At least one of `line_prefixes`
(non-empty) or `block_start` is required per entry; a config with neither
is rejected at startup as invalid (almost certainly a mistake, since such
an entry would never classify anything as a comment).

This is implemented by:
- Rust: `comments::CommentStyleTable::with_overrides` (`src/comments/
  styles.rs`), fed from the `Config.comment_styles` field
  (`src/config.rs`), deserialized into `CommentStyleOverride` and
  validated (`validate()`) at config-load time.
- Python: `build_comment_style_tables()` / `validate_comment_style_override()`
  (`python/bb_loc_report/comments.py`), called once in `main()` right after
  `load_config()`.

Adding a **built-in** extension/language (as opposed to a per-project
config override) is still a small, mechanical source change in both
places:
- Rust: `CommentStyleTable::built_in()` in `src/comments/styles.rs`.
- Python: the `COMMENT_STYLES` / `SPECIAL_FILENAMES` dicts near the top of
  `python/bb_loc_report/comments.py`.

**What *is* user-controlled**, independent of the classification heuristic
itself:
- `--line-stats` / omit it — the whole feature is opt-in per run.
- `comment_styles:` (config) — see above; extends/overrides the
  extension/filename → style table itself.
- `exclude_patterns` (config) / `--exclude` (CLI) — files matching an
  exclude pattern never contribute to `comment_lines_*`/`source_lines_*`/
  `blank_lines_*` totals, exactly as they're excluded from the regular
  added/removed totals. Exclusion is applied in `summarize_line_stats`
  *after* classification, against the **new-side path** of each diff file
  entry (so renaming a file into/out of an excluded pattern is handled by
  whichever path the file ended up at).

## 4. Known limitations (by design)

These are accepted trade-offs, not bugs — fixing them would require a real
per-language lexer, which was explicitly ruled out in favor of a
fast, dependency-free heuristic:

- **String literals containing comment tokens** — a line like
  `print("// not a comment")` is not distinguished from an actual `//`
  comment if the line happens to *start* with the token after trimming;
  conversely a comment token appearing mid-line (not as the first
  non-whitespace characters) is correctly ignored for line-comments, but a
  block-comment *start* token appearing after other code on the same line
  is still **not** detected (only a `line.startswith(block_start)` check is
  done, not a scan for the token anywhere in the line).
- **Independent added/removed counts, no change-pairing** — `comment_added`
  and `comment_removed` (etc.) are separate totals over all `+` lines and
  all `-` lines respectively. There is no attempt to pair an adjacent
  removed line with an added line as a single "line changed" — this was an
  explicit design decision (see the CLI's `--line-stats` help text and the
  main README) because that pairing is itself ambiguous for anything but a
  literal 1:1 line replacement.
- **No nested-comment awareness** beyond the single open/close pair per
  style — e.g. a block comment inside another block comment (where the
  language even allows it) is not modeled; the first close token ends the
  block.
- **Multi-line string literals in languages that also use that same token
  for a line comment** (not actually present in the current table's
  styles, but a risk if extending it) are not distinguished from comments.
- **The file extension/basename is the only signal** — a file's *actual*
  content isn't sniffed; a `.txt` file full of C code would be classified
  using no style (unrecognized extension → all source), and a `.c` file
  that's secretly a shell script would be classified using C-style rules
  regardless of its real content.
- **Binary files** never appear in a unified diff's line-by-line content in
  a way this parser can classify meaningfully; Bitbucket's diff endpoint
  omits their line content, so they naturally contribute zero to every
  counter (consistent with how the diffstat-based totals already treat
  binary files' `lines_added`/`lines_removed` as `0`/`null`).

## 5. Where to look in the code

| Concern | Rust (primary) | Python (secondary) |
|---|---|---|
| Built-in comment-style table | `CommentStyleTable::built_in()` (`src/comments/styles.rs`) | `COMMENT_STYLES`, `SPECIAL_FILENAMES` (`python/bb_loc_report/comments.py`) |
| Config overrides (`comment_styles:`) | `CommentStyleOverride`, `CommentStyleTable::with_overrides()` (`src/comments/styles.rs`), `Config.comment_styles` (`src/config.rs`) | `build_comment_style_tables()`, `validate_comment_style_override()` (`python/bb_loc_report/comments.py`) |
| Per-line classification | `classify_line()` | `classify_line()` (`python/bb_loc_report/comments.py`) |
| Diff parsing / per-file accumulation | `parse_unified_diff_line_stats()` | `parse_unified_diff_line_stats()` (`python/bb_loc_report/comments.py`) |
| Exclude-pattern filtering + totals | `summarize_line_stats()` | `summarize_line_stats()` (`python/bb_loc_report/comments.py`) |
| Diff fetch (extra API call) | `BitbucketClient::fetch_pr_diff()` | `fetch_line_stats()` (`python/bb_loc_report/fetch.py`) |
| Cache storage for parsed per-file results | `cache::cached_line_stats()` / `cache::store_cache_line_stats()` | `cached_line_stats()` / `store_cache_line_stats()` |

Both modules have unit tests covering: C-style line + block comments,
Python-style `#` comments and blanks, exclude-pattern filtering before
summarization, unrecognized extensions always resolving to source, and
`comment_styles:` config overrides (adding a new extension, replacing a
built-in one, overriding a special filename, and rejecting an invalid
override at config-load time).
