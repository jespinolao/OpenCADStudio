//! How a paragraph breaks its words, aligns its lines and covers what lies
//! behind it, in a font whose letters are easy to add up: `A` advances 8 and
//! inks 2 to 6, `B` advances 8 and inks 0 to 6, `0` advances 8 and inks 1 to 5
//! and a space advances 6. The text is 8 high and its lines are 40/3 apart.

use rstest::rstest;

use crate::entities::mtext_columns::MTextColumns;
use crate::entities::text_support::{
    layout_mtext, MTextLayout, MTextRenderOpts, MTextVAnchor, ResolvedTextStyle,
};
use crate::text::test_font::bear_shx_style;

fn text<'a>(value: &'a str, width: f32, style: &'a ResolvedTextStyle) -> MTextRenderOpts<'a> {
    MTextRenderOpts {
        layer_color: None,
        columns: MTextColumns::default(),
        value,
        insertion: [0.0; 3],
        height: 8.0,
        rect_w: width,
        rotation: 0.0,
        style,
        attach_h_anchor: 0.0,
        v_anchor: MTextVAnchor::Top,
        line_spacing_factor: 1.0,
        exact_line_spacing: false,
        rectangle_height: 0.0,
        vertical_text: false,
        want_glyph_boxes: false,
        break_long_words: false,
    }
}

#[track_caller]
fn assert_near(got: &[f32], want: &[f32]) {
    let near = got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-3);
    assert!(near, "{got:?} is not {want:?}");
}

/// Where the ink of each word starts.
fn words(layout: &MTextLayout) -> Vec<f32> {
    let left = |points: &[[f32; 2]]| points.iter().map(|p| p[0]).fold(f32::INFINITY, f32::min);
    let words = layout.strokes.iter().filter(|stroke| stroke.run.is_some());
    words
        .map(|word| word.origin[0] as f32 + left(&word.strokes.concat()))
        .collect()
}

/// A table cell and a multileader that asks for it break a word too long for
/// its line between letters: once on a line of its own it leaves on each line
/// the letters whose ink fits, whatever format they are in (measured).
#[rstest]
#[case::as_far_as_its_ink_fits("AAAA", 20.0, &[20.0, 4.0])]
#[case::and_no_further("AAAA", 19.9, &[12.0, 12.0])]
#[case::the_text_goes_on_behind_it("AAAA B", 20.0, &[20.0, 18.0])]
#[case::what_stands_before_it_stays("A AAAA", 20.0, &[4.0, 20.0, 4.0])]
#[case::blanks_before_it_too(" AAAA", 20.0, &[0.0, 20.0, 4.0])]
#[case::each_run_goes_by_its_own_ink("BB\\C1;AA", 20.0, &[22.0, 4.0])]
#[case::a_line_takes_one_letter_at_least("AAA", 3.0, &[4.0, 4.0, 4.0])]
#[case::a_blank_after_a_letter_that_fits("A A", 5.0, &[4.0, 4.0])]
#[case::a_blank_after_one_that_does_not("A A", 3.0, &[4.0, 0.0, 4.0])]
fn a_word_too_long_for_its_line(#[case] value: &str, #[case] width: f32, #[case] want: &[f32]) {
    let style = bear_shx_style();
    let whole = text(value, width, &style);
    let broken = MTextRenderOpts { break_long_words: true, ..text(value, width, &style) };
    assert_near(&layout_mtext(&broken).line_widths, want);
    // An MTEXT lets it run past its box instead, and breaks at its blanks alone.
    assert_eq!(layout_mtext(&whole).line_count, value.split(' ').count());
}

/// A word of thousands of letters is cut where each line ends, none of them
/// lost.
#[test]
fn a_word_of_many_lines() {
    let style = bear_shx_style();
    let word = "A".repeat(4000);
    let options = MTextRenderOpts { break_long_words: true, ..text(&word, 20.0, &style) };
    let layout = layout_mtext(&options);
    assert_eq!(layout.line_count, 1334);
    let mut from = 0;
    for chars in &layout.line_chars {
        assert_eq!(chars.start, from);
        from = chars.end;
    }
    assert_eq!(from, 4000);
}

/// A text without a height, or whose height is no number, is too small to be
/// seen; a letter with a height of its own still has it.
#[rstest]
#[case(0.0)]
#[case(-8.0)]
#[case(f32::NAN)]
#[case(f32::INFINITY)]
fn a_text_without_a_height(#[case] height: f32) {
    let style = bear_shx_style();
    let layout = layout_mtext(&MTextRenderOpts { height, ..text("A\\H8;A", 0.0, &style) });
    let last = layout.strokes.last().and_then(|letter| letter.run.as_ref());
    assert_near(&[last.expect("the last letter").height], &[8.0]);
}

/// A tab in a column of vertical text is a cell of its own, like a blank.
#[test]
fn a_tab_in_a_vertical_text() {
    let style = bear_shx_style();
    let rows = |value| {
        let layout = layout_mtext(&MTextRenderOpts { vertical_text: true, ..text(value, 0.0, &style) });
        layout.strokes.iter().map(|letter| letter.origin[1] as f32).collect::<Vec<_>>()
    };
    assert_near(&rows("AAAAAAAA^IA"), &rows("AAAAAAAA A"));
}

/// Justify spreads the words of the lines that a wrap or a column ends, up to
/// both sides. Any other, the last of the paragraph or one of a single word,
/// goes by the attachment. Distribute spreads the letters of every line; one
/// without room for it is centred between the indents (measured).
#[rstest]
#[case::left("\\pqj;AA AA AA", 0.0, &[0.0, 28.0, 0.0])]
#[case::centre("\\pqj;AA AA AA", 0.5, &[-20.0, 8.0, -6.0])]
#[case::right("\\pqj;AA AA AA", 1.0, &[-40.0, -12.0, -12.0])]
#[case::one_word_to_a_line("\\pqj;AAAA AAAA", 1.0, &[-28.0, -28.0])]
#[case::past_an_indent("\\pi8,qj;AAAA", 0.5, &[-10.0])]
#[case::letters_apart("\\pqd;AAAA", 1.0, &[-40.0, -28.0, -16.0, -4.0])]
#[case::a_letter_alone("\\pqd;A", 0.0, &[18.0])]
#[case::a_letter_past_an_indent("\\pi8,qd;A", 0.0, &[22.0])]
#[case::letters_too_wide("\\pqd;AAAAAA", 0.0, &[-2.0])]
fn a_line_that_nothing_spreads(#[case] value: &str, #[case] side: f32, #[case] want: &[f32]) {
    let style = bear_shx_style();
    let layout = layout_mtext(&MTextRenderOpts {
        attach_h_anchor: side,
        ..text(value, 40.0, &style)
    });
    assert_near(&words(&layout), want);
}

/// The last line of a column spreads when its paragraph goes on in the next.
#[test]
fn a_justified_paragraph_fills_its_column_to_the_end() {
    let style = bear_shx_style();
    let layout = layout_mtext(&MTextRenderOpts {
        columns: MTextColumns { count: 2, width: 40.0, gutter: 4.0, ..Default::default() },
        rectangle_height: 8.0,
        ..text("\\pqj;AA AA AA AA AA AA", 40.0, &style)
    });
    assert_near(&words(&layout), &[0.0, 28.0, 44.0, 72.0, 44.0, 66.0]);
}

/// The background of a text covers the box it was defined with and what its
/// lines take past it, hung from the attachment; without a width it goes from
/// where the first line starts to where the last one ends (measured).
#[rstest]
#[case::its_box("BBBB", 40.0, 0.0, 0.0, [0.0, -8.0, 40.0, 0.0])]
#[case::a_line_wider_than_it("BBBB", 20.0, 0.0, 0.0, [0.0, -8.0, 30.0, 0.0])]
#[case::about_the_centre("BBBB", 20.0, 0.0, 0.5, [-15.0, -4.0, 15.0, 4.0])]
#[case::from_the_right("BBBB", 20.0, 0.0, 1.0, [-30.0, 0.0, 0.0, 8.0])]
#[case::its_height("BBBB", 40.0, 30.0, 0.0, [0.0, -30.0, 40.0, 0.0])]
#[case::its_height_from_the_middle("BBBB", 40.0, 30.0, 0.5, [-20.0, -15.0, 20.0, 15.0])]
#[case::its_height_from_the_bottom("BBBB", 40.0, 30.0, 1.0, [-40.0, 0.0, 0.0, 30.0])]
#[case::lines_deeper_than_it("B\\PB\\PB", 40.0, 30.0, 0.0, [0.0, -104.0 / 3.0, 40.0, 0.0])]
#[case::lines_on_both_sides("\\pqr;BB\\P\\pql;BBBB", 0.0, 0.0, 0.0, [-14.0, -64.0 / 3.0, 30.0, 0.0])]
fn a_background_covers_the_defined_box(
    #[case] value: &str,
    #[case] width: f32,
    #[case] height: f32,
    #[case] side: f32,
    #[case] want: [f32; 4],
) {
    let style = bear_shx_style();
    let layout = layout_mtext(&MTextRenderOpts {
        rectangle_height: height,
        attach_h_anchor: side,
        v_anchor: match side {
            0.0 => MTextVAnchor::Top,
            0.5 => MTextVAnchor::Middle,
            _ => MTextVAnchor::Bottom,
        },
        ..text(value, width, &style)
    });
    assert_near(&layout.background.concat(), &want);
}

/// Every column has a background of its own, as deep as it was made or as its
/// lines are; the gutter stays open (measured).
#[rstest]
#[case::fixed_ones_without_lines_too(3, false, &[], MTextVAnchor::Top, &[
    [0.0, -24.0, 20.0, 0.0],
    [24.0, -24.0, 44.0, 0.0],
    [48.0, -24.0, 68.0, 0.0],
])]
#[case::automatic_ones(3, true, &[], MTextVAnchor::Top, &[
    [0.0, -24.0, 20.0, 0.0],
    [24.0, -24.0, 44.0, 0.0],
])]
#[case::one_height_each(2, true, &[24.0, 40.0], MTextVAnchor::Top, &[
    [0.0, -24.0, 20.0, 0.0],
    [24.0, -40.0, 44.0, 0.0],
])]
#[case::each_about_the_middle(2, true, &[24.0, 40.0], MTextVAnchor::Middle, &[
    [0.0, -12.0, 20.0, 12.0],
    [24.0, -20.0, 44.0, 20.0],
])]
#[case::one_without_a_height(2, true, &[24.0, 0.0], MTextVAnchor::Top, &[
    [0.0, -24.0, 20.0, 0.0],
    [24.0, -8.0, 44.0, 0.0],
])]
#[case::none_without_lines_or_a_height(3, false, &[0.0], MTextVAnchor::Top, &[
    [0.0, -104.0 / 3.0, 20.0, 0.0],
])]
fn a_background_covers_each_column(
    #[case] count: usize,
    #[case] dynamic: bool,
    #[case] heights: &[f32],
    #[case] v_anchor: MTextVAnchor,
    #[case] want: &[[f32; 4]],
) {
    let style = bear_shx_style();
    let layout = layout_mtext(&MTextRenderOpts {
        columns: MTextColumns {
            dynamic,
            count,
            width: 20.0,
            gutter: 4.0,
            auto_height: heights.is_empty(),
            heights: heights.to_vec(),
            ..Default::default()
        },
        rectangle_height: if heights == [0.0] { 0.0 } else { 24.0 },
        v_anchor,
        ..text("B\\PB\\PB", 20.0, &style)
    });
    assert_near(&layout.background.concat(), &want.concat());
}
