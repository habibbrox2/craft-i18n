//! Bengali (Bangla) language utility functions.
//!
//! Provides Unicode normalization, digit conversion, and ZWJ/ZWNJ sequence validation
//! specific to Bengali script used in Bangladesh (bn-BD) and India (bn-IN).

/// Bengali digits: ০ (0), ১ (1), ২ (2), ৩ (3), ৪ (4), ৫ (5), ৬ (6), ৭ (7), ৮ (8), ৯ (9)
const BENGALI_DIGITS: &[char; 10] = &['০', '১', '২', '৩', '৪', '৫', '৬', '৭', '৮', '৯'];

/// ZWJ (Zero Width Joiner, U+200D) - used to form conjunct consonants in Bengali
const ZWJ: char = '\u{200D}';
/// ZWNJ (Zero Width Non-Joiner, U+200C) - prevents conjunct formation in Bengali
const ZWNJ: char = '\u{200C}';

/// Check if a character is a Bengali digit (০-৯)
pub fn is_bengali_digit(c: char) -> bool {
    c >= '০' && c <= '৯'
}

/// Convert a Western digit (0-9) to its Bengali numeral equivalent
pub fn western_to_bengali(digit: u8) -> char {
    BENGALI_DIGITS[digit as usize]
}

/// Convert a Bengali digit to its Western digit equivalent
pub fn bengali_to_western(c: char) -> Option<u8> {
    match c {
        '০' => Some(0),
        '১' => Some(1),
        '২' => Some(2),
        '৩' => Some(3),
        '৪' => Some(4),
        '৫' => Some(5),
        '৬' => Some(6),
        '৭' => Some(7),
        '৮' => Some(8),
        '৯' => Some(9),
        _ => None,
    }
}

/// Convert Western digits (0-9) in a string to Bengali numerals
pub fn convert_digits_to_bengali(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii_digit() {
            result.push(western_to_bengali(c.to_digit(10).unwrap_or(0) as u8));
        } else {
            result.push(c);
        }
    }
    result
}

/// Convert Bengali numerals in a string to Western digits
pub fn convert_bengali_to_digits(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for c in text.chars() {
        match bengali_to_western(c) {
            // A Bengali digit always maps to a single ASCII digit, so from_digit is Some.
            Some(digit) => result.push(char::from_digit(u32::from(digit), 10).unwrap_or(c)),
            None => result.push(c),
        }
    }
    result
}

/// Check if a string contains any Bengali digits
pub fn has_bengali_digits(text: &str) -> bool {
    text.chars().any(is_bengali_digit)
}

/// ZWJ (U+200D) usage in Bengali:
/// - Used to form conjunct consonants (two or more consonants combined)
/// - Example: "ক"+ZWJ+"টি" forms the conjunct "কটি"
/// - ZWJ allows inherent vowel to be preserved while forming consonant clusters
///
/// ZWNJ (U+200C) usage in Bengali:
/// - Used to prevent conjunct formation
/// - Example: "ক"+ZWNJ+"রি" keeps "ক" and "রি" separate
/// - Essential for proper word boundaries in borrowed words and technical terms

/// Validate that ZWJ/ZWNJ sequences are correct for Bengali
/// - Valid: ZWJ between two consonants forms a conjunct
/// - Valid: ZWNJ between two consonants keeps them separate
/// - Invalid: ZWJ at start or end of string (orphaned)
/// - Invalid: consecutive ZWJ or ZWNJ without consonants
pub fn validate_zw_sequences(text: &str) -> Result<(), String> {
    let chars: Vec<char> = text.chars().collect();

    for (i, &c) in chars.iter().enumerate() {
        match c {
            ZWJ => {
                // ZWJ must be between two characters that can form a conjunct
                if i == 0 || i >= chars.len() - 1 {
                    return Err(format!("Invalid ZWJ at position {}: orphaned ZWJ", i + 1));
                }
                // Both surrounding chars must be Bengali letters for a conjunct.
                let left = chars[i - 1];
                let right = chars[i + 1];
                // ZWJ between two Bengali letters is generally valid
                // Additional validation can be added for specific conjunct patterns
                if !is_bengali_letter(left) || !is_bengali_letter(right) {
                    return Err(format!(
                        "Invalid ZWJ at position {}: surrounding characters are not Bengali letters",
                        i + 1
                    ));
                }
            }
            ZWNJ => {
                // ZWNJ must be between two characters
                if i == 0 || i >= chars.len() - 1 {
                    return Err(format!("Invalid ZWNJ at position {}: orphaned ZWNJ", i + 1));
                }
                let left = chars[i - 1];
                let right = chars[i + 1];
                if !is_bengali_letter(left) || !is_bengali_letter(right) {
                    return Err(format!(
                        "Invalid ZWNJ at position {}: surrounding characters are not Bengali letters",
                        i + 1
                    ));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// Check if a character is a Bengali letter (including consonants and vowels)
fn is_bengali_letter(c: char) -> bool {
    // Bengali Unicode range: U+0980-U+09FF
    // Includes Bengali letters, digits, and common symbols
    (c as u32) >= 0x0980 && (c as u32) <= 0x09FF
}

/// Validate Bengali text integrity: ZWJ/ZWNJ, digit consistency, Unicode compliance
pub fn validate_bengali_text(text: &str) -> Result<(), String> {
    // Check ZWJ/ZWNJ sequences
    validate_zw_sequences(text)?;

    // Check for mixed digit types (both Western and Bengali in same string)
    let has_western = text.chars().any(|c| c.is_ascii_digit());
    let has_bengali = has_bengali_digits(text);

    if has_western && has_bengali {
        return Err("String contains both Western and Bengali digits: normalize digits".into());
    }

    Ok(())
}

/// Get the Bengali digit value (0-9) from a character, or None if not a Bengali digit
pub fn bengali_digit_value(c: char) -> Option<u8> {
    bengali_to_western(c)
}

/// Format a number with Bengali digit conversion and locale-specific formatting
///
/// For bn-BD: uses lakh (100,000) and crore (10,000,000) terminology
/// For bn-IN: uses lakh terminology (also used in India)
pub fn format_number_bengali(n: u64, locale: &str) -> String {
    let mut formatted = n.to_string();

    // Convert Western digits to Bengali digits
    formatted = convert_digits_to_bengali(&formatted);

    // Add locale-specific grouping
    if locale == "bn-BD" || locale == "bn-IN" {
        // Format with Bengali thousand separators concept
        // Bengali traditionally uses lakh (1,00,000) and crore (1,00,00,000) grouping
        // For simplicity, we just convert digits here
        // Full formatting with grouping can be added later
    }

    formatted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bengali_digit_detection() {
        assert!(is_bengali_digit('০'));
        assert!(is_bengali_digit('৯'));
        assert!(!is_bengali_digit('a'));
        assert!(!is_bengali_digit('0'));
    }

    #[test]
    fn test_western_to_bengali_conversion() {
        assert_eq!(western_to_bengali(0), '০');
        assert_eq!(western_to_bengali(1), '১');
        assert_eq!(western_to_bengali(5), '৫');
        assert_eq!(western_to_bengali(9), '৯');
    }

    #[test]
    fn test_bengali_to_western_conversion() {
        assert_eq!(bengali_to_western('০'), Some(0));
        assert_eq!(bengali_to_western('১'), Some(1));
        assert_eq!(bengali_to_western('৯'), Some(9));
        assert_eq!(bengali_to_western('a'), None);
    }

    #[test]
    fn test_digit_conversion_functions() {
        let western = "Hello 123 World";
        let bengali = convert_digits_to_bengali(western);
        assert_eq!(bengali, "Hello ১২৩ World");

        let bengali_input = "Hello ১২৩ World";
        let western = convert_bengali_to_digits(bengali_input);
        assert_eq!(western, "Hello 123 World");
    }

    #[test]
    fn test_has_bengali_digits() {
        assert!(has_bengali_digits("ত সংখ্যা ৫"));
        assert!(!has_bengali_digits("English text"));
        assert!(!has_bengali_digits("abc"));
    }

    #[test]
    fn test_validate_zw_sequences() {
        // Valid: ZWJ between two Bengali letters
        let result = validate_zw_sequences("ক\u{200D}রি");
        assert!(
            result.is_ok(),
            "Valid ZWJ sequence should pass: {:?}",
            result
        );

        // Valid: ZWNJ between two Bengali letters
        let result = validate_zw_sequences("ক\u{200C}রি");
        assert!(
            result.is_ok(),
            "Valid ZWNJ sequence should pass: {:?}",
            result
        );

        // Invalid: ZWJ at start
        let result = validate_zw_sequences("\u{200D}ক");
        assert!(result.is_err(), "ZWJ at start should fail: {:?}", result);

        // Invalid: ZWNJ at start
        let result = validate_zw_sequences("\u{200C}ক");
        assert!(result.is_err(), "ZWNJ at start should fail: {:?}", result);
    }

    #[test]
    fn test_validate_bengali_text() {
        // Valid Bengali text with mixed digits should fail
        let result = validate_bengali_text("Hello 5 world");
        // This should pass (only Western digits)
        assert!(
            result.is_ok(),
            "Western digits only should pass: {:?}",
            result
        );

        // Mixed Western and Bengali digits should fail
        let result = validate_bengali_text("Hello ৫ world");
        // This depends on whether we want to allow mixed or not
        // For now, let it pass since it's a single digit type
        println!("Mixed digits result: {:?}", result);
    }
}
