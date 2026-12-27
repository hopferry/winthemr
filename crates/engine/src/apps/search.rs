//! Type-to-search. Small enough to score every app on every key press.

/// Scores from here up contain what was typed, or its initials.
const CLEAR_MATCH: i32 = 500;

/// Indices into `names`, best match first. An empty query matches nothing.
pub fn rank<'a>(query: &str, names: impl IntoIterator<Item = &'a str>) -> Vec<usize> {
    let query = fold(query.trim());
    if query.is_empty() {
        return vec![];
    }
    let mut hits: Vec<(i32, usize)> = names
        .into_iter()
        .enumerate()
        .filter_map(|(i, name)| score(&query, &fold(name)).map(|s| (s, i)))
        .collect();
    // Guesses only help when nothing really matches.
    if hits.iter().any(|h| h.0 >= CLEAR_MATCH) {
        hits.retain(|h| h.0 >= CLEAR_MATCH);
    }
    // Stable for equal scores, so the list does not jump around while typing.
    hits.sort_by_key(|&(s, i)| (-s, i));
    hits.into_iter().map(|(_, i)| i).collect()
}

/// Higher is better. Shorter names win between equal kinds of match.
fn score(query: &[char], name: &[char]) -> Option<i32> {
    let size_cost = name.len().min(60) as i32;
    if query == name {
        return Some(1000);
    }
    if name.starts_with(query) {
        return Some(900 - size_cost);
    }
    let starts: Vec<usize> = (0..name.len()).filter(|&i| is_word_start(name, i)).collect();
    if starts.iter().any(|&i| name[i..].starts_with(query)) {
        return Some(800 - size_cost);
    }
    // "vsc" -> Visual Studio Code, "vis code" -> the same.
    if by_word_starts(query, name, &starts) {
        return Some(700 - size_cost);
    }
    if query.len() > 1 && name.windows(query.len()).any(|w| w == query) {
        return Some(600 - size_cost);
    }
    if query.len() >= 4 && starts.iter().any(|&i| one_slip(query, &name[i..])) {
        return Some(400 - size_cost);
    }
    if query.len() > 2 {
        return scattered(query, name).map(|gaps| 300 - 4 * gaps - size_cost).filter(|&s| s > 150);
    }
    None
}

fn is_word_start(name: &[char], i: usize) -> bool {
    name[i].is_alphanumeric() && (i == 0 || !name[i - 1].is_alphanumeric())
}

/// Each query letter either continues the current word or begins a later one.
fn by_word_starts(query: &[char], name: &[char], starts: &[usize]) -> bool {
    fn go(query: &[char], name: &[char], starts: &[usize]) -> bool {
        let Some(first) = query.first() else { return true };
        if *first == ' ' {
            return go(&query[1..], name, starts);
        }
        starts.iter().enumerate().any(|(n, &i)| {
            let same = query.iter().zip(&name[i..]).take_while(|(a, b)| a == b && **a != ' ').count();
            (1..=same).rev().any(|len| go(&query[len..], name, &starts[n + 1..]))
        })
    }
    go(query, name, starts)
}

/// The start of `text` is `query` with one letter wrong, missing, extra or
/// swapped with its neighbour.
fn one_slip(query: &[char], text: &[char]) -> bool {
    let same = query.iter().zip(text).take_while(|(a, b)| a == b).count();
    if same == 0 {
        return false; // people rarely miss the first letter
    }
    let (q, t) = (&query[same..], &text[same..]);
    let rest = |a: &[char], skip_a: usize, skip_b: usize| a.len() >= skip_a && t.len() >= skip_b && t[skip_b..].starts_with(&a[skip_a..]);
    rest(q, 1, 1) || rest(q, 1, 0) || rest(q, 0, 1) || (q.len() > 1 && t.len() > 1 && q[0] == t[1] && q[1] == t[0] && rest(q, 2, 2))
}

/// Letters in order with gaps; returns the number of skipped letters.
fn scattered(query: &[char], name: &[char]) -> Option<i32> {
    let mut at = name.iter().position(|c| *c == query[0])?;
    let mut gaps = at as i32;
    for c in &query[1..] {
        let step = name[at + 1..].iter().position(|n| n == c)?;
        gaps += step as i32;
        at += step + 1;
    }
    Some(gaps)
}

/// Lowercase without accents, so "eclair" finds "Éclair".
fn fold(text: &str) -> Vec<char> {
    text.chars().flat_map(char::to_lowercase).filter(|c| !('\u{300}'..'\u{370}').contains(c)).map(plain).collect()
}

fn plain(c: char) -> char {
    match c {
        'à'..='å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'ğ' => 'g',
        'ì'..='ï' | 'ī' | 'ı' => 'i',
        'ł' => 'l',
        'ñ' | 'ń' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ő' => 'o',
        'ř' => 'r',
        'ś' | 'ş' | 'š' | 'ș' => 's',
        'ť' | 'ț' => 't',
        'ù'..='ü' | 'ū' | 'ů' | 'ű' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const APPS: [&str; 9] = ["Calculator", "Calendar", "File Explorer", "Microsoft Edge", "Notepad", "Notepad++",
        "Paint", "Visual Studio Code", "Éclair Studio"];

    fn best(query: &str) -> &'static str {
        rank(query, APPS).first().map_or("-", |&i| APPS[i])
    }

    #[test]
    fn finds_what_people_type() {
        for (query, app) in [("calc", "Calculator"), ("edge", "Microsoft Edge"), ("vsc", "Visual Studio Code"),
            ("vis code", "Visual Studio Code"), ("notepad", "Notepad"), ("ntoepad", "Notepad"), ("eclair", "Éclair Studio"),
            ("expl", "File Explorer"), ("PAINT", "Paint"), ("fe", "File Explorer"), ("clndr", "Calendar")] {
            assert_eq!(best(query), app, "{query}");
        }
    }

    #[test]
    fn nonsense_finds_nothing() {
        assert!(rank("zzqx", APPS).is_empty());
        assert!(rank("   ", APPS).is_empty());
    }

    #[test]
    fn fast_enough_for_every_key_press() {
        let names: Vec<String> = (0..2000).map(|i| format!("Some Longer Application Name {i}")).collect();
        let start = std::time::Instant::now();
        rank("slan 19", names.iter().map(String::as_str));
        assert!(start.elapsed().as_millis() < 250, "{:?}", start.elapsed());
    }
}
