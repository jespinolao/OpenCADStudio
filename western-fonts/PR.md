# Western fonts: letters at their own width, and drawings whose fonts are not there

Text in OCS is often a little longer or shorter than the drawing's author saw it, and much more so when the author's font is not on this computer. This PR is about the letters: the glyphs, widths and heights of SHX and TrueType fonts, which font draws for the name a drawing gives, and what draws when that font is nowhere. Paragraph layout stays as it is, and so do big fonts and the fallback of East Asian characters; each of them is a change of its own.

**What was wrong**

- **TrueType letters.** Text was shaped by the font: kerned, with its own substitutions (Segoe Script joins its letters), while the format sets each character by its own advance. The text height went by the box of the capital A, not by its outline, and the instructions that put an accent or a fraction together ran only for a few East Asian fonts.
- **Variable fonts.** Only the family of the file was known, so a style in `Bahnschrift Light Condensed` drew in plain Bahnschrift, much wider.
- **Bold and italic.** A family without such a face drew regular, or leaned by another angle. Now its letters are widened or slanted, and keep the advance of the regular ones.
- **SHX letters.** An arc drawn with the pen up was skipped, a subshape inherited the pen of its caller, a blank glyph showed a stand-in, and `°`, `±`, `∅` of a classic font came from another letter's code.
- **Characters a font lacks.** They came from whatever font the system offered, at its own size. They now come from one typeface, at the size that goes with the text; a missing blank takes its room.
- **`%%` signs.** The drawn text and the measured one read them apart, and not alike: `%%nnn` with fewer than three digits, `%%%`, `%%k`.
- **The font of a name.** A typeface is the installed family of that very name: `Montserrat` drew in `Montserrat ExtraBold` where only that one was installed. A font file is an SHX file first, then an installed TrueType file. A font installed as a shortcut, or by a packaged program, was not found.
- **Fonts that are not there.** A stand-in kept its own widths, so lines came out longer or shorter, ran over their frames and missed their anchors. `assets/fonts/known_fonts.bin` (490 KB) now holds the room of 559 letters and signs in 554 common fonts: the usual SHX ones and those of Windows, office programs and Linux. Each letter of the stand-in is moved and scaled along the line into the room it has in the missing font: same length, same gaps. The file has numbers only, no outlines of those fonts. This also replaces the advances of `txt`, `simplex` and `romans` in `lff.rs`, and covers every stroke font OCS brings. Even a free twin needs it: with Liberation Sans, Arial text was 4 % longer than it should be, and with Liberation Mono, Courier New text 13 % shorter. Text in a font nobody knows draws in `simplex`.

**Main vs this PR**

Measured against the reference, letter by letter:

| | main | this PR |
|---|---|---|
| Western letters and signs of 547 SHX and TrueType fonts (310,976), at another width | 33,542 | 29 |
| The same for the fonts of Ubuntu 26.04 (228,076) | 81,499 | 2,053 |
| On an Ubuntu 26.04 without the drawing's fonts: SHX fonts that draw some of ten sample lines over 1 % longer or shorter | 56 of 56 | 4 of 56 |
| … the same for typefaces of Windows, office and CAD programs | 443 of 448 | 69 of 448 |
| … letters less than 1/20 of the text height from their place, SHX / TrueType | 6 % / 1 % | 96 % / 81 % |
| 45,000 texts laid out on one thread / on twelve | 3.6 s / 2.8 s | 2.1 s / 0.5 s |

"At another width" is a difference over 1/300 of the text height. The 69 typefaces left are mostly for other scripts, or light cuts the table leaves out.

Twenty-one texts, each in a font of its own; the blue box is the room the reference gives the text ([drawing](https://raw.githubusercontent.com/jespinolao/OpenCADStudio/pr-assets/western-fonts/text-letters-sample.zip)). On a computer with the fonts, all but DejaVu Sans, Lato and Ubuntu:

![main and this PR, fonts installed](https://raw.githubusercontent.com/jespinolao/OpenCADStudio/pr-assets/western-fonts/letters-installed.png)

The same drawing on an Ubuntu 26.04 without the other fonts:

![main and this PR, fonts missing](https://raw.githubusercontent.com/jespinolao/OpenCADStudio/pr-assets/western-fonts/letters-ubuntu.png)

**What changes for existing features**

- TrueType text is not kerned, and its letters do not join or change by the font's own rules. Arabic, Hindi and the other scripts that need the shaper still go through it.
- A typeface does not draw in another one whose name starts the same. It counts as missing.
- A missing font named inside a paragraph drew in the font of the text style; it now has its own stand-in, like one named by a style. The test for it says so.
- A missing typeface that the table knows draws in a plain one (Arial or its twins, Times for those with serifs, Courier for those of one width, bold for the heavy ones); before, most of them drew in thin strokes. The `STYLE` window now marks a typeface as missing also when only a look-alike is installed.
- `txt`, `romans` and the other strokes OCS brings look the same; each letter is where the SHX font has it, so the figures of `lff_tessellation_golden` change.
- `ocs_model` names `sys-locale` as a dependency of its own, to give the shaper OCS's list of fonts; cosmic-text already brings it.
- The program grows by 0.5 MB, and the table takes 1.3 MB of memory once a drawing with text is open.

**Tests**

- `cargo test --workspace`: 12,423 pass, none fails. The web build compiles.
- New tests for each point above, with fonts made in the tests themselves, so they run where no font is installed.
- `write_the_table`, an ignored test, adds fonts to `known_fonts.bin`: `OCS_FONTS="Name;C:/path/font.shx" cargo test -p ocs_model write_the_table -- --ignored`.

OCS main at 78f8093e7, Windows 11.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
