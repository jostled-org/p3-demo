# P3 · Capability history

[Open the offline prototype](index.html) · [View the desktop preview](preview.png)

**When did Pedant first detect file writes?** The prototype traces the first reported `file_write` to layout persistence. Pedant 0.34.0 missed an earlier `fs::write` in the CSS generator. [Pedant issue #90](https://github.com/jostled-org/pedant/issues/90) documents the limitation.

This prototype preserves the original Pedant 0.34.0 snapshot. The [current dashboard](../../README.md#capability-history) includes the fix for #90 and traces the first match to the CSS generator ten days earlier.

![Capability history with the first reported file_write selected](preview.png)

## The first minute

1. **Arrive at the change.** The selected bar is [b3addd4](https://github.com/jostled-org/p3-demo/commit/b3addd4), March 22. Findings rose from five to ten. The four category rows explain the increase. Only `file_write` is new.
2. **Read the evidence.** The selected row leads to `save_snapshot` in `demo-presets/src/persist.rs`. The highlighted call creates the parent directory for the saved layout. Open the source link to verify it at that commit.
3. **Test the claim.** Choose **Trace file writes**. It selects the first revision containing that category and isolates its one matching row. Step back one revision. The table is empty and the previous source disappears. Step forward to recover the match.
4. **Try a counterexample.** Select `process_exec` and inspect `ExitCode`. Pedant detected a name associated with process control. The source shows a status code. A visitor can now explain why a match alone cannot establish runtime behavior.
5. **Explore the other two libraries.** Drag the divider, change themes, switch to JavaScript and inspect the animation timer. The same selected revision survives these interactions. The footer links lead to the dedicated layout and theme demos.

## Screen and interaction contract

The chart answers *when*, the category list answers *what*, and the bottom pair answers *where and why*. Keep all four visible together on a wide display. A second distribution chart would duplicate the four counts and push evidence below the fold.

| Region | Presentation | Behavior |
|---|---|---|
| Project bar | P3 mark, repository, branch, data notes and theme selector | Open a modal with scan scope, versions and links. Restore focus to its opener on close. |
| Timeline | Stacked bars in first-parent order, fixed category order, zero baseline, selected hash and date | Click, tap or use Left/Right. Home and End jump to the boundaries. Label the axis by commit order since the elapsed time between commits varies. |
| Capabilities | Label, match count and signed change from the immediate parent | Select one category to emphasize it across history and filter the grid. Select it again to remove that filter. Keep all counts visible. |
| Findings | Capability, repository-relative path and line number | Apply language and category filters together. Show visible and total rows. Selecting a row replaces the evidence without moving keyboard focus. |
| Evidence | File link, numbered excerpt, marked expression, origin and plain-language interpretation | Use the exact selected revision for the excerpt and link. Scroll long lines horizontally within the panel. Include the full file path even if the table truncates it. |
| Footer | Analyzer version, analysis tier, gate verdict count, related demos | Explain how a successful scan with zero verdicts differs from an unavailable scan. |

The **Latest** action means the latest included revision. It preserves filters. **Clear filter** clears both language and category while retaining the revision. **Trace file writes** resets both filters, then applies `file_write`. Theme and pane size survive each action.

### Layout and input

- Above 1050 CSS pixels, give the upper row roughly 69% history and 31% categories. Start the lower split at 48% findings. Clamp to 38–62% to protect source width. Support drag, arrow keys in two-point increments, Home, End and Enter to reset. Double-click also resets.
- At 781–1050 pixels, keep history and categories side by side. Stack findings over evidence. Keep the selected row visible and scroll the evidence into view on activation.
- At 780 pixels and below, stack all regions in reading order. Keep previous and next controls available for precise touch selection. On small screens show the short hash and allow the commit subject to truncate. Preserve the full subject in the accessible name of the selected bar.
- Use a single tab stop for the chart. Announce the revision, counts and active filters after committed changes. Provide textual counts, a selected border, explicit change signs and a **New** label alongside color. Never require hover to find evidence.
- Keep global layout shortcuts out of text fields, menus and grids. The source viewer owns horizontal scrolling. Respect reduced motion. Resizing and theme changes preserve the selected record and focus.

### Visual system

Use a quiet background, raised work surfaces, compact sans-serif headings and monospaced identifiers. The three rectangles in the P3 mark echo the panel layout. Match each category to the same color everywhere. Reserve stronger emphasis for the active revision and source line.

| Category | Tokyo Night reference | Meaning |
|---|---|---|
| File write | Mint | Directory or file modification match |
| File read | Blue | Filesystem reference classified as a read |
| Process execution | Violet | Process API or name match |
| System time | Amber | Clock or elapsed-time reference |

These are categorical colors. Reserve error styling for scan failures and explicit deny verdicts. Use palette-core's resolved foreground, surfaces, focus and syntax slots. Bind series colors to distinct palette slots and check text against the actual panel background. Use a readable foreground when an accent fails contrast. Keep the colored marker beside it.

## Data contract

The prototype embeds a frozen dataset in `index.html`. Its 32 revisions run from `c50af8e` through `c2478f1`. Each source tree was scanned with Pedant 0.34.0. The source roots are `src`, `demo-presets/src`, `egui-demo/src`, `wasm-demo/src` and `wasm-demo/www/app.js` wherever present. All 32 default syntactic gate runs succeeded with zero verdicts. Excerpts are real source. Short interpretations are editorial.

For the production build, emit a versioned static dataset. Keep analyzer dependencies on the build host. The browser only needs the resulting data, layout, theme and interaction code.

| Record | Required fields |
|---|---|
| Dataset | Schema version, repository, branch, head SHA, Pedant version, analysis tier, included roots, ordered revisions |
| Revision | Full SHA, first-parent SHA when present, author date, subject, scan status, finding IDs, gate status and verdicts |
| Finding | Revision-scoped ID, language, capability, origin, execution context when supplied, relative path, location, evidence and excerpt ID |
| Excerpt | First line number, source lines and optional enclosing symbol |
| Comparison | Base and target SHAs, new and dropped categories from Pedant diff, signed per-category count changes |

**Build sequence.** Fetch full first-parent history in the Pages build. Read the selected source files from each Git tree without executing historical code. Run the same pinned `pedant capabilities` and `pedant gate --format json` over the declared roots. Compare adjacent successful profiles with `pedant diff`. Normalize paths, validate source ranges and deduplicate identical excerpts. Generate the manifest and data together. A failed current scan or invalid artifact fails the build before deployment. Preserve any missing historical scan as an explicit gap.

**Comparison rules.** A category is new when absent in the baseline and present in the target. A count change is the difference in matches, independent of line motion. Never label five additional matches as five new capabilities. An initial revision has no baseline. A missing baseline has no delta. A missing scan has no count. Distinguish each from a measured zero.

**Selection rules.** The shared model owns the selected revision, optional category, language, finding, theme ID and split ratio. Derive visible rows from the revision and filters. Keep the selected finding if it still exists. Across revisions, retain a match only when path, capability, origin and evidence identify a unique candidate. Otherwise choose the first visible row in deterministic order or clear the evidence. Keep source line numbers as display metadata. Use the full SHA in links.

**Publication.** Publish only allowlisted tracked source and bounded excerpts. Render file names, excerpts and commit messages as text. Restrict outbound links to this repository and fixed documentation destinations. Keep absolute local paths and tool environment data out of published artifacts. Publish the analyzed head and analyzer version alongside results so visitors can reproduce the snapshot.

## Production integration

The HTML prototype establishes presentation and behavior using browser controls. It runs offline. The proposed Rust implementation uses the released libraries directly.

| Owner | Responsibility |
|---|---|
| Build-side generator | Produce the validated static dataset. Keep Pedant CLI execution separate from the rendering crates. |
| Shared dashboard model | Own immutable revision data, selection and filter transitions. Expose typed actions and derived views to renderers. Keep this state independent of the preset explorer's panel mutation logic. |
| Panes 0.26, CSS 0.15 and Leptos 0.1.2 | Use stable panel identities and mounted controls. Use adaptive CSS for compatible wrapper trees and measured resolved panels for the adjustable split. Keep the same child order across width changes. |
| Panes-widgets 0.3 | Use choices for languages, a grid for findings, a modal for data notes and keyed intents for selection. Enable only the required renderer features. |
| Panes-charts 0.1.2 | Resolve the stacked series once per plot size or data change. Map chart targets back to revisions. Share selection across keyboard and pointer inspection. Use SVG for this small dataset. |
| Palette-core 0.16.2 | Resolve the selected preset, apply scoped CSS and map semantic roles into widgets. Use Syntect on the build host to produce source token roles for theme-aware highlighting. |
| Pages workflow | Add a dedicated browser entry under `dashboard/`. Retain the existing root and `wasm/` builds. Load the same generated data for native renderers. |

Use a shared Rust model for terminal and egui views. In a narrow terminal, show the active region full width with a region switcher and the selected hash in the status line. Map each renderer's input to the same revision, category and finding actions. Keep the timeline usable when multiple commits occupy a single terminal cell by navigating the original ordered IDs.

## Further investigations in the same workspace

Each investigation starts from a selected row and has its own evidence requirement. Keep these controls out of the interface until their data is available.

- **Who calls this?** Use pedant-snippet to trace `save_snapshot` to the terminal run loop and egui exit handler. Offer a topology chart with a keyboard-accessible list of the same edges. For syntax-only languages, provide an outline and source lookup with an explicit coverage label.
- **What changed in a dependency?** Compare two recorded attestations for the same package. Show changed capabilities, version, source identity and execution context. Keep dependency evidence separate from application counts.
- **Why did the gate fire?** Present the rule, verdict, evidence and explanation from a recorded gate run. For teaching examples, label the fixture and keep it outside repository totals.

## Acceptance checks

| Action | Expected observation |
|---|---|
| Open the design | Revision 16 of 32, `b3addd4`, shows ten matches, one new category and the directory creation call. |
| Trace file writes and step backward | `ac292fa` shows zero of five matches under the filter. No stale source remains. |
| Clear filters and visit the first revision | Zero of zero matches, no comparison and no previous action. |
| Jump to the latest recorded revision and select JavaScript | One of ten matches, with `performance.now` in `app.js`. |
| Select process execution at the latest revision | Four matches. The exit status explanation distinguishes the category from runtime behavior. |
| Change theme and resize | Selection, filters and revision survive. A phone can reach all content without page-wide horizontal scrolling. |
| Feed a missing historical scan to the production model | Show a gap with unavailable comparison. Keep valid neighboring records navigable. |
| Publish a new head | The existing showcase URLs still work and every source link targets its recorded SHA. |
