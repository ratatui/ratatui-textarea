use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::style::{Color, Style};
use ratatui_core::widgets::Widget as _;
use ratatui_textarea::{CursorMove, TextArea, WrapMode};

fn render_lines(textarea: &TextArea<'_>, width: u16, height: u16) -> Vec<String> {
    let area = Rect {
        x: 0,
        y: 0,
        width,
        height,
    };
    let mut buf = Buffer::empty(area);
    textarea.render(area, &mut buf);

    (0..height)
        .map(|y| {
            let mut line = String::new();
            for x in 0..width {
                line.push_str(buf[(x, y)].symbol());
            }
            line
        })
        .collect()
}

fn render_buffer(textarea: &TextArea<'_>, width: u16, height: u16) -> Buffer {
    let area = Rect {
        x: 0,
        y: 0,
        width,
        height,
    };
    let mut buf = Buffer::empty(area);
    textarea.render(area, &mut buf);
    buf
}

#[test]
fn wrap_mode_default_is_none() {
    let textarea = TextArea::default();
    assert_eq!(textarea.wrap_mode(), WrapMode::None);
}

#[test]
fn none_mode_keeps_horizontal_behavior() {
    let textarea = TextArea::from(["abcdef"]);
    let lines = render_lines(&textarea, 5, 2);
    assert_eq!(lines, vec!["abcde".to_string(), "     ".to_string()]);
}

#[test]
fn word_or_glyph_mode_soft_wraps() {
    let mut textarea = TextArea::from(["abcdef"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    let lines = render_lines(&textarea, 5, 2);
    assert_eq!(lines, vec!["abcde".to_string(), "f    ".to_string()]);
}

#[test]
fn word_mode_does_not_split_long_word() {
    let mut textarea = TextArea::from(["abcdefgh"]);
    textarea.set_wrap_mode(WrapMode::Word);
    let lines = render_lines(&textarea, 5, 2);
    assert_eq!(lines, vec!["abcde".to_string(), "     ".to_string()]);
}

#[test]
fn word_mode_wraps_with_newlines() {
    let mut textarea = TextArea::from(["hello world", "again here"]);
    textarea.set_wrap_mode(WrapMode::Word);

    let lines = render_lines(&textarea, 6, 4);
    assert_eq!(
        lines,
        vec![
            "hello ".to_string(),
            "world ".to_string(),
            "again ".to_string(),
            "here  ".to_string(),
        ]
    );
}

#[test]
fn none_mode_long_multiline_text_stays_unwrapped() {
    let textarea = TextArea::from(["first very long line", "second very long line"]);
    let lines = render_lines(&textarea, 8, 4);
    assert_eq!(
        lines,
        vec![
            "first ve".to_string(),
            "second v".to_string(),
            "        ".to_string(),
            "        ".to_string(),
        ]
    );
}

#[test]
fn word_mode_long_paragraph_wraps_by_words() {
    let mut textarea = TextArea::from(["lorem ipsum dolor sit amet consectetur adipiscing elit"]);
    textarea.set_wrap_mode(WrapMode::Word);
    let lines = render_lines(&textarea, 12, 6);
    assert_eq!(
        lines,
        vec![
            "lorem ipsum ".to_string(),
            "dolor sit   ".to_string(),
            "amet        ".to_string(),
            "consectetur ".to_string(),
            "adipiscing  ".to_string(),
            "elit        ".to_string(),
        ]
    );
}

#[test]
fn glyph_mode_splits_long_token() {
    let mut textarea = TextArea::from(["0123456789abcdefghijklmnopqrstuvwxyz"]);
    textarea.set_wrap_mode(WrapMode::Glyph);
    let lines = render_lines(&textarea, 10, 4);
    assert_eq!(
        lines,
        vec![
            "0123456789".to_string(),
            "abcdefghij".to_string(),
            "klmnopqrst".to_string(),
            "uvwxyz    ".to_string(),
        ]
    );
}

#[test]
fn word_and_word_or_glyph_differ_for_long_words() {
    let text = "alpha supercalifragilisticexpialidocious omega";

    let mut word = TextArea::from([text]);
    word.set_wrap_mode(WrapMode::Word);
    let word_lines = render_lines(&word, 10, 4);
    assert_eq!(
        word_lines,
        vec![
            "alpha     ".to_string(),
            "supercalif".to_string(),
            "omega     ".to_string(),
            "          ".to_string(),
        ]
    );

    let mut word_or_glyph = TextArea::from([text]);
    word_or_glyph.set_wrap_mode(WrapMode::WordOrGlyph);
    let word_or_glyph_lines = render_lines(&word_or_glyph, 10, 6);
    assert_eq!(
        word_or_glyph_lines,
        vec![
            "alpha     ".to_string(),
            "supercalif".to_string(),
            "ragilistic".to_string(),
            "expialidoc".to_string(),
            "ious      ".to_string(),
            "omega     ".to_string(),
        ]
    );
}

#[test]
fn wrapped_mode_line_numbers_on_continuation_rows() {
    let mut textarea = TextArea::from(["abcdefghijk", "xy"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    textarea.set_line_number_style(Style::default());

    let lines = render_lines(&textarea, 8, 4);
    assert_eq!(
        lines,
        vec![
            " 1 abcde".to_string(),
            "   fghij".to_string(),
            "   k    ".to_string(),
            " 2 xy   ".to_string(),
        ]
    );
}

#[test]
fn wrapped_mode_handles_tiny_width() {
    let mut textarea = TextArea::from(["abcd"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);

    let lines = render_lines(&textarea, 1, 4);
    assert_eq!(
        lines,
        vec![
            "a".to_string(),
            "b".to_string(),
            "c".to_string(),
            "d".to_string(),
        ]
    );
}

#[test]
fn wrapped_mode_preserves_empty_logical_lines() {
    let mut textarea = TextArea::from(["ab", "", "cd"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);

    let lines = render_lines(&textarea, 2, 3);
    assert_eq!(
        lines,
        vec!["ab".to_string(), "  ".to_string(), "cd".to_string()]
    );
}

#[test]
fn glyph_mode_combining_grapheme_renders_in_two_rows() {
    let mut textarea = TextArea::from(["e\u{301}x"]);
    textarea.set_wrap_mode(WrapMode::Glyph);

    let lines = render_lines(&textarea, 1, 2);
    assert_eq!(lines, vec!["e".to_string(), "x".to_string()]);
}

#[test]
fn wrapped_mode_scrolls_to_cursor_visual_row() {
    let mut textarea = TextArea::from(["abcdefghijklmnopqrstuvwxyz"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    textarea.move_cursor(CursorMove::End);

    let lines = render_lines(&textarea, 5, 2);
    assert_eq!(lines, vec!["uvwxy".to_string(), "z    ".to_string()]);
}

#[test]
fn wrapped_mode_with_tab_does_not_hide_following_text() {
    let mut textarea = TextArea::from(["\tX"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    let lines = render_lines(&textarea, 2, 2);
    assert_eq!(lines, vec!["  ".to_string(), "X ".to_string()]);
}

#[test]
fn cursor_line_style_applies_to_wrapped_continuation_rows() {
    let mut textarea = TextArea::from(["abcdefghij"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    let style = Style::default().bg(Color::Red);
    textarea.set_cursor_line_style(style);

    let buf = render_buffer(&textarea, 5, 2);
    assert_eq!(buf[(1, 1)].style().bg, style.bg);
}

#[test]
fn selection_does_not_extend_with_synthetic_space_on_wrap_boundary() {
    let mut textarea = TextArea::from(["hello world again"]);
    textarea.set_wrap_mode(WrapMode::Word);
    textarea.set_cursor_line_style(Style::default());
    let select_style = Style::default().bg(Color::Blue);
    textarea.set_selection_style(select_style);
    textarea.start_selection();
    textarea.move_cursor(CursorMove::End);

    let buf = render_buffer(&textarea, 10, 3);
    assert_eq!(buf[(5, 0)].style().bg, select_style.bg);
    assert_ne!(buf[(6, 0)].style().bg, select_style.bg);
}

fn render(textarea: &TextArea<'_>, width: u16, height: u16) {
    let area = Rect {
        x: 0,
        y: 0,
        width,
        height,
    };
    let mut buf = Buffer::empty(area);
    textarea.render(area, &mut buf);
}

#[test]
fn wrapped_cursor_down_moves_within_same_logical_line() {
    let mut textarea = TextArea::from(["abcdefghij"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    render(&textarea, 5, 4);

    assert_eq!(textarea.cursor(), (0, 0));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (0, 5));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (0, 5));
}

#[test]
fn wrapped_cursor_up_moves_within_same_logical_line() {
    let mut textarea = TextArea::from(["abcdefghij"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    render(&textarea, 5, 4);

    textarea.move_cursor(CursorMove::End);
    assert_eq!(textarea.cursor(), (0, 10));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 4));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 4));
}

#[test]
fn wrapped_cursor_down_crosses_logical_line_boundary() {
    let mut textarea = TextArea::from(["abcdefghij", "xy"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    render(&textarea, 5, 4);

    assert_eq!(textarea.cursor(), (0, 0));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (0, 5));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (1, 0));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (1, 0));
}

#[test]
fn wrapped_cursor_up_crosses_logical_line_boundary() {
    let mut textarea = TextArea::from(["abcdefghij", "xy"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    render(&textarea, 5, 4);

    textarea.move_cursor(CursorMove::Jump(1, 0));
    assert_eq!(textarea.cursor(), (1, 0));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 5));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 0));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 0));
}

#[test]
fn wrapped_cursor_column_preserved_across_visual_lines() {
    let mut textarea = TextArea::from(["abcdefghij"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    render(&textarea, 5, 4);

    textarea.move_cursor(CursorMove::Jump(0, 2));
    assert_eq!(textarea.cursor(), (0, 2));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (0, 7));
}

#[test]
fn wrapped_cursor_column_clamped_to_shorter_visual_line() {
    let mut textarea = TextArea::from(["abcdefgh", "xy"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    render(&textarea, 5, 4);

    textarea.move_cursor(CursorMove::Jump(0, 4));
    assert_eq!(textarea.cursor(), (0, 4));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (0, 8));
}

#[test]
fn wrapped_cursor_down_preserves_visual_column_for_mixed_width_same_logical_line() {
    let mut textarea = TextArea::from(["a中bcde"]);
    textarea.set_wrap_mode(WrapMode::Glyph);
    render(&textarea, 4, 4);

    // After `a中`, the data column is 2 but the visual column is 3.
    textarea.move_cursor(CursorMove::Jump(0, 2));
    assert_eq!(textarea.cursor(), (0, 2));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (0, 6));
}

#[test]
fn wrapped_cursor_up_preserves_visual_column_for_mixed_width_same_logical_line() {
    let mut textarea = TextArea::from(["a中bcde"]);
    textarea.set_wrap_mode(WrapMode::Glyph);
    render(&textarea, 4, 4);

    textarea.move_cursor(CursorMove::Jump(0, 6));
    assert_eq!(textarea.cursor(), (0, 6));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 2));
}

#[test]
fn wrapped_cursor_down_preserves_visual_column_when_crossing_into_mixed_width_line() {
    let mut textarea = TextArea::from(["abcd", "a中bcde"]);
    textarea.set_wrap_mode(WrapMode::Glyph);
    render(&textarea, 4, 4);

    // Visual column 3 in ASCII should land at visual column 3 in the mixed-width row.
    textarea.move_cursor(CursorMove::Jump(0, 3));
    assert_eq!(textarea.cursor(), (0, 3));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (1, 2));
}

#[test]
fn wrapped_cursor_up_preserves_visual_column_when_crossing_out_of_mixed_width_line() {
    let mut textarea = TextArea::from(["abcd", "a中bcde"]);
    textarea.set_wrap_mode(WrapMode::Glyph);
    render(&textarea, 4, 4);

    textarea.move_cursor(CursorMove::Jump(1, 2));
    assert_eq!(textarea.cursor(), (1, 2));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 3));
}

#[test]
fn wrapped_cursor_down_up_with_word_wrap_mode() {
    let mut textarea = TextArea::from(["hello world"]);
    textarea.set_wrap_mode(WrapMode::Word);
    render(&textarea, 6, 4);

    assert_eq!(textarea.cursor(), (0, 0));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (0, 6));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 0));
}

#[test]
fn wrapped_cursor_no_wrap_short_lines_behave_normally() {
    let mut textarea = TextArea::from(["abc", "def", "ghi"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    render(&textarea, 10, 4);

    assert_eq!(textarea.cursor(), (0, 0));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (1, 0));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (2, 0));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (1, 0));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 0));
}

#[test]
fn wrapped_cursor_three_visual_lines_from_one_logical() {
    let mut textarea = TextArea::from(["abcdefghijklmno"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    render(&textarea, 5, 4);

    assert_eq!(textarea.cursor(), (0, 0));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (0, 5));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (0, 10));
    textarea.move_cursor(CursorMove::Down);
    assert_eq!(textarea.cursor(), (0, 10));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 5));
    textarea.move_cursor(CursorMove::Up);
    assert_eq!(textarea.cursor(), (0, 0));
}

#[test]
fn vertical_scroll_after_deleting_lines() {
    // Create a basic 6-line textarea and put the cursor at the end
    let mut textarea = TextArea::from(["1", "2", "3", "4", "5", "6"]);
    textarea.move_cursor(CursorMove::Bottom);
    textarea.move_cursor(CursorMove::End);

    // When rendering to a 3x4 viewport, the last 4 lines should be seen
    assert_eq!(render_lines(&textarea, 3, 4), ["3  ", "4  ", "5  ", "6  "]);

    // Delete the last 2 lines (a number and a newline on each line)
    for _ in 0..4 {
        textarea.delete_char();
    }

    // The viewport should now show the first 4 remaining lines
    assert_eq!(render_lines(&textarea, 3, 4), ["1  ", "2  ", "3  ", "4  "]);
}

#[test]
fn vertical_scroll_after_deleting_soft_wrapped_lines() {
    let mut textarea = TextArea::from(["aaaa", "bbbb", "cccc", "dddd", "eeee", "ffff"]);
    textarea.set_wrap_mode(WrapMode::Glyph);
    textarea.move_cursor(CursorMove::Bottom);
    textarea.move_cursor(CursorMove::End);

    assert_eq!(render_lines(&textarea, 3, 4), ["eee", "e  ", "fff", "f  "]);

    // Delete the final logical line and its preceding newline.
    for _ in 0..5 {
        textarea.delete_char();
    }

    assert_eq!(render_lines(&textarea, 3, 4), ["ddd", "d  ", "eee", "e  "]);
}

#[test]
fn visual_row_count_empty_content_is_one() {
    for mode in [
        WrapMode::None,
        WrapMode::Word,
        WrapMode::Glyph,
        WrapMode::WordOrGlyph,
    ] {
        let mut textarea = TextArea::default();
        textarea.set_wrap_mode(mode);
        assert_eq!(textarea.visual_row_count(), 1);
        assert_eq!(textarea.visual_row_count_at_width(0), 1);
        assert_eq!(textarea.visual_row_count_at_width(1), 1);
        assert_eq!(textarea.visual_row_count_at_width(80), 1);
    }
}

#[test]
fn visual_row_count_none_mode_counts_logical_lines() {
    let textarea = TextArea::from(["a very long line that would wrap", "second line", ""]);
    assert_eq!(textarea.wrap_mode(), WrapMode::None);
    assert_eq!(textarea.visual_row_count(), 3);
    assert_eq!(textarea.visual_row_count_at_width(4), 3);
    assert_eq!(textarea.visual_row_count_at_width(0), 3);
}

#[test]
fn visual_row_count_at_width_zero_counts_logical_lines() {
    let mut textarea = TextArea::from(["hello world", "again here"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    assert_eq!(textarea.visual_row_count_at_width(0), 2);
    // Not rendered yet, so there is no current width to wrap at.
    assert_eq!(textarea.visual_row_count(), 2);
}

#[test]
fn visual_row_count_word_wrap() {
    let mut textarea = TextArea::from(["hello world", "again here"]);
    textarea.set_wrap_mode(WrapMode::Word);
    assert_eq!(textarea.visual_row_count_at_width(6), 4);
    assert_eq!(textarea.visual_row_count_at_width(11), 2);
    assert_eq!(textarea.visual_row_count_at_width(80), 2);
}

#[test]
fn visual_row_count_word_mode_does_not_split_long_word() {
    let text = "alpha supercalifragilisticexpialidocious omega";

    let mut word = TextArea::from([text]);
    word.set_wrap_mode(WrapMode::Word);
    assert_eq!(word.visual_row_count_at_width(10), 3);

    let mut word_or_glyph = TextArea::from([text]);
    word_or_glyph.set_wrap_mode(WrapMode::WordOrGlyph);
    assert_eq!(word_or_glyph.visual_row_count_at_width(10), 6);
}

#[test]
fn visual_row_count_glyph_wrap_wide_and_combining_graphemes() {
    let mut textarea = TextArea::from(["ab犬猫"]);
    textarea.set_wrap_mode(WrapMode::Glyph);
    assert_eq!(textarea.visual_row_count_at_width(4), 2);
    assert_eq!(textarea.visual_row_count_at_width(6), 1);

    let mut textarea = TextArea::from(["e\u{301}x"]);
    textarea.set_wrap_mode(WrapMode::Glyph);
    assert_eq!(textarea.visual_row_count_at_width(1), 2);
    assert_eq!(textarea.visual_row_count_at_width(2), 1);
}

#[test]
fn visual_row_count_is_tab_aware() {
    let mut textarea = TextArea::from(["\tX"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    assert_eq!(textarea.visual_row_count_at_width(2), 2);
    assert_eq!(textarea.visual_row_count_at_width(8), 1);
}

#[test]
fn visual_row_count_preserves_empty_logical_lines() {
    let mut textarea = TextArea::from(["ab", "", "cd"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    assert_eq!(textarea.visual_row_count_at_width(2), 3);
    assert_eq!(textarea.visual_row_count_at_width(1), 5);
}

#[test]
fn visual_row_count_includes_line_number_gutter() {
    let mut textarea = TextArea::from(["abcdefghijk", "xy"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    // Without line numbers the full width is available for text.
    assert_eq!(textarea.visual_row_count_at_width(8), 3);

    textarea.set_line_number_style(Style::default());
    // The gutter (" 1 " / " 2 ") leaves 5 columns for text at width 8.
    assert_eq!(textarea.visual_row_count_at_width(8), 4);
    assert_eq!(textarea.visual_row_count_at_width(11), 3);
}

#[test]
fn visual_row_count_uses_mask_width() {
    let mut textarea = TextArea::from(["abcd"]);
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    textarea.set_mask_char('＊'); // full-width mask: 2 cells per char
    assert_eq!(textarea.visual_row_count_at_width(4), 2);
    assert_eq!(textarea.visual_row_count_at_width(8), 1);
}

// The row count a caller could previously only obtain by rendering into a
// throwaway buffer and probing `screen_to_data` until it clamps.
fn rendered_row_count(textarea: &TextArea<'_>, width: u16) -> usize {
    render(textarea, width, 40);
    let mut previous = textarea.screen_to_data(0, 0);
    for row in 1.. {
        let current = textarea.screen_to_data(row, 0);
        if current == previous {
            return row;
        }
        previous = current;
    }
    unreachable!()
}

#[test]
fn visual_row_count_matches_rendered_rows() {
    let cases: &[(&[&str], WrapMode)] = &[
        (&["hello world", "again here"], WrapMode::Word),
        (
            &["alpha supercalifragilisticexpialidocious omega"],
            WrapMode::Word,
        ),
        (
            &["alpha supercalifragilisticexpialidocious omega"],
            WrapMode::WordOrGlyph,
        ),
        (&["ab犬猫", "混合中文字符和ASCII"], WrapMode::Glyph),
        (&["\tX", "\t\tfoo bar baz"], WrapMode::WordOrGlyph),
        (&["ab", "", "cd"], WrapMode::WordOrGlyph),
        (&[""], WrapMode::Glyph),
        (
            &["lorem ipsum dolor sit amet consectetur adipiscing elit"],
            WrapMode::Word,
        ),
        (&["a very long line", "second"], WrapMode::None),
    ];

    for (lines, mode) in cases {
        for width in [1, 2, 4, 6, 10, 24] {
            let mut textarea = TextArea::from(lines.iter().copied());
            textarea.set_wrap_mode(*mode);
            // Query before any render, as a layout pass would.
            let counted = textarea.visual_row_count_at_width(width);
            assert_eq!(
                counted,
                rendered_row_count(&textarea, width),
                "lines={lines:?} mode={mode:?} width={width}"
            );
            // After rendering at that width, the current-width query agrees.
            assert_eq!(textarea.visual_row_count(), counted);
        }
    }
}

#[test]
fn visual_row_count_matches_rendered_rows_with_line_numbers() {
    for width in [4, 8, 11, 20] {
        let mut textarea = TextArea::from(["abcdefghijk", "xy", "hello world again"]);
        textarea.set_wrap_mode(WrapMode::WordOrGlyph);
        textarea.set_line_number_style(Style::default());
        let counted = textarea.visual_row_count_at_width(width);
        assert_eq!(
            counted,
            rendered_row_count(&textarea, width),
            "width={width}"
        );
        assert_eq!(textarea.visual_row_count(), counted);
    }
}

#[test]
fn visual_row_count_does_not_mutate_viewport_or_area() {
    let mut textarea: TextArea = (0..20)
        .map(|i| format!("line {i} with some text"))
        .collect();
    textarea.set_wrap_mode(WrapMode::WordOrGlyph);
    textarea.move_cursor(CursorMove::Bottom);

    let before = render_lines(&textarea, 10, 4);
    let offset = textarea.scroll_offset();
    let current = textarea.visual_row_count();
    assert!(current > 20);

    // Queries at other widths must not disturb scroll state or the
    // recorded area, unlike the render-into-a-scratch-buffer workaround.
    assert!(textarea.visual_row_count_at_width(40) < current);
    assert!(textarea.visual_row_count_at_width(5) > current);
    assert_eq!(textarea.scroll_offset(), offset);
    assert_eq!(textarea.visual_row_count(), current);
    assert_eq!(render_lines(&textarea, 10, 4), before);
}
