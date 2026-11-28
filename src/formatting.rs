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

/// URL path segment for a beer or brewery name: lowercase, with spaces,
/// control characters and anything unsafe in a URL path or a portable file
/// name (`/ \ ? # % | : " < > *`) as `_`. Runs of `_` collapse to one and
/// none lead or trail, so `Member IPA?` is `member_ipa`.
pub fn slug(text: &str) -> String {
    let mut slug = String::with_capacity(text.len());
    for c in text.to_lowercase().chars() {
        let c = match c {
            // Spaces, URL syntax, and characters GitHub artifacts (and Windows
            // file systems) reject in file names: `" : < > | * ?`.
            ' ' | '/' | '\\' | '?' | '#' | '%' | '|' | ':' | '"' | '<' | '>' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        };
        if c != '_' || !(slug.is_empty() || slug.ends_with('_')) {
            slug.push(c);
        }
    }
    let trimmed = slug.trim_end_matches('_').len();
    slug.truncate(trimmed);
    slug
}

/// "a" or "an" for the word that follows, by its first letter
/// ("an American IPA", "a Stout"). Good enough for beer styles.
pub fn article(next: &str) -> &'static str {
    match next
        .trim_start()
        .chars()
        .next()
        .map(|c| c.to_ascii_lowercase())
    {
        Some('a' | 'e' | 'i' | 'o' | 'u') => "an",
        _ => "a",
    }
}

#[cfg(test)]
mod tests {
    use super::{article, slug};

    #[test]
    fn articles() {
        assert_eq!(article("American IPA"), "an");
        assert_eq!(article("IPA"), "an");
        assert_eq!(article("Imperial Stout"), "an");
        assert_eq!(article("Stout"), "a");
        assert_eq!(article("Barrel Aged Porter"), "a");
        assert_eq!(article(""), "a");
    }

    #[test]
    fn slugs_are_safe_path_segments() {
        assert_eq!(slug("White Hag"), "white_hag");
        assert_eq!(slug("Member IPA?"), "member_ipa");
        assert_eq!(slug("#3 Something Good 3"), "3_something_good_3");
        assert_eq!(slug("Fractal Lab Nelson/Citra"), "fractal_lab_nelson_citra");
        assert_eq!(slug("Tæppefald"), "tæppefald");
        assert_eq!(slug("Brewers At Play | No. 7"), "brewers_at_play_no._7");
        assert_eq!(
            slug("Patrons Project 4.07 // Drew"),
            "patrons_project_4.07_drew"
        );
        assert_eq!(slug("  Double  Space  "), "double_space");
        assert_eq!(
            slug("The Dropper\nNeomexicanus\n"),
            "the_dropper_neomexicanus"
        );
        assert!(slug("a\"b:c<d>e*f")
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_'));
    }
}
