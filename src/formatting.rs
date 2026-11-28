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

/// URL path segment for a beer or brewery name: trimmed and lowercase, with
/// spaces, control characters and anything unsafe in a URL path or a
/// portable file name (`/ \ ? # % | : " < > *`) as `_`.
pub fn slug(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            // Spaces, URL syntax, and characters GitHub artifacts (and Windows
            // file systems) reject in file names: `" : < > | * ?`.
            ' ' | '/' | '\\' | '?' | '#' | '%' | '|' | ':' | '"' | '<' | '>' | '*' => '_',
            c if c.is_control() => '_',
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
        assert_eq!(slug("Brewers At Play | No. 7"), "brewers_at_play___no._7");
        assert_eq!(
            slug("The Dropper\nNeomexicanus\n"),
            "the_dropper_neomexicanus"
        );
        assert!(slug("a\"b:c<d>e*f")
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_'));
    }
}
