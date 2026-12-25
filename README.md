# Hallatlan

A local web app for making trivia cards in Hungarian: it stores the cards, imports and exports them as CSV, writes prompts for an AI chat, and prints double-sided cards that line up. It runs on one computer, has no login, and only that computer can reach it.

Answers are spoilers, so the app hides them everywhere until you ask for one. Exported CSVs, print PDFs and backups do contain them.

## Requirements

- [Node.js](https://nodejs.org) 24.11 or newer (22.18 or newer from version 22)
- [Rust](https://rustup.rs) 1.99 or newer. On Windows, rustup also asks for the Visual Studio C++ Build Tools. Install them when it does.

## Starting the app

In this folder, run:

```shell
npm start
```

The first start installs packages and compiles the program, which takes several minutes. Later starts take seconds. When the app is ready, it opens in the browser at <http://127.0.0.1:8000>. Keep the terminal open while you use it, and press Ctrl+C to stop.

If something else uses port 8000, choose another one:

```shell
SERVER_PORT=8010 npm start                    # macOS and Linux
$env:SERVER_PORT = "8010"; npm start          # Windows PowerShell
```

## From question to card

1. **AI-prompt**: copy the prompt for new questions into an AI chat that can search the web, and ask for the CSV as a file.
2. **Importálás**: upload that CSV. The preview shows what would change and warns about duplicates, without showing answers.
3. **AI-prompt, Ellenőrzés**: download the unchecked cards, have them fact-checked in a new chat, and import the result.
4. **Paklik** (optional): collect the cards for one evening.
5. **Dizájnok** (optional): upload artwork for the two sides. A drawing template can be downloaded there.
6. **Nyomtatók**: add your printer and calibrate it once.
7. **Nyomtatás**: make the PDF and print it from Preview or Adobe Acrobat Reader at 100% scale.
8. **Előzmények**: confirm that the print came out well. Only then do its cards count as printed. Spoiled cards can be printed again from the same page.

## CSV format

UTF-8, separated by semicolons or commas, with a header. Use at least `question` and `answer` for new cards, or `id` to change existing ones.

| Column | Content |
| --- | --- |
| `id` | Identifies an existing card. Leave it empty for a new one. |
| `question` | The front of the card |
| `answer` | The back of the card |
| `tags` | Separated by `\|` |
| `source_url` | Starts with `http://` or `https://` |
| `status` | `unchecked`, `verified`, `doubtful` or `rejected` |
| `note` | Anything worth remembering |

## Backup

The link at the bottom of every page, **Biztonsági mentés letöltése**, downloads a ZIP with the database and the uploaded artwork. Print PDFs are not in it, but they can be made again. Keep a copy on another device.

### Restoring

This replaces every card, design and setting in the app with the ones in the backup.

1. Stop the app with Ctrl+C.
2. Move `storage/app/database.sqlite` somewhere safe, together with `database.sqlite-wal` and `database.sqlite-shm` if they exist.
3. Unpack the ZIP. Put its `database.sqlite` into `storage/app/`.
4. If the ZIP has a `designs` folder, copy it to `storage/app/private/designs`.
5. Run `npm start`.

The same steps move the app to another computer: copy the project there without `target` and `node_modules`, then restore the backup.

## Where things are

- `storage/app/database.sqlite`: cards, tags, decks, designs, printers and print history
- `storage/app/private/designs`: uploaded artwork
- `storage/app/private/print-runs`: print PDFs, with answers in them
- `resources/prompts`: the prompt texts, which can be edited while the app runs

## Development

```shell
laravel dev                      # server and frontend with automatic reload
cargo test                       # tests
cargo clippy --all-targets       # Rust lint
npm run check                    # frontend lint and format
npm run types:check              # frontend types
```

`AGENTS.md` describes the structure and the conventions, and `docs/decisions.md` records why things are the way they are.
