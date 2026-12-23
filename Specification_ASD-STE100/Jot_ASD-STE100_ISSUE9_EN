# Jot - Specification

Nov 25, 2026 · Al · Rewritten in Simplified Technical English (ASD-STE100 Issue 9): Dec 12, 2026

Jot is a single-file Markdown note editor for Windows 10 x64. The user writes plain Markdown. The program hides the markup. It shows the markup only on the line that has the caret, as Obsidian does.

This description is for build 25.11.2026-10. The program is one file, `main.rs`, of about 3100 lines. It uses Rust edition 2024 and has no external crates.

**Note on the language.** This text follows the writing rules of ASD-STE100 Issue 9. A script checked the sentence length and the dictionary. The author did not use an STE check tool. The Russian version is in a different file with the same section numbers.

## 1. Purpose, limits, environment

**Users and goals.** Jot is a small tool for one author (Al). It has these goals:

- Keep notes as plain `.md` files in one folder.
- Start immediately.
- Use a small quantity of memory.
- Show a live preview without a browser engine.

**How the author made this document.** This document follows the principles of a software design description. It gives what the system does and how the author made it. It also gives the decisions, the causes for them, the limits, and the assumptions. The sources are the NASA requirement ([NASA SWE-111](https://swehb.nasa.gov/spaces/7150/pages/16450560/SWE-111+-+Software+Design+Description)) and the IDEF6 method ([IDEF6](https://en.wikipedia.org/wiki/IDEF6)). The NASA requirement is that each decision has its cause, its assumptions, and its limits. IDEF6 divides the information into specification (what), rationale (why and how), and history (which steps). Thus each item below has the same frame: **What - How - Why - Not used - Limits**.

**In scope**

- One user, local files, and one note root folder with subfolders.
- Markdown editing with live styling, tables, images, folding of headings, a tree, and search.
- Notes go in and out of the program only as plain files. The program does not import files. It does not convert files.

**Out of scope**

- Synchronization, plug-ins, link graphs, cloud, and collaboration.
- Screen readers and full accessibility. The author does not want them in the program.
- Other operating systems and 32-bit Windows.

**Target environment**

| Parameter | Value |
| --- | --- |
| Operating system | Windows 10 x64 |
| Language, edition | Rust, edition 2024 |
| Dependencies | Only WinAPI and COM. The code declares them manually. No crates. |
| Windows and text | RichEdit 5 (`Msftedit.dll`, class `RICHEDIT50W`) |
| DPI | Per-Monitor v2 |
| Check status | Compile only (`rustc --emit=metadata`). The author checked the Windows build only in part. The author did not do a full check of the operation (section 13). |

## 2. Principles and hard limits

The author checked each decision below against these rules. When two rules give different results, the rule that is higher in the table applies.

| Principle | How the program does it | Why | Not used |
| --- | --- | --- | --- |
| No external dependencies | The code declares the functions of `user32`, `gdi32`, `shell32`, `ole32`, and other DLLs manually in `extern "system"` blocks. It calls COM (TOM) through vtable slot numbers (`c0` to `c3`, `cf`, `cif`). | The exe is small. There is no supply chain. The build is fast. A reader can read all the code. | The `windows` and `windows-sys` crates, `build.rs`, an external manifest, resources. |
| No other files | The program turns on DPI awareness at run time (`SetProcessDpiAwarenessContext(-4)`). Visual styles come from an activation context. The context uses a temporary manifest that the program deletes immediately. | No other file stays next to the exe. | A `.manifest` file next to the program. Files that the program does not delete in `%TEMP%`. |
| The `.md` file is the only source of the data | RichEdit holds the Markdown text. The styling is only a display on top of the text. | All editors, and Obsidian, can read the notes. There is no hidden format. | A database, JSON wrappers, RTF as a storage format. |
| Styles through TOM, not `EM_SETCHARFORMAT` | `ITextRange::SetFont` applies prepared `ITextFont` templates (`TPL[32]`). | `EM_SETCHARFORMAT` changes only the selection. Each selection that the program made moved the scroll position and broke the mouse selection. | A program selection to apply a style. |
| Flat procedural code | The code uses free functions and static atomics (`AtomicBool`, `Mutex<Vec<..>>`). It does not use types with methods. | The code is easier to move to WinAPI. A reader can read it from top to bottom. It has less code. | Type hierarchies, traits, and abstractions that have no use. |
| Smallest complete change | Each edit is a minimum patch. The author rejected lines and redraws that were not necessary. | The risk of errors is smaller. It is easy to read and check a patch. | Refactoring at the same time as other changes. Duplicated code. |
| A comment gives the rationale | Each important decision has its rationale in the code. Frequently the comment shows the error that the author found. | After one month, the rationale for a workaround is clear. | Comments that give the same information as the code. |
| No sample data in the code | The program starts empty. The code has no sample text. | The author wants this. | A demo note at the first start. |
| Release in small steps with a syntax check | After each patch, the author runs `rustc --edition 2024 --emit=metadata`. Then the author releases the file. | This is the only check in the development environment (Linux). | Code that has no check. |

**Important results**

- The compiler does not find an error in a declaration, in a signature, or in a structure offset. Thus the comments mark the offsets, and the author checked them against `richedit.h`, `winuser.h`, and `tom.h`. Example: `NMTVCUSTOMDRAW` on x64 has the stage at +24, `hdc` at +32, `rc` at +40, and `itemState` at +64.
- A panic in a window handler (`extern "system"`) stops the process. The release profile sets `panic = "abort"`. At this time, the program has no protective catch (section 13).
- The program sets the style templates in one TOM range. This range is active only during one restyle pass (`RNG`). A call to the range when no pass is active is a call through a null pointer. This error occurred and the author corrected it.

## 3. Architecture

The program has one process and one UI thread. The text of the note is in one location only: RichEdit. The program calculates all other data from this text. This data is the styles, the folded sections, the images, and the table borders.

**Two drawing layers.** The first layer is RichEdit. The program sets the styles through TOM (`restyle`). The second layer is the overlay `decorate`. It draws with GDI on top of the finished RichEdit frame. It draws the items that RichEdit cannot draw. These items are tables, the quote bar, check boxes, the `---` line, images, the fill of code blocks and callouts, and the copy button. RichEdit keeps the fill and the borders of a paragraph in PARAFORMAT2, but it does not draw them.

**Decision: the line with the caret shows the markup.** The program does not remove the markers (`#`, `**`, `[ ]`) from the text. It sets them to zero size and to an invisible color (`T_HIDE`). Thus the text in the file is always the same as the text in the editor buffer. The character indexes in the file and in the buffer are the same, Thus a mapping table is not necessary. And the standard Undo command (Ctrl+Z) operates correctly. The result is that invisible text is part of the selection and of the copy. Thus the program has special code for the caret and for the copy (`copy_md`).

**Data flow for an edit**

1. The user changes the text or the selection. RichEdit sends `EN_CHANGE` or `EN_SELCHANGE`.
2. `update()` finds if a pass is necessary. A pass is necessary when the text changed, when the selected lines changed, or when the table cell changed. While the left mouse button is down, the pass waits (30 ms timer).
3. `restyle(false)` compares the text with the snapshot `PREV`. It finds the dirty paragraphs (`dirty`). It restyles only these paragraphs, between `Freeze` and `Unfreeze`.
4. RichEdit draws the frame. Right after its `WM_PAINT`, the subclass calls `decorate` for the redrawn rectangle only.
5. An edit starts the autosave timer (1 s after the last change). `save_file` does an atomic write of the file.

**Sections of the file** (approximate line ranges of `main.rs`)

| Lines | Section | Content |
| --- | --- | --- |
| 1-160 | Declarations | FFI, message constants, themes, style templates `T_*`, global state |
| 160-350 | Core | TOM wrappers, font templates, text read and write, single instance, external changes, atomic write |
| 350-510 | Line parsing | `inline`, links, automatic addresses, underline, formulas, table cells, callouts, list markers |
| 510-600 | Block structure | lines, code fences, fence pairs, restyle units, `dirty` |
| 600-850 | Restyling | `restyle`, caret synchronization, `update` |
| 850-1130 | Tables | column layout, word wrap, row drawing, check mark, markers |
| 1130-1260 | Folding and overlay | `FOLD`, `fold_range`, `decorate` |
| 1255-1560 | Clipboard | copy as Markdown or HTML, paste, HTML to Markdown conversion |
| 1560-2160 | Operations in the text | check boxes, mouse in tables, Enter in lists, table edit, context menu, images, links, tooltips |
| 2160-2330 | Toolbar | buttons of a custom class, name field, layout, theme |
| 2330-2530 | Tree and files | `SysTreeView32`, lazy loading, open, create, delete, rename |
| 2530-2690 | Move and copy | `transfer`, attachments, drag and drop, right-button menu |
| 2690-2930 | Commands, help, mini mode | icon window, snap to the screen edges |
| 2930-3212 | Search, window, entry point | `command`, `find_jump`, `wnd_proc`, `main` |

**Limits of this architecture**

- Styling is a pass in the UI thread. On very large files, a full pass stops the window for a long time (section 11).
- The program copies all the text to `PREV` to compare it with the new text. This uses more memory, but it finds the changed fragment quickly.
- The program works only with the RichEdit 5 class. The author checked the TOM operation and the redraw operation on one computer only.
## 4. Editor: RichEdit, TOM, restyle, overlay decorate

This is the core of the program. The author made the most iterations on it. The primary goal is that the user does not see the work of the program. There is no flicker, no scroll jump, and no redraw of items that did not change.

### 4.1 Styles through TOM

- **What.** The program makes a prepared `ITextFont` template for each type of style (`T_BASE`, `T_H`, `T_BOLD`, `T_CODE`, `T_HIDE`, and others, up to 32). `fmt(s, e, k)` applies a template to a range.
- **Why.** `EM_SETCHARFORMAT` changes only the selection. Each selection that the program made moved the scroll position and broke the mouse selection. A TOM range does not change the selection.
- **Not used.** A selection that the program makes to apply a style. A new font for each call.
- **Limit.** The range `RNG` is active only during one `restyle` pass. The program must call `fmt` only during the pass.

### 4.2 The markup is visible only on the line with the caret

- **What.** A paragraph that is in the selection shows the Markdown source. All other paragraphs hide the marker characters (`T_HIDE`). The mode "show markup" (`READ`) shows the markup in all paragraphs.
- **Why.** This is the same as in Obsidian. The user reads clean text and edits the source where the caret is.
- **Not used.** A second copy of the text that the user can see. A map between the indexes of the two copies.
- **Limit.** Invisible characters are part of the selection and of the copy. `copy_md` and special caret code correct this problem.

### 4.3 Incremental pass `restyle(full)`

The pass has these steps:

1. The program gets the text and the selection. It compares the text with the snapshot `PREV` (the prefix and the suffix that are the same in the two texts).
2. `dirty()` returns only the restyle units. These are the changed fragment and the paragraphs of the selection before the change and after the change. A click that does not change the text does not parse the full document.
3. The program calculates a fingerprint for each unit (a hash of the text and the flag "markup shown"). If the fingerprint is the same as in `UNITK`, the program does not touch the paragraph.
4. The program restyles the unit. First it sets the unit to `T_BASE`. Then it applies, in this sequence: heading, quote, callout, task, inline pairs (`` ` ``, `*`, `**`, `***`, `~~`, `==`), links, addresses, underline, formulas, and list indent.
5. After the restyle, the program hides the folded sections again.
6. All work is between `Freeze` and `Unfreeze`. Before `Unfreeze`, the program sets the scroll position back. After `Unfreeze`, it sets the caret again to remove the "ghost" caret.
7. The program cancels the redraw of the table rows and `---` lines that the user can see and that did not change or move (`ValidateRect`). Thus RichEdit does not redraw them when the user clicks near them.

- **Why.** RichEdit counts the "same" format as an edit also. At `Unfreeze`, it redraws all lines from the first to the last changed line. The fingerprint prevents this redraw. A full pass on 40 000 paragraphs is slow (seconds). A pass on the selected units is fast (milliseconds). This causes the table jitter (section 14).
- **Not used.** A full invalidation of the window (it flickers). `WS_EX_COMPOSITED` (the result was bad). A margin of 2 px for the redraw (the result was bad). A measurement of the position of the document end (it makes RichEdit calculate the layout of the full file).
- **Limits.** The pass is full (`full == true`) when the user opens a file or changes the theme, the font size, the window width, or the markup mode. On very large files, the user can see this (section 11).

### 4.4 Overlay `decorate`

- **What.** The subclass of the RichEdit window draws on top of the finished frame, after the standard `WM_PAINT`. It draws table rows, the quote bar, the fill of code blocks and callouts, check boxes, the `---` line, and list markers. It also draws images, the copy button of a code block, and the selection frames of cells.
- **Why on top.** RichEdit keeps the fill and the borders of a paragraph, but it does not draw them (see the PARAFORMAT2 documentation).
- **How it does not flicker.** The program draws into a buffer that has the size of the updated rectangle (`SetViewportOrgEx` and a clip region that has an offset). Then it copies the buffer to the screen with one `BitBlt`. It draws only the lines that the user can see. Lines that have the caret show the source text, and the overlay does not draw them.
- **Not used.** A full redraw of the window in `InvalidateRect`. The program invalidates small rectangles only.
- **Limit.** The overlay operates only when RichEdit redraws the correct rectangle. The author checked the operation on one computer only.

### 4.5 Caches

| Cache | What it keeps | When the program clears it |
| --- | --- | --- |
| `PREV` | The text, the selection, and the fence pairs of the last pass | Each pass writes it again |
| `UNITK` | The fingerprint of a paragraph | At a text edit or at a full pass |
| `ROWH` | The height of a styled table row | At a text edit or at a full pass |
| `TFIT` | The column layout of the last 24 tables | Each entry has one key: the hash of the table and the width |
| `IMGS` | The images that the program loaded | When the program reads the tree again, and at the size limits |

## 5. Markdown elements: what the program styles and how

**General rule.** The program parses one line (one paragraph) at a time. It uses manual scanners on UTF-16 characters. It has no full Markdown parser. This gives a fast operation for each character, the same operation each time, and no dependencies. Only code blocks (fences ```` ``` ````) have a state between lines. The program keeps this state as start and end pairs. In a code block, the program does not style or draw the markup.

| Element | How it works | Why | Limits |
| --- | --- | --- | --- |
| Headings `#` to `######` | The font scale is 1.8, 1.5, 1.3, 1.15, 1.05, and 1.0 times the base size. The program hides `#` and the space when the caret is not in the line. A heading has a fold icon (section 7). | The hierarchy is clear without the hash signs. | A heading must have a space after `#`. The maximum is 6 levels. |
| Bold, italic, bold italic | `**`, `*`, and `***`. A marker has only the necessary number of characters. The program uses `***` as one marker. | The result is the same each time and the rules are clear. | The program does not follow all the rules of CommonMark for nested markup. |
| Strikethrough `~~`, highlight `==`, underline `<u>` | The same pair scanners. The program hides `<u>` and `</u>` when the caret is not in the line. | These are extensions as in Obsidian. | Underline is an HTML tag, not Markdown. |
| Inline code | Backticks of length 1 to 3. The font is Consolas. The program adds a background. | The user can see the difference between code and text. | The program does not parse other markup in code. |
| Code blocks ```` ``` ```` | The program gives a fill and a monospace font. The user can see the language after the opening fence. The program hides the fences when the caret is not in the line. A copy button shows a "done" mark (timer 1200 ms). The fence can follow spaces (a block in a list item from a chat). | Copy from code blocks is a frequent task with AI chats. | A fence without a pair after an edit is an "orphan". The program shows it as one marker. It does not style all the text below it. |
| Quotes `> ` | The program hides the marker. The text is italic in a muted color. `decorate` draws a bar on the left. | This is the same as in Obsidian. | Nested quotes look the same as quotes of one level. |
| Callouts `> [!note]` | Four types: `note` and `info`, `tip` and `success` and `check` and `done`, `warning` and `caution` and `attention`, `danger` and `error` and `failure` and `bug`. Each type has a color. The title is bold in the color of the type. Without a title, the type word stays. | This is a copy of the callouts of Obsidian. | The user cannot fold callouts (`[!note]-`). |
| Tasks `- [ ]` and `- [x]` | The program hides the marker `- `. It paints `[ ]` in the background color. `decorate` draws a square with a check mark. A click on the square changes the status. A completed task has a muted color and a strikethrough. | The user marks tasks with a click and does not edit the text. The drawing of the check mark is a copy of the reference file `0.rs`, with no change. The author wants this. | A click on a check box that is far from the caret must not scroll the text to the caret. The program does this correctly. |
| Lists | `decorate` draws the markers (a different shape for each nesting level). The program calculates the hanging indent from the measured width of the marker `- ` or `1. `. The distance between items is 3 pt. Enter continues the list, clears the check mark of a task, and increases the number. Enter on an empty item ends the list. | The indent does not use a tab or manual spaces. A long item goes to the next line correctly. | A list item has no Tab control of the level. |
| Horizontal line | A line of 3 or more equal characters `-`, `*`, or `_`. The text size is 1 pt. `decorate` draws the line. The first character of the line sets the height. | RichEdit cannot draw a line for a paragraph. | A line of `***` is a line, not italic. |
| Links | `[text](address)` and `[[wiki]]`. The text is blue and underlined, and the program hides the marker characters. Bare `http://`, `https://`, and `www.` addresses have this style also. Ctrl+click opens the link in a browser. A tooltip shows the address. Ctrl+K adds a link. | The operation is the same as in a browser. A left click does not open the link. Thus a click does not stop the edit. | The program only styles wiki links. A jump to a note by name is not available. |
| Formulas | `\(...\)` and `\[...\]`. The program uses a font for formulas. `_{}` and `^{}` (or one character) give subscripts and superscripts through TOM. The program hides `\text`, `\mathrm`, and the brackets. | Short formulas do not use a heavy TeX engine. | This is not TeX. The program does not draw fractions, roots, or matrices. |
| Images | Section 9 | | |
| Tables | Section 6 | | |

## 6. Tables

RichEdit does not know tables. Thus the program draws the table on top of standard text lines (`| a | b |`). The requirement is that the file stays plain Markdown and that the window shows a clear grid.

| Aspect | How it works | Why | Not used and limits |
| --- | --- | --- | --- |
| Recognition | A line that has `|` at the edges has cells (`cells`). The separator line has only `-` and `:`. A group is a series of lines, one after the other (`table_group`). | All lines of a group have the same columns. | The columns are the same for the full group. |
| Layout | The column width comes from the measured text (GDI). When the space is not sufficient, wide columns become smaller in proportion (`fit`). The text wraps at the word boundaries (`wrap`). The program keeps the result in a cache with a hash key (`TFIT`, 24 entries). | The table does not go out of the screen. There is no horizontal scroll. | The layout changes when the window width changes. A size change starts a full restyle after a pause of 100 ms. |
| Row height | RichEdit sets the table line to 1 pt text. The first character of the line has a large size (`fsize`) and sets the height. The margins are `TV_PAD`. | The paragraph mark does not count in the line height. Thus a text character gives the height. | The program must not set a table line to `T_BASE` when it is not necessary, because the height then changes without control. Thus the program does not apply the same height again (`ROWH`). |
| Drawing | `row_draw` in `decorate` draws the borders, the bold header, and the style of the text in the cells (bold, italic, code, links) through `runs` and `cell_lines`. | The table looks the same as a table, but RichEdit has no native table. | There are no images or blocks in cells. |
| Cell edit | While the caret is in the cell, the program draws the cell with the source text and a custom blinking caret (`CARET`, `BLINK`). It hides the native caret (`HideCaret`). | The native caret is in the hidden 1 pt text. | The caret cannot go to the left of the first `\|` or to the right of the last `\|`. |
| Mouse | `cell_hit` finds the cell from the position of the mouse and sets the caret at the correct character of the line. A drag selects a rectangular block of cells (`sel_block`, `drag_sel`). A click on a link in a cell works. | The table feels the same as tables in other programs. | In the first column, the user must not see a selection that is in the third column. Thus the program draws a custom selection and does not use the RichEdit selection. |
| Keys | Enter in a cell goes to the next row in the same column. In the last row, it makes a new row. Shift+Enter makes a line break in the cell (`<br>`). Backspace and Del at this break call `del_br`. | This is the operation of the table editors that the user knows. | Tab does not move between cells. |
| Structure | The "Table" button makes a header with two empty cells, a separator, and one row. The right button gives the commands to add and delete rows and columns (`table_edit`). | The user does not type the pipe characters manually. | The program sets the dimensions automatically. The user cannot drag the columns. |

**The primary problem: table jitter.** After each format change, RichEdit redraws, at `Unfreeze`, the region from the first changed line to the last changed line. A click above or below a table changes the format of two lines (the position before and the position after). Then RichEdit redraws all that is between them, with the table. The author corrected this problem in these steps:

1. The program does not touch RichEdit when the paragraph has the same format (`UNITK`, `ROWH`).
2. The program redraws only the lines of the selection before and after the change, and not all that is between them (different intervals, not an envelope).
3. The program cancels the redraw that is not necessary. It uses `ValidateRect` for the table rows and `---` lines that the user can see and that did not change or move.
4. The program draws a custom selection of cells on top of RichEdit. It does not use the RichEdit selection.

**Tried and rejected.** `WS_EX_COMPOSITED` (the result was bad). `WM_PRINTCLIENT` (the author did not want it). A redraw with a margin of 2 px (the result was bad). A measurement of the document end for a check (slow on large files). If the jitter comes back during a scroll (the window shows new lines), this is a remaining effect that the author knows. The program has no cache for the text that is off the screen.
## 7. Folding of headings

The user folds a section with a click on the icon at the left of the heading. The program does not delete the text of the section. It hides the text with the same attribute (`T_HIDE`) that it uses for the marker characters. This includes the paragraph mark. Without the paragraph mark, the lines become one line when the user unfolds the section.

| Question | Solution |
| --- | --- |
| What the program keeps | `FOLD` is a list of the offsets of the headings of the folded sections. The program calculates the range when it uses it (`fold_range`). The range goes from the heading to the nearest heading of the same level or of a higher level. |
| Edits in the section and above it | The offsets move by the change of the text length. This applies to all items that are to the right of the edit. |
| A folded section changes or is no longer in effect | The previous range goes to `stale`. Its paragraphs are part of the restyle, and the program sets their format again. The user can see the text again. |
| The user removes `#` from a folded heading | The program deletes the entry from `FOLD`. The section unfolds. The text stays. |
| The user removes `#` from a heading that is below a folded section of the same level | The section has no border after this change. It then includes the text of the next section and hides it. The user cannot see this text again. Thus the program unfolds this section. |
| After a restyle | The program hides the folded sections again. A restyle sets the paragraph format again, and the previous mask is not in effect. |
| The user opens a different note | The program clears `FOLD`. It does not write the folded state to the disk. |

- **Why.** The hidden text stays in the buffer. Thus search, save, and undo operate with no special case. The file does not change.
- **Not used.** A text that the program removes by error when the user edits a heading. The author found the bug "the text disappears and the user cannot get it back". The author corrected it two times: first for a small file, then for large files that have many sections.
- **Limits.** The program does not keep the folded state between notes and between sessions. One command cannot fold all sections. The author did not check the last correction for large files.

## 8. Tree, file operations, move

The tree is a standard `SysTreeView32`. The goal is to give only the functions that notes use. The tree does not copy Windows Explorer. It operates as the Windows user knows.

### 8.1 Display and lazy loading

- **How.** The tree shows folders and `.md` and `.txt` files. It hides the names that start with a dot and the attachment folder. Folders come first, sorted by name (case-insensitive), then files. The tree does not show the file extension. The icons come from the system image list (`ICONS`).
- **Lazy loading.** The program reads the content of a folder only when the user expands it (`TVN_ITEMEXPANDING`). It marks the node as "loaded" in `NODES` to prevent a second load. The index in `NODES` is in the `lParam` of the node. The tree does not keep the path.
- **Why.** The start time is the same for a small note root and for a large note root. The program uses memory only for the folders that the user expanded.
- **Limits.** The tree does not update when other programs change files, because there is no folder watch. After the operations of the program, it reads again only the changed folder.

### 8.2 Operations with notes

| Operation | How it works | Why and not used |
| --- | --- | --- |
| New note (Ctrl+N) | The program makes the note in the selected folder. For a selected file, it uses the folder of the file. The name is `Новая заметка` ("New note"), then `Новая заметка 2`, `Новая заметка 3`, and the next numbers (`uniq`). The template is a heading and a quote `Создано: date time` ("Created"). | The program does not overwrite a file that is there. |
| Note for the day | The name is `YYYY-MM-DD.md`. If the file is there, the program only opens it. The template is the day of the week and the sections `Задачи` ("Tasks"), `Заметки` ("Notes"), and `Журнал дня` ("Day log"). | One name for each day. There are no duplicates. |
| New folder | `new_folder` | |
| Rename | F2 in the tree, or the name field above the text. Enter, or a move of the focus to a different item, applies the new name. Esc cancels it. `clean_name` removes the characters that a Windows file name cannot have. | A field is faster than a dialog box. |
| Delete (Del) | The program shows a dialog box before it deletes. Then it moves the note to the Recycle Bin (`SHFileOperationW` with `FOF_ALLOWUNDO`). It also moves the attachments that only this note uses. It deletes an empty attachment folder. If the user deletes the open file, the editor becomes empty. | No permanent delete. No orphan images stay (the author found this bug). |
| Search (Ctrl+F) | The program looks in the names and in the text of all notes, case-insensitive. The maximum is 500 results. The search starts 250 ms after the last letter. The results are in the same tree, with the paths from the root. When the user opens a note, the program jumps to the first result. | There is no index on the disk. The program goes through the files and reads each file in full. It reads large files also (item 4 of the review, not done). |
| New root | The button "Select folder". The program saves the note and starts again with the folder as an argument. | The program sets the root one time for each process (`OnceLock`). Thus there is one instance for each root. |

### 8.3 Move and copy (`transfer`)

- **Methods.** The user can drag a file to a folder with the left button to move it. A drag with the right button gives the menu "move or copy", as in Explorer. The user can also use Ctrl+X, Ctrl+C, and Ctrl+V, or the menu items "Cut", "Copy", and "Paste", in a folder or in the root.
- **Same name.** On a move, the program shows a dialog box with "Replace?". On a copy, it shows "Create a copy?" and gives a name with a counter: `name 2`, `name 3` (`uniq`).
- **Sequence.** The program does these steps:

1. It saves the text that the user did not save. The disk must have the version that is in the editor.
2. It copies the attachments to the folder `вложенные файлы` of the target folder. It makes this folder if the folder is not there.
3. If a file with the same name is there, the program gives the attachment a new name with a counter.
4. It rewrites the links in the text.
5. On a move, it deletes the attachments in the source folder. It keeps the attachments that a different note uses (`att_shared`).
6. It writes the note file with an atomic write.

- **Why.** The images stay and the links stay correct when the user moves notes to different folders.
- **Not used.** A hidden "cut" that has no replace in the buffer. The buffer of the tree (`CLIPF`) is different from the Windows clipboard. The program does not touch the Windows clipboard.
- **Limits.** The program moves only note files. It cannot move folders and their subfolders. It identifies a link by the file name, without the path (section 9).

### 8.4 Highlight of the open note without focus

- **Goal.** When the focus is in the editor, the tree shows with a weak bar which note is open.
- **How.** The style of the tree does not have `TVS_SHOWSELALWAYS`. Thus the native Explorer theme does not draw its bright selection when the tree has no focus. In `NM_CUSTOMDRAW`, the program fills the full row of the item of the open note (`TVM_GETNEXTITEM` and `TVGN_CARET`). The fill is the background color with a 15% mix. The mix is lighter in the night theme and darker in the day theme. The program also sets the background of the label (`clrTextBk`).
- **What did not operate.** The Explorer theme ignores the removal of the "selected" flag in `itemState` and draws a light bar. A fill before the draw of all items did not show on the screen. Only one solution operates: no native selection, and a fill at the stage of the draw of the item. The author checked this.

## 9. Attachments and images

The goal is the same operation as in Obsidian, but with a small number of rules. Thus the images stay when notes move.

### 9.1 Where the files are

- **Rule.** The attachments of a note are in the folder `вложенные файлы` (constant `ATT`) next to the note. The program finds the file for a link only by the file name (`img_find`). It removes the path from the link and looks for `вложенные файлы/<name>`.
- **Why.** The mechanism gives one result. It does not search all the storage and it has no index. It agrees with the Obsidian setting "in subfolder under current folder".
- **Not used.** A global search for the file in the root. Relative paths such as `../x/img.png`.
- **Limits.** The program does not find an image from a different folder if the local attachment folder does not have it. It does not load images from `http` addresses.

### 9.2 How attachments come into a note

| Method | Result |
| --- | --- |
| Paste of an image from the clipboard (Ctrl+V) | A file `Pasted image YYYYMMDDHHMMSS.png` in the attachment folder, and the line `![[name]]`. The format is PNG, or a conversion from DIB. |
| Files that the user copied in Explorer or dropped on the window | A copy in the attachment folder. If the name is in use, the new name is `name 1.ext`, `name 2.ext` (`attach`). The text gets `![[name.ext]]`. Without this, RichEdit pastes the image as an OLE object. |
| Paste of a link or HTML | The program converts it to Markdown (`html_to_md`). A different parser (`chat_unwrap`) converts the chats of AI. See section 12. |

### 9.3 Drawing and control

- **Syntax.** A full line `![[name.png|300]]` or `![alt|300](path/name.png)`. The number is the width (or `widthxheight`) in CSS pixels, as in Obsidian. The program scales the pixels for the DPI. The extensions are png, jpg, jpeg, gif, bmp, webp, avif, heic, heif, tif, tiff, ico, jxr, and wdp.
- **Decode.** The program uses WIC (through COM calls by slots). It scales with the Fant filter to a 32-bit premultiplied bitmap. The maximum width is the window width.
- **How it looks in the text.** `decorate` draws the image in the area below the line of the link. The paragraph has a bottom margin (`para`) that is equal to the height of the image. The user can see the link text only when the caret is in the line. Without the caret, the line is 1 pt.
- **Size.** The user can drag the bottom right corner of the image (30 px, `img_corner`). The program writes the width back to the text (`img_resize`).
- **Right-button menu.** Open in a viewer, show in Explorer, and delete. A delete moves the file to the Recycle Bin and removes the line of the link.
- **Cache and memory.** The cache holds up to 48 images and up to 64 MB of pixels. If the cache is more than the limit, the program clears the full cache. For the same file with a different window width, the program deletes the previous bitmap. This prevents many megabytes of bitmaps in memory.
- **Limits.** The program draws HEIC and AVIF only if the system has a WIC codec. The program cannot draw SVG. An image is always the only item on a line. The program does not put an image in a paragraph.

### 9.4 Links to attachments at a move and a rename

- **What the program does.** At a move or copy of a note, `att_refs` finds the names of the attachments. It does not examine the text for links. It examines the attachment folder and checks if the text has each file name. This method is easy to make correct. A parse of all the types of link syntax is not.
- **Name boundaries.** The program counts a name as a link in this condition. Before the name, there is a vertical bar, one of `/ \ [ ( < " ' =`, or the start of the line. After the name, there is one of `] ) | > " ' #`, a space, or the end of the line. Thus the name `a.png` is not a link in `data.png` or in `a.png.txt`.
- **Spaces and `%20`.** The program searches each name in two types: as it is, and with `%20` for each space. Markdown links in other programs use the second type. The replacement is one pass (`retarget`). Thus the program does not search the new name again.
- **Attachments that two notes use.** If a different note in the same folder has a link to the file, the program copies the file on a move (`att_shared`). It does not delete the file from the source folder.
- **Rename of a file.** The program rewrites the links to this file in all notes (`relink`). These are `[[name]]`, `![[name.png|300]]`, and `[t](path)`, as in Obsidian. The rename of a folder does not update the paths in links.
- **Why this part is large.** In Obsidian and in Windows, no person thinks about spaces and `%20`. But different editors can write the notes, and the same image can occur in two records. Without this code, one of the two links is not correct after a move.
- **Limits.** The program does not find a link that has a syntax that is not standard (a name without the characters from the list above). Thus it does not rewrite this link at a move. The author checked the boundary rules with small automatic tests on the computer of the author. The author did not check them with a large set of notes that the author uses each day.

## 10. Reliability: save, single instance, external changes

The program must keep a note safe in three conditions. The power supply stops. The user starts the program two times. A different program edits the file.

### 10.1 Atomic write (`write_atomic`)

- **How.** The program writes the data to `<file>.tmp` next to the file. Then it does `sync_all` and `rename` to the name of the source file (on Windows: `MoveFileExW` with replace). If an error occurs, it deletes the temporary file. The tree does not show `.tmp` files (only `.md` and `.txt`).
- **Why.** `fs::write` first sets the file size to zero. An error in the middle then gives an empty or broken file. With the temporary file, the previous version stays complete until the rename.
- **Where.** `save_file` and `transfer` (also the edit of links on a move).
- **Limits.** The rename does not make sure of safety on all file systems. The author did not check network disks and cloud folders. After a hard stop of the computer, a temporary file can stay next to the note.

### 10.2 Autosave

- **When the program writes the file.** It writes 1 s after the last change (timer 5). It also writes at Ctrl+S, when the user opens a different note, before a move or copy, and at exit.
- **No note is open and the user typed text.** The program makes `Новая заметка.md` in the root. Thus the text stays.
- **A write error.** The program shows a window. It does not clear the flag "changed". The program does not count the text as saved.
- **Read.** The program reads the file as UTF-8 and replaces the bytes that are not correct. It removes the BOM at the start.
- **What the program does not save.** The BOM and the type of the line break. The program writes only `\n` to the file (item 8 of the review, not done).

### 10.3 One instance for each root

- **How.** At the start, the program finds the windows of class `JotMainWindow`. It sends a message to each window (`WM_USER+1`, timeout 500 ms, `SMTO_ABORTIFHUNG`). Each window gives the hash of its root (FNV-1a, case-insensitive).
- **If the hash is the same.** The program sends the file from the arguments through `WM_COPYDATA`. The second process ends. The first window opens the file, selects it in the tree, and comes to the front.
- **Why.** A double click on `.md` in Explorer must not make many windows for one folder. Two windows can damage the file of each other. Different roots have different windows.
- **Not used.** Named mutexes and lock files. A window that hangs does not block a new start (timeout).
- **Not checked.** The author did not check manually how the program sends a file to a different process on Windows (compile only).

### 10.4 External changes of the file (`disk_check`)

- **How.** When the user returns to the window (`WM_ACTIVATEAPP`), the program compares two times. The first is the modification time of the file. The second is the time that the program saw at the last read or write (`MTIME`).
- **The user saved all edits.** The program reads the file again without a message. It keeps the caret position and the scroll position.
- **The user did not save some edits.** The program shows a dialog box with "Load the version from the disk? The edits that you did not save will be removed." The button "No" keeps the text of the program. The program writes this text to the file at the next save.
- **Why.** Without this, the editor overwrites, without a message, the changes that Obsidian, a synchronization tool, or a different editor made.
- **Not used.** A background watch of the folder (a thread that is different from the UI thread, polling). A check at the activation of the window is necessary and sufficient.
- **Limits.** The time can have a lower resolution than the clock of the file system. The program does not see a fast change that does not change the time. The author did not check this mechanism on Windows.

### 10.5 Delete and undo

- The program always deletes to the Recycle Bin, after a dialog box.
- A copy does not overwrite a file that is there without an answer from the user. A move shows "Replace?".
- Ctrl+Z is the standard undo stack of RichEdit. The program clears this stack when the user opens a different note. Thus undo does not go into the previous note. Only styling does not go into this stack (`TOM_SUSPEND` during the pass).
## 11. Performance and memory

The goal is a fast start and fast operation on notes of usual size. The weak point is very large files (see 11.3).

### 11.1 What the author did

| Decision | Why | Cause |
| --- | --- | --- |
| The tree reads a folder only when the user expands it | The start time is the same for a small storage and a large storage | The storage can have many files |
| Incremental styling with paragraph fingerprints | A click and an input change only the necessary paragraphs | A full pass on a large file is slow (seconds) |
| A click without a text edit does not parse the full document again. `dirty` selects only the lines of the selection. The program does not calculate the list of fences again. | The author removed one parse and the work to make a table of 40 thousand items at each click | The same text gives the same parse |
| The check "did not change" uses only the table rows that the user can see | The program does not calculate the layout of the full document at each click | A measurement of the position of a far character makes RichEdit calculate the layout up to that character |
| The overlay buffer has the size of the updated rectangle | There is less memory use and no full-screen bitmap for each frame | This gives less flicker |
| The image cache holds up to 48 images and up to 64 MB of pixels | The program does not keep many megabytes of bitmaps with no use | A large image can use many megabytes for each frame |
| Release profile: `opt-level = "s"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"` | The exe is small and the start is fast | |
| Large actions in one pass between `Freeze` and `Unfreeze` | The user sees one frame. The user does not see many frames between the first and the last | Without this, RichEdit redraws after each format change |

### 11.2 Measurements and observations of the author

The author used the task manager. The author did not use a profiler.

- At start with no file, the program uses approximately 1 MB. After the change that added the single instance and the atomic write, it uses approximately 2 MB. The cause is not known. The author does not know which column of the task manager and which build the author measured.
- A file of 1.5 MB (before the performance edits) used approximately 16 MB of memory. At open, one core was at 25% for a long time, and the window did not operate.
- A file of 42 thousand lines: open, move, and copy to the clipboard are slow. Notepad++ operates on this size immediately.

### 11.3 Why large files are slow and what to do

- **Cause: the engine.** RichEdit keeps the styles as a chain of "runs" that have attributes for each paragraph. It calculates the layout of the text in the UI thread. A copy makes the full RTF from all the runs. Notepad++ uses the Scintilla engine. This engine has a flat buffer and styles for each line. The cause is not the memory layout of the code of the author. RichEdit is not a code editor.
- **Tried.** A fast path at open (variant A, `FRESH`). One call sets the template for the full document. The program does not style the paragraphs that have no markup. The author compared the two variants on 42 thousand lines. The variant without this path (variant B) was faster by a small quantity. The author kept B (build 25.11.2026-10).
- **Not fully corrected.** Open and copy of large files are slow.
- **Possible changes (not made).** The first change is styling in parts after the open (item 6 of the review). The second change is a size threshold. Above the threshold, the program does not style the full file. The third change is a replacement of RichEdit with a custom render of the part of the buffer that the user can see. The third change is large, and it breaks the principle "minimum code".
- **Remaining load.** Each event copies all the text from RichEdit (`get_editor_text`). This is linear in the file size. The program compares with `PREV` also in linear time. This load is milliseconds, not seconds. But this is the next point for optimization (see section 13.3).

## 12. Interface, clipboard, themes, build

### 12.1 Window and panels

| Element | How it works | Why |
| --- | --- | --- |
| Toolbar | The custom class `JotBar` draws to memory and copies to the screen. It uses the glyphs of the Windows icon font (codes `0xE7xx`). It has a hover condition and a press condition. Each button has a tooltip. | No resources and no pictures in the exe. No flicker when the user changes the size (`CS_HREDRAW` and `CS_VREDRAW`). |
| Buttons | Tree, note folder, new, for the day, delete. Show markup, larger, smaller. Bold, italic, underline, strikethrough, code, highlight, link, tasks, table. Theme, help, on top of windows, mini mode, search. | Only the functions that the user uses each day. |
| Tree | The user sets the width with a drag of the divider (5 px wide). The default is 240 px at 96 dpi. Ctrl+. hides the tree. | The user can show only the note. |
| Name field above the text | It shows when a note is open. Enter, or a move of the focus, renames the file. | This is faster than F2 and a dialog box. |
| Search (Ctrl+F) | A bar above the editor. The tree becomes a list of the files that the program found. In an open note, the program jumps to the result (`find_jump`). The search is case-insensitive, also for Cyrillic. | One interface for search in names and in text. |
| Help | A different window `JotHelp` that has a RichEdit in it. The program makes the text as RTF at run time, in the colors of the theme that is in use. | The help has the style of the program. There are no files. |
| Context menu | In a table: rows and columns. Not in a table: cut, copy, paste, undo, select all, open link. For an image: a custom menu. | The commands are correct for the context. |

### 12.2 Mini mode and "always on top"

- **What.** The close button of the window does not stop the program. It hides the program in a small icon (56 px) at the edge of the screen. A click opens the window. The right button gives a menu. A drag moves the icon. At the edge of the monitor, the icon is 50% hidden (`snap`, `mini_hidden`). The program saves the note when it goes to the icon.
- **Why.** The user comes back to the notes fast. The program does not start again, and the window stays in the same position.
- **Limits.** The position of the icon and the rectangle of the window are only in the session. The program does not write them to the disk. A different button gives "on top of all windows" (`HWND_TOPMOST`).

### 12.3 Themes, fonts, DPI

- **Themes.** There are two themes (night and day). Each theme has six colors in the array `THEMES`. Ctrl+T changes the theme and starts a full restyle. Each callout type has its colors (`KINDS`). The tree and the fields get the dark theme of the system through `SetWindowTheme("DarkMode_Explorer")`.
- **Fonts.** The font is Segoe UI for the text and Consolas for the code. The base size is 11 pt. The buttons "larger" and "smaller" change it from 8 to 28 pt. The headings are fractions of the base size (section 5).
- **DPI.** Per-Monitor v2 starts at run time. The program scales the dimensions of the toolbar and of the images (`px`). It processes `WM_DPICHANGED` when the window goes to a different monitor.
- **Not used.** A manifest next to the exe. Resource icons. The program draws the icons of the window and of the mini icon with code (`badge`, `set_icons`).
- **Limit.** The exe has no `.ico` in it. Explorer shows the standard icon for the file.

### 12.4 Clipboard

| Action | How it works | Why |
| --- | --- | --- |
| Copy of a selection | `copy_md` puts the Markdown source in the clipboard, with the hidden characters. The line break is `\r\n`. | The clipboard has what the file has. It does not have RTF with invisible characters. |
| Copy of a code block | The button at the right corner of the block copies only the code, without the fences. | This is a frequent task with chats. |
| Paste (`paste`) | The sequence of checks is: files (copy to the attachments), an address with a title from `text/x-moz-url` (Firefox), HTML to Markdown, plain text, and an image (file in the attachments). | The address gets a title without a call to the network. The title comes from the clipboard. |
| HTML to Markdown | `html_to_md` parses events and makes no tree. The program does not convert a text that has no semantic tags, because the indents then collapse. `chat_unwrap` removes the item marker "2." and the empty `####` when the user copies an answer from a chat. | The user can paste answers of AI and web pages in a clean format. |

### 12.5 Build

- **Command.** Use `cargo build --release`. The file `Cargo.toml` has the release profile from section 11. Run `cargo run -- file.md` or give a folder as the argument. With no argument, the root is the folder of the exe.
- **Mode.** `windows_subsystem = "windows"` gives no console. The program shows errors in a `MessageBox` window.
- **Check in the development environment (Linux).** Run `rustc --edition 2024 --emit=metadata -o /tmp/m.rmeta main.rs`. This command only compiles the code. It does not run the program.
- **Build numbers.** The constant `BUILD` has the format `DD.MM.YYYY-N`. The title of the window shows it. Thus the user can see which version is in use.

## 13. Limits, risks, not checked, postponed

### 13.1 Known limits

- **Large files.** At 42 thousand lines, open and copy are slow. The cause is the text engine, RichEdit. It keeps and calculates the layout of the full document. A lazy styling of the part that the user can see removes only a part of the load. Possible changes: a size threshold that turns off the markup, styling in parts, or a replacement of the engine.
- **Tables.** Tab does not move between cells. The program does not align columns (`:---:`).
- **Lists.** Tab and Shift+Tab do not change the level.
- **Wiki links.** The program only styles them. The program does not jump to the note.
- **Folding.** The program does not keep the folded state between runs.
- **Images.** HEIC and AVIF operate only if the Windows system has the codec. The program cannot draw SVG.
- **Folder.** There is no folder watch. The user sees the external edits of the open note with `disk_check` when the user returns to the window. The user updates the tree manually.
- **Screen readers.** The author does not want accessibility in the program (section 1).

### 13.2 Not checked on a Windows computer

The author checked these items only with a compile and with selected tests:

- The send of a file to a second instance (single instance, `WM_COPYDATA`).
- The dialog boxes of `disk_check` when a different program changes the file.
- The protection of the `---` line against jitter (build 25.11.2026-5 and the next builds). The author did not check it at this time.
- The increase of the memory use at start from 1 MB to 2 MB. The cause is not known. The column of the task manager and the build mode of the exe are not known.

### 13.3 Postponed (items of the review)

| No. | What | Why |
| --- | --- | --- |
| 4 | Do not read files larger than 1 MB at a folder search | The program does not read very large files in full |
| 5 | Panic hook and safe lock (`lk()`) | At a panic, the program must not remove the text that the user did not save. A poisoned mutex must not stop the full program |
| 6 | Thresholds for large files, styling in parts | See 13.1 |
| 8 | Save of EOL and BOM, reserved Windows names (`CON`, `NUL`), long paths | The program must not damage the files of other programs. It must not stop with an error on names that are not usual |
| 10 | Tests and maintenance | At this time, the author does the check manually |

### 13.4 Risks

- The overlay `decorate` draws on top of RichEdit. A change of its draw sequence can cause flicker again (see section 14).
- The program is one file of about 3100 lines. The author makes the edits with a script. The script checks that the fragment is in only one location. Without this check, an edit can change a different block.

## 14. Log of decisions and errors

| Topic | What the author tried | Result |
| --- | --- | --- |
| Table jitter | A full redraw. `WS_EX_COMPOSITED` (the result was bad). A test with `WM_PRINTCLIENT` (the author did not want it). A margin of 2 px at the invalidation (the result was bad). | It worked: `ValidateRect` for the rows that did not change, and intervals for each line |
| Jitter of the `---` line | The same method as for tables | The rule lines go to `trows` and `tspan`. The author did not check this at this time. |
| Folding | An error with the removal of `#` in a folded heading (corrected two times) | The program keeps the previous ranges in `stale` |
| Selection in the tree without focus | The selection was too light, then the user could not see it. The fill at the stage PREPAINT did not show. The system theme changed the color. The system ignored `CDIS_SELECTED`. | The author removed `TVS_SHOWSELALWAYS`. At the item stage, the program fills the row, sets `clrTextBk`, and returns `CDRF_NEWFONT`. The author checked this. |
| Large files | Version A: fast path `FRESH` for new lines. Version B: no fast path. | The author compared the two on 42 thousand lines. B was faster by a small quantity. The author kept B (build 25.11.2026-10). |
| Error E0716 | The program dropped a temporary value before the use | The author put it in a variable |
| A patch with `//` in the middle of a line | The replace broke a line that had a comment | Edits with `assert` for a unique fragment |
| Crash on a null pointer | The program used the range `RNG` after the end of the pass | `RNG` is active only in one restyle pass |
| Block of `rm -rf *` | The sandbox stopped the command | Temporary folders with `mktemp -d` |
| Reliability | A write to the same file can stop in the middle | Atomic write: `.tmp`, `sync_all`, rename |
| Second start | Many windows for one folder | Single instance by the hash of the root |
| Delete of a note | The attachments stay | The delete shows a dialog box about the attachments and does not touch the shared ones |

### Lessons

- Look at the changes with data that the author uses each day. A compile does not show flicker.
- Do a test in a different copy of the file. Do not undo from memory.
- Redraw only what changed. Each new margin of pixels made the result bad.
