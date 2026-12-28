//! `.url` files: a few lines of text in the code page of the PC.
const SECTION: &[u8] = b"[internetshortcut]";

pub fn starts(file: &[u8]) -> Vec<String> {
    let url = section(file).and_then(|(from, to)| lines(&file[from..to]).find_map(|l| value(l, b"url=")));
    url.map(|u| String::from_utf8_lossy(u).trim().to_string()).into_iter().collect()
}

pub fn with_icon(file: &[u8], icon: &str) -> Option<Vec<u8>> {
    // Other letters would depend on the PC's code page.
    icon.is_ascii().then_some(())?;
    replace(file, format!("IconFile={icon}\r\nIconIndex=0\r\n").as_bytes())
}

pub fn without_ours(now: &[u8], ours: &[u8], before: &[u8]) -> Option<Vec<u8>> {
    if icon(now)? != icon(ours)? { return None; }
    replace(now, &icon(before)?)
}

/// The lines about the icon.
fn icon(file: &[u8]) -> Option<Vec<u8>> {
    let (from, to) = section(file)?;
    Some(lines(&file[from..to]).filter(|l| is_icon(l)).flat_map(|l| [l.trim_ascii_end(), b"\r\n"].concat()).collect())
}

fn replace(file: &[u8], icon: &[u8]) -> Option<Vec<u8>> {
    let (from, to) = section(file)?;
    let mut out = file[..from].to_vec();
    out.extend(icon);
    lines(&file[from..to]).filter(|l| !is_icon(l)).for_each(|l| out.extend(l));
    out.extend(&file[to..]);
    Some(out)
}

fn is_icon(line: &[u8]) -> bool {
    value(line, b"iconfile=").or(value(line, b"iconindex=")).is_some()
}

fn value<'a>(line: &'a [u8], name: &[u8]) -> Option<&'a [u8]> {
    (line.len() >= name.len() && line[..name.len()].eq_ignore_ascii_case(name)).then(|| &line[name.len()..])
}

fn lines(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    text.split_inclusive(|b| *b == b'\n')
}

/// Where the lines below the section's name begin and end.
fn section(file: &[u8]) -> Option<(usize, usize)> {
    let (mut at, mut from) = (0, None);
    for line in lines(file) {
        if from.is_some() && line.starts_with(b"[") { return Some((from?, at)); }
        at += line.len();
        if line.trim_ascii().eq_ignore_ascii_case(SECTION) && line.ends_with(b"\n") { from = Some(at); }
    }
    Some((from?, at))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GAME: &[u8] = b"[{000214A0-0000-0000-C000-000000000046}]\r\nProp3=19,0\r\n[InternetShortcut]\r\nIDList=\r\nIconIndex=0\r\nURL=steam://open/games\r\nIconFile=C:\\game.ico\r\n[Other]\r\nIconFile=x\r\n";

    #[test]
    fn changes_only_the_icon() {
        assert_eq!(starts(GAME), ["steam://open/games"]);
        let ours = with_icon(GAME, r"C:\pack.ico").unwrap();
        let text = String::from_utf8(ours.clone()).unwrap();
        assert!(text.contains("[InternetShortcut]\r\nIconFile=C:\\pack.ico\r\nIconIndex=0\r\nIDList=") && !text.contains("game.ico") && text.ends_with("IconFile=x\r\n"));
        assert_eq!(with_icon(GAME, "C:\\Zoë.ico"), None);
        assert_eq!(with_icon(b"nothing", "a.ico"), None);

        let edited = String::from_utf8(ours.clone()).unwrap().replace("open/games", "open/friends");
        let back = String::from_utf8(without_ours(edited.as_bytes(), &ours, GAME).unwrap()).unwrap();
        assert!(back.contains("open/friends") && back.contains("C:\\game.ico") && !back.contains("pack.ico"));
        let own = with_icon(GAME, "C:\\own.ico").unwrap();
        assert_eq!(without_ours(&own, &ours, GAME), None);
    }
}
