# Text layout: paragraphs, one-line texts and leader texts stand where the drawing puts them

This follows [the PR of the western fonts](https://github.com/jespinolao/OpenCADStudio/tree/pr/western-fonts), which gives every letter its own width. With the letters right, this PR is about where they go: how a paragraph breaks its lines and spaces them, and where a one-line text, an attribute, a table cell and the text of a leader stand. Big fonts and the fallback of East Asian characters stay as they are.

**What was wrong**

- **Where a line starts.** In an SHX font a line starts with the ink of its first letter; it started at the pen, up to 0.2 of the text height further right in `romans`. What follows a change of format starts past the ink before it. Most of the paragraphs out of place were so because of these two.
- **Line breaks.** Whether one more word fits counts from the pen, not from the ink of the first letter. Slanted letters, `\~`, and the signs that may not open or end a line have rules of their own too.
- **Line spacing.** A fraction, an index or a line along the text gave its line too much room, or none. The spacing a paragraph sets for itself (`\pb`, `\pa`, `\psa`, `\pse`) was multiplied by the text height. An empty line was as high as the one above it, not as the format it holds.
- **Codes.** `\T` did nothing in TrueType fonts. The layout, the editor and the search each read a text in their own way: a number without its `;`, a relative `\W`, `%%%`, a backslash that names no code. There is one reading now, in `mtext_source.rs`.
- **Columns.** A dynamic column that is full opens another one; the rest of the text ran out below the last of those the file counts. Each column hangs from the attachment by itself. The columns of a drawing up to release 2013 are texts linked to each other, and each of them drew as many columns as the whole has.
- **One-line texts and attributes.** Center, Right, Middle, Align and Fit go by the ink of the line, with the lines along it, not by its advance. Upside-down text was turned round its start, so that it stood before it. A style that is backward or upside down turned back the texts that were so by themselves.
- **Leader texts.** A level label was put by its landing instead of the place it is stored with, so one moved away from it came back, and only the column of its attachment point counted. It now stands where it is stored, in its columns; the line under it and its frame go with it, in the colour of the leader. A leader whose landing is off runs on to where it would end.
- **Backgrounds.** A mask covered the letters. It covers the box of the text.
- **MIRROR with MIRRTEXT 0.** The mirrored box of a text went by its advance; it goes by its ink. A text that was upside down came out upright; it stays as it was. A label keeps its place by its landing.

Four commits, one after the other: how letters are measured, paragraphs, one-line texts and attributes, leaders. Each builds whole and passes the tests of the library crates by itself. Two of every five lines added are tests.

**Main vs this PR**

Measured against the reference, text by text, on synthetic drawings with some texts for every code of the format. "In place" is less than 1/50 of the text height off:

| | main | with the first PR | this PR |
|---|---|---|---|
| One-line texts of the right size (2,897) | 70.4 % | 80.3 % | 98.9 % |
| One-line texts that start where they should | 73.9 % | 78.8 % | 100 % |
| Paragraphs with every line in place (8,185) | 21.7 % | 22.4 % | 97.0 % |
| Paragraphs that break at another word (2,606) | 458 | – | 9 |
| Columns laid out alike (862) | 29 | 29 | 825 |
| On a Windows 11 without their fonts: one-line texts of the right size | 44.7 % | – | 88.5 % |
| … paragraphs with every line in place | 20.7 % | – | 93.2 % |
| On an Ubuntu 26.04 without them: one-line texts of the right size | 16.6 % | – | 67.4 % |
| … paragraphs with every line in place | 7.8 % | – | 82.7 % |
| 45,000 short texts laid out on one thread / on twelve | 3.9 s / 2.9 s | 2.1 s / 0.5 s | 1.7 s / 0.3 s |
| 6,000 paragraphs of 60 words on one thread / on twelve | 11.1 s / 18.3 s | – | 3.6 s / 0.6 s |

What is left are mostly control characters, malformed codes, and signs and big fonts that are for the next PR.

Eighteen cases; the blue box is what the reference measures for the text ([drawing](https://raw.githubusercontent.com/jespinolao/OpenCADStudio/pr-assets/paragraph-layout/text-layout-sample.zip)):

![with the first PR alone and with this one](https://raw.githubusercontent.com/jespinolao/OpenCADStudio/pr-assets/paragraph-layout/layout.png)

**What changes for existing features**

- Paragraphs may break their lines at other words than before, and their lines stand a little higher or lower; that is the point of the PR. Opening a file changes nothing in it.
- A one-column text whose box was resized here is saved with its column as wide as the box. Other readers wrap it by the column.
- The block of a multileader touches its landing: the landing gap stands before a text only. The test for it had the length of the landing in the place of the gap.
- Labels without a plane of their own, as OCS writes them, go by their landing as before. They are now stored at the place they are drawn at, so that other readers show them there too.
- Subscripts written by earlier versions of OCS as a one-sided stack without `\A1;` stand on the baseline, where the format puts them. New ones carry it.
- A new width for the text of a multileader reaches its columns too, and a vertical attachment puts the text over or under the leader.
- TXT2MTXT keeps the blanks of the texts it joins, and splits a long one where its lines break, each piece in its place.
- `ocs_model` names `unicode-linebreak` as a dependency of its own; cosmic-text already brings it.

**Tests**

- `cargo test --workspace`: 12,793 pass, none fails. The web build compiles. `ocs_plugin_api` ran apart: with main as it is, four of its `run_v4_*` tests never end on this computer when the whole crate runs, and pass alone.
- New tests for each point above, with fonts made in the tests themselves, so they run where no font is installed. Their values are those of the reference.

OCS main at 5967dd725, Windows 11.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
