# UI layout map

pdf-Geass follows the usual arrangement of a classic desktop PDF editor so people coming from one can work without relearning. Only the **arrangement and behaviour** are shared. Icons, colours, fonts, and every label are original; no product screenshots, assets, or manual text are included.

Sources (public manual, read in December 2026):
- Interface overview: <https://help.pdf-xchange.com/pdfxe10/explore-the-user-interface_ed.html>
- Table of contents (ribbon tabs and panes): <https://help.pdf-xchange.com/pdfxe10/hmcontent.html>
- Keyboard shortcuts: <https://help.pdf-xchange.com/pdfxe10/keyboard-shortcuts_ed.html>

The manual's interface page names the regions but not the groups inside each tab, and it mentions neither document tabs nor a status bar. Group contents below are our own choice, limited to features that exist.

## Regions, top to bottom

| Region | Our implementation | Manual reference |
|---|---|---|
| Title / quick access (upper left) | Brand, then Open, Save Annotated Copy, Undo, Redo as icon buttons | Quick Access Toolbar: Open, Save, Print, Email, Scan, Undo, Redo, previous/next view |
| Quick find (top right) | Find box with previous/next result | Quick Find and Quick Launch |
| Ribbon tabs | File, Home, View, Comment, Protect, Form, Organize, Convert | File, Home, View, Comment, Protect, Form, Organize, Convert, Share, Review, Accessibility, Bookmarks, Help |
| Left pane | Thumbnails. Bookmarks and Layers tabs are shown disabled | Quick Tools and editing panes |
| Document view | Page view with tiles and annotation surface | Main document window |
| Right pane | Properties: privacy and OCR, forms, content, pages, annotation text, comments list | Properties and Comments panes |
| Lower toolbar | First/previous/next/last page, page box, zoom out, zoom list, zoom in | Page Navigation and Page Zoom toolbars |
| Status bar | Messages and `file · page / pages` | not described |

## Ribbon contents

| Tab | Groups and commands |
|---|---|
| File | Open (Open, Open with Password, Close). Application (Preferences, About, Check PDF accessibility). Batch (Batch wizard). Output (Print and Email, disabled) |
| Home | Tools (Hand tool). Panes (Thumbnails, Properties, Comments) |
| View | Zoom (in, out, actual size, fit width, fit page). Navigate (first, previous, next, last). Find |
| Comment | Markup (one button per annotation tool, same state as the tool list). Tool list. Review (Comments) |
| Protect | Privacy: Mark redaction, Encrypt Copy and Remove PDF Metadata open the privacy section and focus that control; they never run anything. Redaction export keeps its own confirmation dialog in the right pane |
| Form | Forms: Create, Fill, Flatten all fields preselect the operation in the forms section; saving stays in that section |
| Organize | Pages (extract, delete, reorder, rotate, crop, merge, split). Navigation (add/edit/delete bookmark, page label, layer on/off). Content (content and form data). Each button preselects that operation in the right pane's Pages section; nothing runs until the form there is submitted |
| Convert | Utilities list with Run, pinned utilities, command palette |

Rules:
- Every command that has no feature behind it is shown disabled with the tooltip "Belum tersedia." (Print, Email). The Bookmarks and Layers pane tabs stay disabled because there is no read-only list of outlines or layers yet; the existing bookmark and layer operations write a new copy and are reached through Organize.
- Tabs are reachable with the arrow keys, Home and End.
- All panes stay mounted. Inactive ones are hidden with `visibility`, not removed, so dialogs, masks, and wizard state survive switching tabs and shortcut-opened dialogs still render.
- Menus and labels are English (Indonesian tooltips), per the project convention; the language setting switches them.

## Not implemented

Document tabs, Share/Review/Accessibility/Bookmarks/Help tabs, right-pane tabs, Print, Email, Scan, rulers, grid, full-screen mode, page layout modes. They will be listed here as they are built.
