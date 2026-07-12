fn clean_selector_text(text: &str) -> String {
    text.trim()
        .trim_end_matches(|c: char| matches!(c, '.' | '!' | '?' | ',' | ';' | ':'))
        .trim()
        .to_lowercase()
        .replace('-', " ")
}

fn small_number_word(n: u16) -> Option<&'static str> {
    match n {
        0 => Some("zero"),
        1 => Some("one"),
        2 => Some("two"),
        3 => Some("three"),
        4 => Some("four"),
        5 => Some("five"),
        6 => Some("six"),
        7 => Some("seven"),
        8 => Some("eight"),
        9 => Some("nine"),
        10 => Some("ten"),
        11 => Some("eleven"),
        12 => Some("twelve"),
        13 => Some("thirteen"),
        14 => Some("fourteen"),
        15 => Some("fifteen"),
        16 => Some("sixteen"),
        17 => Some("seventeen"),
        18 => Some("eighteen"),
        19 => Some("nineteen"),
        _ => None,
    }
}

fn tens_number_word(n: u16) -> Option<&'static str> {
    match n {
        20 => Some("twenty"),
        30 => Some("thirty"),
        40 => Some("forty"),
        50 => Some("fifty"),
        60 => Some("sixty"),
        70 => Some("seventy"),
        80 => Some("eighty"),
        90 => Some("ninety"),
        _ => None,
    }
}

fn number_to_words(n: u16) -> Option<String> {
    if let Some(word) = small_number_word(n) {
        return Some(word.to_string());
    }

    if let Some(word) = tens_number_word(n) {
        return Some(word.to_string());
    }

    if (21..=99).contains(&n) {
        let tens = n / 10 * 10;
        let ones = n % 10;
        return Some(format!(
            "{} {}",
            tens_number_word(tens)?,
            small_number_word(ones)?
        ));
    }

    None
}

fn words_to_number(text: &str) -> Option<u16> {
    match text {
        "zero" => Some(0),
        "one" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        "seven" => Some(7),
        "eight" => Some(8),
        "nine" => Some(9),
        "ten" => Some(10),
        "eleven" => Some(11),
        "twelve" => Some(12),
        "thirteen" => Some(13),
        "fourteen" => Some(14),
        "fifteen" => Some(15),
        "sixteen" => Some(16),
        "seventeen" => Some(17),
        "eighteen" => Some(18),
        "nineteen" => Some(19),
        "twenty" => Some(20),
        "thirty" => Some(30),
        "forty" => Some(40),
        "fifty" => Some(50),
        "sixty" => Some(60),
        "seventy" => Some(70),
        "eighty" => Some(80),
        "ninety" => Some(90),
        _ => {
            let parts: Vec<&str> = text.split_whitespace().collect();
            if parts.len() != 2 {
                return None;
            }

            let tens = words_to_number(parts[0])?;
            let ones = words_to_number(parts[1])?;
            if (20..=90).contains(&tens) && tens % 10 == 0 && (1..=9).contains(&ones) {
                Some(tens + ones)
            } else {
                None
            }
        }
    }
}

pub fn format_number_selector(text: &str) -> String {
    let clean = clean_selector_text(text);
    if clean.is_empty() {
        return clean;
    }

    if let Ok(number) = clean.parse::<u16>() {
        if number <= 99 {
            return number.to_string();
        }
    }

    if let Some(number) = words_to_number(&clean) {
        return number.to_string();
    }

    clean
}

pub fn format_number_selector_words(text: &str) -> String {
    let clean = clean_selector_text(text);
    if clean.is_empty() {
        return clean;
    }

    if let Ok(number) = clean.parse::<u16>() {
        if let Some(words) = number_to_words(number) {
            return words;
        }
    }

    if let Some(number) = words_to_number(&clean) {
        if let Some(words) = number_to_words(number) {
            return words;
        }
    }

    clean
}

pub fn looks_like_number_selector(text: &str) -> bool {
    let clean = clean_selector_text(text);
    clean.parse::<u16>().is_ok_and(|number| number <= 99) || words_to_number(&clean).is_some()
}

#[cfg(test)]
mod tests {
    use super::{format_number_selector, format_number_selector_words, looks_like_number_selector};

    #[test]
    fn preserves_digits_without_punctuation() {
        assert_eq!(format_number_selector("1."), "1");
        assert_eq!(format_number_selector("22?"), "22");
    }

    #[test]
    fn converts_spoken_numbers_to_digits() {
        assert_eq!(format_number_selector("One."), "1");
        assert_eq!(format_number_selector("Twenty-one!"), "21");
    }

    #[test]
    fn spells_out_numbers() {
        assert_eq!(format_number_selector_words("1."), "one");
        assert_eq!(format_number_selector_words("22?"), "twenty two");
        assert_eq!(format_number_selector_words("Twenty-one!"), "twenty one");
    }

    #[test]
    fn only_matches_numbers_in_supported_range() {
        assert!(looks_like_number_selector("ninety nine."));
        assert!(!looks_like_number_selector("one more thing"));
        assert!(!looks_like_number_selector("100"));
    }
}
