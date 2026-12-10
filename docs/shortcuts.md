# Keyboard shortcuts

The chords below follow the public manual's list (<https://help.pdf-xchange.com/pdfxe10/keyboard-shortcuts_ed.html>). The code is `ui/commands.ts`; `tests/keymap.test.mjs` checks every row and that no chord is claimed twice.

## Connected

| Command | Shortcut | Notes |
|---|---|---|
| Open | Ctrl+O | |
| Save Annotated Copy | Ctrl+S | Writes a new file; the source is never overwritten |
| Undo / Redo | Ctrl+Z / Ctrl+Y | Ctrl+Shift+Z also redoes. Not intercepted inside text fields |
| Find | Ctrl+F | Also Ctrl+Alt+F (Search pane in the manual) |
| Next / previous result | F3 / Shift+F3 | |
| Zoom in / out | Ctrl+Num+ / Ctrl+Num- | Also Ctrl+= and Ctrl+- on keyboards without a numeric pad |
| Actual size | Ctrl+1 | |
| Fit width | Ctrl+2 | |
| Fit page | Ctrl+0 | Earlier builds used Ctrl+0 for 100%; it now follows the manual |
| First / last page | Home / End | Ignored in text fields |
| Next / previous page | Ctrl+Right / Ctrl+Left | |
| Go to page | Ctrl+Shift+N | Focuses the page box in the lower toolbar |
| Preferences | Ctrl+K | |
| Thumbnails pane | Ctrl+T | Toggles the left pane |
| Comments | Ctrl+M | Opens the right pane at the comments list |
| Properties pane | Ctrl+\` | Toggles the right pane |
| Close | Ctrl+W | Asks before discarding unsaved annotations |
| User-assigned utilities | Ctrl+Alt+1 … 9 | Unchanged; set in Preferences |

## Deliberate differences from the manual

- **Command palette: Ctrl+Shift+P.** The manual gives Ctrl+K to Preferences, so the palette (an Immergreen addition) moved. Earlier builds used Ctrl+K for the palette.
- **Ctrl+B, Ctrl+E, Ctrl+I, Ctrl+J, Ctrl+L, Ctrl+R and Ctrl+Shift+S** are listed by the manual for several commands each (text formatting and panes). They are not bound until the commands exist.

## Not connected yet (feature missing)

Print Ctrl+P, New Ctrl+N, Save As Ctrl+Shift+S, Bookmarks Ctrl+B, Layers Ctrl+L, Fields Ctrl+I, Attachments Ctrl+Shift+A, Show/Hide comments Ctrl+8 and Ctrl+Shift+8, rulers, grid, guides, full-screen F11, document switching Ctrl+Tab and Ctrl+Num1–10, Back/Forward Alt+Left/Right, page operations Ctrl+Shift+I/D/E/R/T (insert, delete, extract, rotate, crop), Select All, Copy, Cut, Paste, Spell check F7, Rename F2, Exit Ctrl+Q.
