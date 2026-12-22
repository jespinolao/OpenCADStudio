# Western text as its author saw it: fonts, paragraphs, one-line texts and leader texts

Text in OCS is often a little longer or shorter than the drawing's author saw it, breaks its lines elsewhere or stands a little off, and much more so when the author's font is not on this computer. This PR takes western text from end to end: the glyphs and widths of SHX and TrueType fonts, which font draws for the name a drawing gives, what draws when that font is nowhere, and where paragraphs, one-line texts, attributes, table cells and leader texts put their letters. Big fonts and the fallback of East Asian characters stay as they are; they are a change of their own.

**What was wrong: letters and fonts**

- **TrueType letters.** Text was shaped by the font: kerned, with its own substitutions (Segoe Script joins its letters), while the format sets each character by its own advance. The text height went by the box of the capital A, not by its outline, and the instructions that put an accent or a fraction together ran only for a few East Asian fonts.
- **Variable fonts.** Only the family of the file was known, so a style in `Bahnschrift Light Condensed` drew in plain Bahnschrift, much wider.
- **Bold and italic.** A family without such a face drew regular, or leaned by another angle. Now its letters are widened or slanted, and keep the advance of the regular ones.
- **SHX letters.** An arc drawn with the pen up was skipped, a subshape inherited the pen of its caller, a blank glyph showed a stand-in, and `°`, `±`, `∅` of a classic font came from another letter's code.
- **Characters a font lacks.** They came from whatever font the system offered, at its own size. They now come from the typeface the format borrows them from, at the size that goes with the text; a missing blank takes its room.
- **`%%` signs.** The drawn text and the measured one read them apart, and not alike: `%%nnn` with fewer than three digits, `%%%`, `%%k`.
- **The font of a name.** A typeface is the installed family of that very name: `Montserrat` drew in `Montserrat ExtraBold` where only that one was installed. A font file is an SHX file first, then an installed TrueType file. A font installed as a shortcut, or by a packaged program, was not found.
- **Fonts that are not there.** A stand-in kept its own widths, so lines came out longer or shorter, ran over their frames and missed their anchors. `assets/fonts/known_fonts.bin` (490 KB) now holds the room of 559 letters and signs in 554 common fonts: the usual SHX ones and those of Windows, office programs and Linux. Each letter of the stand-in is moved and scaled along the line into the room it has in the missing font: same length, same gaps. The file has numbers only, no outlines of those fonts. This also replaces the advances of `txt`, `simplex` and `romans` in `lff.rs`, and covers every stroke font OCS brings. Text in a font nobody knows draws in `simplex`.

**What was wrong: where the text stands**

- **Where a line starts.** In an SHX font a line starts with the ink of its first letter; it started at the pen, up to 0.2 of the text height further right in `romans`. What follows a change of format starts past the ink before it. Most of the paragraphs out of place were so because of these two.
- **Line breaks.** Whether one more word fits counts from the pen, not from the ink of the first letter. Slanted letters, `\~`, and the signs that may not open or end a line have rules of their own too.
- **Line spacing.** A fraction, an index or a line along the text gave its line too much room, or none. The spacing a paragraph sets for itself (`\pb`, `\pa`, `\psa`, `\pse`) was multiplied by the text height. An empty line was as high as the one above it, not as the format it holds.
- **Codes.** `\T` did nothing in TrueType fonts. The layout, the editor and the search each read a text in their own way: a number without its `;`, a relative `\W`, `%%%`, a backslash that names no code. There is one reading now, in `mtext_source.rs`.
- **Columns.** A dynamic column that is full opens another one; the rest of the text ran out below the last of those the file counts. Each column hangs from the attachment by itself. The columns of a drawing up to release 2013 are texts linked to each other, and each of them drew as many columns as the whole has.
- **One-line texts and attributes.** Center, Right, Middle, Align and Fit go by the ink of the line, with the lines along it, not by its advance. Upside-down text was turned round its start, so that it stood before it. A style that is backward or upside down turned back the texts that were so by themselves.
- **Leader texts.** A level label was put by its landing instead of the place it is stored with, so one moved away from it came back, and only the column of its attachment point counted. It now stands where it is stored, in its columns; the line under it and its frame go with it, in the colour of the leader. A leader whose landing is off runs on to where it would end.
- **Backgrounds.** A mask covered the letters. It covers the box of the text.
- **MIRROR with MIRRTEXT 0.** The mirrored box of a text went by its advance; it goes by its ink. A text that was upside down came out upright; it stays as it was. A label keeps its place by its landing.

Nine commits: SHX letters, `%%` signs, TrueType letters, the font of a name and fonts that are not there; then how a letter is measured, paragraphs, one-line texts and attributes, and leaders. Each builds whole and passes the tests of `ocs_model` by itself. Nearly two of every five lines added are tests.

**Main vs this PR**

Measured against the reference, letter by letter and text by text, on synthetic drawings:

| | main | this PR |
|---|---|---|
| Letters and signs of 547 SHX and TrueType fonts (310,976), at another width | 33,542 | 29 |
| … of the fonts of Ubuntu 26.04 (228,076) | 81,499 | 2,053 |
| One-line texts of the right size (2,897) | 70.4 % | 98.9 % |
| … that start where they should | 73.9 % | 100 % |
| Paragraphs with every line in place (8,185) | 21.7 % | 97.0 % |
| … that break at another word (2,606) | 458 | 9 |
| Columns laid out alike (862) | 29 | 825 |

On a computer without the drawing's fonts:

| | main | this PR |
|---|---|---|
| Ubuntu 26.04: SHX fonts that draw some of ten sample lines over 1 % longer or shorter | 56 of 56 | 4 of 56 |
| … typefaces of Windows, office and CAD programs | 443 of 448 | 69 of 448 |
| … letters less than 1/20 of the text height from their place, SHX / TrueType | 6 % / 1 % | 96 % / 81 % |
| … one-line texts of the right size / paragraphs with every line in place | 16.6 % / 7.8 % | 67.4 % / 82.7 % |
| Windows 11: one-line texts of the right size / paragraphs with every line in place | 44.7 % / 20.7 % | 88.5 % / 93.2 % |

Time to lay out, on one thread / on twelve:

| | main | this PR |
|---|---|---|
| 45,000 short texts | 3.9 s / 2.9 s | 1.7 s / 0.3 s |
| 6,000 paragraphs of 60 words | 11.1 s / 18.3 s | 3.6 s / 0.6 s |

"At another width" is a difference over 1/300 of the text height, and "in place" one under 1/50. What is left are mostly control characters, malformed codes, and signs and big fonts that are for the next PR. The 69 typefaces are mostly for other scripts, or light cuts the table leaves out.

In the pictures the blue box is what the reference measures for each text. Eighteen cases of layout ([drawing](https://raw.githubusercontent.com/jespinolao/OpenCADStudio/pr-assets/paragraph-layout/text-layout-sample.zip)):

![layout, main and this PR](https://raw.githubusercontent.com/jespinolao/OpenCADStudio/pr-assets/paragraph-layout/layout.png)

Twenty-one texts, each in a font of its own ([drawing](https://raw.githubusercontent.com/jespinolao/OpenCADStudio/pr-assets/paragraph-layout/text-letters-sample.zip)), on a computer with the fonts, all but DejaVu Sans, Lato and Ubuntu:

![fonts installed, main and this PR](https://raw.githubusercontent.com/jespinolao/OpenCADStudio/pr-assets/paragraph-layout/letters-installed.png)

The same drawing on an Ubuntu 26.04 without the other fonts:

![fonts missing, main and this PR](https://raw.githubusercontent.com/jespinolao/OpenCADStudio/pr-assets/paragraph-layout/letters-ubuntu.png)

**What changes for existing features**

Fonts:
- TrueType text is not kerned, and its letters do not join or change by the font's own rules. Arabic, Hindi and the other scripts that need the shaper still go through it.
- A typeface does not draw in another one whose name starts the same. It counts as missing.
- A missing font named inside a paragraph drew in the font of the text style; it now has its own stand-in, like one named by a style. The test for it says so.
- A missing typeface that the table knows draws in a plain one (Arial or its twins, Times for those with serifs, Courier for those of one width, bold for the heavy ones); before, most of them drew in thin strokes. The `STYLE` window now marks a typeface as missing also when only a look-alike is installed.
- `txt`, `romans` and the other strokes OCS brings look the same; each letter is where the SHX font has it, so the figures of `lff_tessellation_golden` change.

Layout:
- Paragraphs may break their lines at other words than before, and their lines stand a little higher or lower; that is the point of the PR. Opening a file changes nothing in it.
- A one-column text whose box was resized here is saved with its column as wide as the box. Other readers wrap it by the column.
- The block of a multileader touches its landing: the landing gap stands before a text only. The test for it had the length of the landing in the place of the gap.
- Labels without a plane of their own, as OCS writes them, go by their landing as before. They are now stored at the place they are drawn at, so that other readers show them there too.
- Subscripts written by earlier versions of OCS as a one-sided stack without `\A1;` stand on the baseline, where the format puts them. New ones carry it.
- A new width for the text of a multileader reaches its columns too, and a vertical attachment puts the text over or under the leader.
- TXT2MTXT keeps the blanks of the texts it joins, and splits a long one where its lines break, each piece in its place.

Program:
- `ocs_model` names `sys-locale` and `unicode-linebreak` as dependencies of its own; cosmic-text already brings both.
- The table of fonts adds 0.5 MB to the program, and takes 1.3 MB of memory once a drawing with text is open.

**Tests**

- `cargo test --workspace`: 12,793 pass, none fails. The web build compiles. `ocs_plugin_api` ran apart: with main as it is, four of its `run_v4_*` tests never end on this computer when the whole crate runs, and pass alone.
- New tests for each point above, with fonts made in the tests themselves, so they run where no font is installed. Their values are those of the reference.
- `write_the_table`, an ignored test, adds fonts to `known_fonts.bin`: `OCS_FONTS="Name;C:/path/font.shx" cargo test -p ocs_model write_the_table -- --ignored`.

OCS main at 5967dd725, Windows 11.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
