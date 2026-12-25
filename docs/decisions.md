# Decisions and findings

## M0: risky parts (2026-12-25)

### Versions

| Part | Version |
|---|---|
| Rust | 1.100.1 |
| laravel-rust | 0.5.0 (pinned with `=`) |
| typst, typst-layout, typst-pdf, typst-render | 0.15.1 (pinned with `=`) |
| typst-as-lib | 0.18.1 (pinned with `=`) |
| lopdf (tests only) | 0.48.0 |
| svelte | 5.63.0 |
| @inertiajs/svelte, @inertiajs/vite | 3.12.0 |
| @sveltejs/vite-plugin-svelte | 7.4.0 |
| svelte-check | 4.8.2 |
| vite-plus | 1.8.0 (Vite core 8.3.8001) |
| tailwindcss | 4.3.3 |
| typescript | 5.9.3 |

`Cargo.lock` and `package-lock.json` hold every other exact version.

### Scaffold

The project was scaffolded with React and PostgreSQL. It now uses Svelte 5 and SQLite. The unused `redis` and `sqs` features were removed.

### Svelte

- Svelte works through Inertia without framework changes. The root view loads `.svelte` page files, and `assert_inertia().component(...)` recognises them.
- `npm run types:check` runs `svelte-check` instead of `tsc`, because `tsc` cannot read `.svelte` files.
- Fonts are served from `resources/fonts`, so pages need no external font service.

### SQLite

- Foreign keys are enforced: `PRAGMA foreign_keys` is on for application connections. `tests/database.rs` guards this.
- Tests use `sqlite::memory:`, set in `src/testing.rs`, so they never touch the real database.

### Uploads

- Multipart uploads work with `UploadedFile`. Files get generated names, and `mimes` checks their content.
- The default multipart limit is 16 MB. Routes that accept 20 MB files need `LimitUploads`.
- The default `local` disk stores files under `storage/app/private`.
- Content detection only covers formats with a binary signature. SVG needs its own validation in M4.
- Validation messages are English by default. M1 needs Hungarian ones.

### Typst

- `typst-as-lib` works, so there is no need for a custom Typst `World`.
- No file or package resolver is registered, so templates cannot read the disk or the network.
- Card text is passed through `sys.inputs` and never becomes Typst source.
- Card sizes are passed as integer micrometres and converted to lengths inside the template.
- Fira Sans (SIL Open Font License) is compiled into the binary and covers Hungarian, including `ő` and `ű`.

### Known issues

- Vite Plus asks for Node 24.11 or newer on the 24 line. Node 24.5.0 prints an engine warning, although everything ran in M0.
- On macOS the linker warns that the `__eh_frame` section is too large. The build and tests are not affected.

## M1: cards and CSV (2026-12-25)

New crates: csv 1.4.0, unicode-normalization 0.1.26, unicode-properties 0.1.5.

### Spoilers

- The source URL is hidden together with the answer and note, because an address often contains the answer.
- The edit form loads without the answer, note and source. If they are not revealed, saving leaves them unchanged.
- Only `GET /cards/{card}/answer` returns an answer. The `Card` model skips the hidden fields when serialized.
- Submitted answers, notes, sources and pasted CSV text are kept out of the session's old input.
- Error messages never repeat a rejected value, because a shifted CSV column can put an answer in any field.

### Import

- The uploaded CSV stays on the server between preview and commit, and is deleted afterwards. Only the newest preview is kept.
- A commit plans the import again inside its transaction. If the plan differs from the preview, nothing is written and the preview is shown again.
- Rows with errors are left out, and the other rows can still be imported.
- A file with malformed quotes is refused as a whole. The `csv` crate would merge the cells around a stray quote, which could show an answer inside a question.
- A row with more fields than the header is an error, and its question is not shown.
- An ID may appear only once in a file.
- A status supplied by a row wins even when it equals the current one, so a re-imported export keeps `verified` after a text change.
- Limits: 5 MB and 5000 rows for a file, 500 characters for a question, 300 for an answer, 2000 for a note or URL, 50 for a tag.

### Deduplication

- Similarity is the Jaccard index of padded trigrams, looked up through a trigram index. A preview of 2000 rows took 0.6 s in a debug build.
- Creating or editing a card runs the same checks as an import.

### Framework

- `public_id` is a ULID that Laravel writes in lowercase. Imports accept either case.
- SQLite ignores case only for ASCII letters, so search runs on the lowercase `question_key`.
- `lang/hu.json` holds only the framework messages this app can show. `laravel lang:publish hu` adds the rest again.

## M2: print layout and calibration (2026-12-25)

### Printers

- An original card's answer is upright when the card is turned sideways, so `book` is the default.
- Home tests use a Xerox B225 (macOS, Firefox). Later prints use a Xerox VersaLink C7100 (Windows 10, Chrome).
- Listings give the B225 60–105 g/m² from its tray and up to 200 g/m² from the manual slot. No source gave its printable margins, so 4.5 mm is an assumption to check on paper.
- Listings give the C7100 bypass tray a maximum of 297×431.8 mm. SRA3 (320×450 mm) may not fit it.

### Layout

- `src/core/layout` works in whole micrometres. Millimetre input is parsed as text, never as a floating-point number.
- Bleed at the outer edges stops at the printable area. On A4 that is 1.5 mm at the sides.
- Cutting marks start 0.5 mm outside the cards, so they can lie on the bleed.
- Changing a printer's paper or duplex mode clears its offset, because the offset belongs to one way of feeding the paper.

### Rendering

- Rust computes every position. The Typst templates only draw, and card text reaches them through `sys.inputs`.
- Text shrinks in 0.5 pt steps. A card whose text doesn't fit at the smallest size stops the print and is listed by its question.
- The instructions tell the user to print from Preview or Adobe Acrobat Reader, because browsers may scale a PDF.
- Every print keeps its files until it is discarded (see M4).
- `PAGES_DIR=<directory> cargo test --test render -- --ignored` writes sample pages as images.
- A turned back is rotated inside a block of its full size. Rotating it directly in the narrower clipping block moved it by up to 6 mm.
- The physical test on the B225 passed on 2026-12-25: calibration, alignment and answer orientation are right.
- The B225 prints only black, so there is an outline design: black text on white and one thin line along the cut of each card. It is the first design, so it is the default on a new installation.
- Card size and corner radius are one editable row in `card_formats`, changed next to the sample sheet and on the print page. The default is 89.5×57 mm with a 3 mm radius, as the user measured on 2026-12-25 (the plan said 99×77 mm). A4 holds 2×5 = 10 of these.
- The outline design shows the corner radius, and the colour design shows it as thin arcs on the fronts.
- Text boxes follow the card size, 6 mm inside each edge. Artwork is scaled to cover the card and its 3 mm bleed.
- The sample sheet shortens its longest texts if the chosen card is too small for them.
- PDF pages are always upright, and a landscape layout is turned clockwise onto them. The back offset is measured on the upright page, so one calibration fits every layout on that paper.

## M3: prompts, fact-check and decks (2026-12-25)

### Prompts

- The templates are `resources/prompts/new-questions.txt` and `fact-check.txt`. They are read on every request, so an edit works without a rebuild. A built-in copy is used if a file is missing.
- Placeholders are filled in one pass, so braces inside a question are safe.
- The new-question prompt lists existing questions of every status, because a rejected fact shouldn't come back either. Questions sharing a chosen tag come first, then the newest, at most 300. The page says when the list is cut.
- Fact-checks export a limited batch, 30 by default, starting with the oldest cards. Imported results leave the unchecked status, so the next export is the next batch.
- The pages ask players to get the AI's CSV as a file and not to read it, because it shows answers.

### Decks

- `deck_card.position` holds the order, and a deck is printed in it. Rejected cards may stay in a deck but are never printed.
- A new order must list exactly the cards of the deck. Otherwise it came from an outdated page and is ignored with a message.
- Deleting a deck keeps its cards.

## M4: designs, paper sizes and print history (2026-12-25)

### Designs

- Designs live in the `designs` table, with two built-in ones to start from: the black-and-white outline and the colour design. Both can be edited or deleted, but the last design always stays.
- The text box is stored as its distance from the four edges of the card, so a design follows a changed card size.
- Uploads are judged by their content, never by name or declared type. Limits are 20 MB and 60 megapixels, and each file is rendered once before it is kept. Files get generated names in `storage/app/private/designs`.
- Uploaded files are never sent back to the browser. It only gets a PNG rendered by the same Typst template that prints the cards, so an SVG can't run anything.
- Warnings about resolution (under 200 dpi) and shape (over 2% difference) are worked out when the page is shown, because they depend on the current card size.
- A copied design gets its own copy of the artwork files.
- Fira Sans is the only bundled font, in regular and semibold.
- The drawing template is made for the current card size: 3 mm bleed, the cut line and a safe area 4 mm inside it.

### Paper sizes

- A4, A3 and SRA3 come with the app, and others can be added on a page linked from the printers. A paper that a printer uses can't be deleted.

### Prints

- A print is `generated` until the user says that it came out well. Only `printed` runs make a card count as printed, and that can be taken back. Discarding deletes the PDF but keeps the record. A confirmed print has to be taken back before it can be discarded.
- A print remembers the names of its printer and design, so the history survives deleting them.
- A reprint is a new print of the chosen cards with their current text, card size and calibration.
- `print_run_card` stores the sheet and the slot counted from zero in printing order.
- The print form starts with the design of the newest print.

## M5: everyday use (2026-12-25)

- `npm start` runs `scripts/start.mjs`, which builds the interface and a release binary, runs new migrations and starts the server on `127.0.0.1` in production mode. It is a Node script so that the same command works on macOS and Windows. It has not been tried on Windows yet.
- The script overrides `APP_ENV`, `APP_DEBUG`, `APP_URL` and the server address, so development and everyday use share one `.env`.
- No queue worker or scheduler runs, because the app has no background jobs.
- The backup is a ZIP download linked at the bottom of every page: a `VACUUM INTO` snapshot of the database and the uploaded artwork. The list of artwork is compared before and after the snapshot, so the two always belong together.
- Print PDFs are left out of the backup because they can be made again. A print without files says so and can be reprinted.
- Restoring is done by hand, as the README describes, so that nobody overwrites their cards with one click.
- SQLite can't make a snapshot inside a transaction, so the backup test uses a real database file instead of the shared test setup.
