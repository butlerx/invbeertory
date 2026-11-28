use implicit_clone::unsync::IString;

pub mod brewer;
pub mod style;

pub fn capitalise(word: &str) -> IString {
    let mut chars = word.chars();
    match chars.next() {
        None => IString::default(),
        Some(f) => IString::from(f.to_uppercase().collect::<String>() + chars.as_str()),
    }
}

/// URL path segment for a beer or brewery name: lowercase, with spaces and
/// characters that are unsafe in a static file path (`/ \\ ? # %`) as `_`.
pub fn slug(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            ' ' | '/' | '\\' | '?' | '#' | '%' => '_',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::slug;

    #[test]
    fn slugs_are_safe_path_segments() {
        assert_eq!(slug("White Hag"), "white_hag");
        assert_eq!(slug("Member IPA?"), "member_ipa_");
        assert_eq!(slug("#3 Something Good 3"), "_3_something_good_3");
        assert_eq!(slug("Fractal Lab Nelson/Citra"), "fractal_lab_nelson_citra");
        assert_eq!(slug("Tæppefald"), "tæppefald");
    }
}
