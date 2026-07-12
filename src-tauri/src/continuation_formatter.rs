pub fn format_continuation_text(text: &str) -> String {
    let mut result = text
        .trim()
        .trim_end_matches(|c: char| matches!(c, '.' | '!' | '?'))
        .trim_end()
        .to_string();

    if let Some((index, ch)) = result.char_indices().find(|(_, ch)| ch.is_alphabetic()) {
        let lower = ch.to_lowercase().to_string();
        result.replace_range(index..index + ch.len_utf8(), &lower);
    }

    if result.is_empty() {
        result
    } else {
        format!(" {}", result)
    }
}

#[cfg(test)]
mod tests {
    use super::format_continuation_text;

    #[test]
    fn lowercases_first_letter_and_strips_period() {
        assert_eq!(format_continuation_text("This is next."), " this is next");
    }

    #[test]
    fn strips_sentence_punctuation() {
        assert_eq!(format_continuation_text("Again?"), " again");
        assert_eq!(format_continuation_text("Now!"), " now");
    }

    #[test]
    fn keeps_interior_punctuation() {
        assert_eq!(format_continuation_text("Don't stop."), " don't stop");
    }

    #[test]
    fn does_not_add_sentence_punctuation() {
        assert_eq!(format_continuation_text("Keep going"), " keep going");
    }
}
