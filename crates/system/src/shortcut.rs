//! Shortcut files (`.lnk`) as bytes: which app they start, and a copy with
//! another icon. Going through Windows' own link objects would rewrite the
//! whole file, and then it could not be put back exactly.
//!
//! Microsoft publishes the format as [MS-SHLLINK]: a header, the target, up to
//! five strings, and blocks with extras.
const CLASS: [u8; 16] = [1, 0x14, 2, 0, 0, 0, 0, 0, 0xc0, 0, 0, 0, 0, 0, 0, 0x46];
const HEADER: usize = 0x4c;

const HAS_IDS: u32 = 1;
const HAS_INFO: u32 = 2;
/// Name, relative path, working folder, arguments, icon: in this order.
const STRINGS: [u32; 5] = [4, 8, 0x10, 0x20, 0x40];
const UNICODE: u32 = 0x80;
const HAS_ICON_BLOCK: u32 = 0x4000;
const RELATIVE: usize = 1;
const ARGUMENTS: usize = 3;
const ICON: usize = 4;

const TARGET_BLOCK: u32 = 0xa000_0001;
const ICON_BLOCK: u32 = 0xa000_0007;
const PROPERTIES_BLOCK: u32 = 0xa000_0009;
/// System.AppUserModel.ID is number 5 in this set.
const APP_USER_MODEL: [u8; 16] = [0x55, 0x28, 0x4c, 0x9f, 0x79, 0x9f, 0x39, 0x4b, 0xa8, 0xd0, 0xe1, 0xd4, 0x2d, 0xe1, 0xd5, 0xf3];

/// Programs that only start something else when they are given arguments.
const HELPERS: [&str; 10] = ["cmd.exe", "powershell.exe", "pwsh.exe", "wt.exe", "wsl.exe", "explorer.exe", "rundll32.exe", "wscript.exe", "update.exe", "mmc.exe"];

#[derive(Clone)]
struct Link<'a> {
    header: Vec<u8>,
    ids: &'a [u8],
    info: &'a [u8],
    strings: [Option<Vec<u8>>; 5],
    blocks: Vec<&'a [u8]>,
    /// The end mark and whatever follows it.
    end: &'a [u8],
}

/// The same shortcut with the picture in `icon`, an `.ico` file.
pub fn with_icon(file: &[u8], icon: &str) -> Option<Vec<u8>> {
    let mut link = Link::read(file)?;
    let text = if link.flags() & UNICODE != 0 { icon.encode_utf16().flat_map(u16::to_le_bytes).collect() } else { icon.is_ascii().then(|| icon.as_bytes().to_vec())? };
    link.strings[ICON] = Some(text);
    link.blocks.retain(|b| signature(b) != Some(ICON_BLOCK));
    link.header[56..60].fill(0);
    link.set_flags(link.flags() & !HAS_ICON_BLOCK);
    Some(link.write())
}

/// Whether this can be read as a shortcut at all.
pub fn is_whole(file: &[u8]) -> bool { Link::read(file).is_some() }

/// The file it takes its picture from, if that is not the target itself.
pub fn icon(file: &[u8]) -> Option<String> { Link::read(file)?.text(ICON) }

/// The same shortcut with the picture of whatever it starts.
pub fn without_icon(file: &[u8]) -> Option<Vec<u8>> {
    let mut link = Link::read(file)?;
    link.strings[ICON] = None;
    link.blocks.retain(|b| signature(b) != Some(ICON_BLOCK));
    link.header[56..60].fill(0);
    link.set_flags(link.flags() & !HAS_ICON_BLOCK);
    Some(link.write())
}

/// `now` with the icon of `before`, if it still has the one of `ours`.
pub fn without_ours(now: &[u8], ours: &[u8], before: &[u8]) -> Option<Vec<u8>> {
    let (mut now, ours, before) = (Link::read(now)?, Link::read(ours)?, Link::read(before)?);
    let same_text = (now.flags() ^ before.flags()) & UNICODE == 0;
    if now.strings[ICON] != ours.strings[ICON] || !same_text { return None; }
    now.strings[ICON] = before.strings[ICON].clone();
    now.header[56..60].copy_from_slice(&before.header[56..60]);
    now.set_flags(now.flags() & !HAS_ICON_BLOCK | before.flags() & HAS_ICON_BLOCK);
    now.blocks.retain(|b| signature(b) != Some(ICON_BLOCK));
    // At its old place, so an untouched file is byte for byte the old one.
    if let Some(at) = before.blocks.iter().position(|b| signature(b) == Some(ICON_BLOCK)) {
        now.blocks.insert(at.min(now.blocks.len()), before.blocks[at]);
    }
    Some(now.write())
}

/// The names of whatever it starts, for `winthemr_theme::iconpack`. Empty when
/// its own icon says more than any other could.
pub fn starts(file: &[u8]) -> Vec<String> {
    let Some(link) = Link::read(file) else { return vec![] };
    let arguments = link.text(ARGUMENTS).unwrap_or_default();
    let id = link.app_id();
    // A web app: started by a browser, but not a browser.
    if arguments.contains("--app") || id.as_ref().is_some_and(|i| i.contains("_crx_")) { return vec![]; }
    let target = link.info_path().or_else(|| link.target_block()).or_else(|| link.text(RELATIVE));
    let mut names: Vec<String> = id.into_iter().collect();
    let program = target.as_deref().map(file_name).unwrap_or_default();
    if !arguments.trim().is_empty() && HELPERS.contains(&program.as_str()) {
        let words = arguments.split(['"', ' ', '=']).filter(|w| { let w = w.to_lowercase(); w.ends_with(".exe") || w.starts_with("shell:") });
        names.extend(words.map(String::from));
        return names;
    }
    const FOLDER: u32 = 0x10;
    if link.number(24) & FOLDER != 0 {
        names.push(if ["documents", "downloads"].contains(&program.as_str()) { program } else { "folder".into() });
        return names;
    }
    names.extend(target);
    // Store apps have no path; their id is only in the list of shell items.
    names.extend(texts(link.ids).into_iter().filter(|t| t.contains('!')));
    names
}

fn file_name(path: &str) -> String {
    path.trim_end_matches('\\').rsplit('\\').next().unwrap_or(path).to_lowercase()
}

impl<'a> Link<'a> {
    fn read(file: &'a [u8]) -> Option<Self> {
        let mut rest = file;
        let header = take(&mut rest, HEADER)?;
        if u32_at(header, 0)? as usize != HEADER || header[4..20] != CLASS { return None; }
        let flags = u32_at(header, 20)?;
        let ids = if flags & HAS_IDS != 0 { let len = u16_at(rest, 0)? as usize + 2; take(&mut rest, len)? } else { &[] };
        let info = if flags & HAS_INFO != 0 { let len = u32_at(rest, 0)? as usize; take(&mut rest, len)? } else { &[] };
        let mut strings = [const { None }; 5];
        for (flag, string) in STRINGS.iter().zip(&mut strings) {
            if flags & flag == 0 { continue; }
            let len = u16::from_le_bytes(take(&mut rest, 2)?.try_into().ok()?) as usize;
            *string = Some(take(&mut rest, if flags & UNICODE != 0 { len * 2 } else { len })?.to_vec());
        }
        let mut blocks = vec![];
        while let Some(len) = u32_at(rest, 0).filter(|len| *len >= 4) { blocks.push(take(&mut rest, len as usize)?); }
        Some(Self { header: header.to_vec(), ids, info, strings, blocks, end: rest })
    }

    fn write(mut self) -> Vec<u8> {
        let present = STRINGS.iter().zip(&self.strings).filter(|(_, s)| s.is_some()).map(|(f, _)| f).sum::<u32>();
        self.set_flags(self.flags() & !STRINGS.iter().sum::<u32>() | present);
        let unit = if self.flags() & UNICODE != 0 { 2 } else { 1 };
        let mut out = [&self.header, self.ids, self.info].concat();
        for string in self.strings.iter().flatten() {
            out.extend(((string.len() / unit) as u16).to_le_bytes());
            out.extend(string);
        }
        out.extend(self.blocks.concat());
        out.extend(self.end);
        out
    }

    fn flags(&self) -> u32 { self.number(20) }
    fn set_flags(&mut self, flags: u32) { self.header[20..24].copy_from_slice(&flags.to_le_bytes()); }
    fn number(&self, at: usize) -> u32 { u32_at(&self.header, at).unwrap_or(0) }

    fn text(&self, string: usize) -> Option<String> {
        let bytes = self.strings[string].as_ref()?;
        Some(if self.flags() & UNICODE != 0 { utf16(bytes) } else { ansi(bytes) })
    }
    fn block(&self, wanted: u32) -> Option<&'a [u8]> {
        self.blocks.iter().find(|b| signature(b) == Some(wanted)).map(|b| &b[8..])
    }

    /// The full path, unless the target is a Store app or a network place.
    fn info_path(&self) -> Option<String> {
        let i = self.info;
        if u32_at(i, 8)? & 1 == 0 { return None; }
        let wide = u32_at(i, 4)? >= 0x24;
        let part = |ansi_at: usize, wide_at: usize| {
            if wide { Some(utf16(i.get(u32_at(i, wide_at)? as usize..)?)) } else { Some(ansi(i.get(u32_at(i, ansi_at)? as usize..)?)) }
        };
        Some(part(16, 28)? + &part(24, 32).unwrap_or_default()).filter(|p| !p.is_empty())
    }

    /// A path with variables such as %windir%.
    fn target_block(&self) -> Option<String> {
        self.block(TARGET_BLOCK)?.get(260..780).map(utf16).filter(|p| !p.is_empty())
    }

    fn app_id(&self) -> Option<String> {
        const TEXT: u16 = 0x1f;
        let mut sets = self.block(PROPERTIES_BLOCK)?;
        while let Some(len) = u32_at(sets, 0).filter(|len| *len >= 24) {
            let set = take(&mut sets, len as usize)?;
            if set[8..24] != APP_USER_MODEL { continue; }
            let mut values = &set[24..];
            while let Some(len) = u32_at(values, 0).filter(|len| *len >= 17) {
                let value = take(&mut values, len as usize)?;
                if u32_at(value, 4) == Some(5) && u16_at(value, 9) == Some(TEXT) { return Some(utf16(&value[17..])); }
            }
        }
        None
    }
}

fn take<'a>(rest: &mut &'a [u8], len: usize) -> Option<&'a [u8]> {
    let (taken, left) = rest.split_at_checked(len)?;
    *rest = left;
    Some(taken)
}
fn u16_at(b: &[u8], at: usize) -> Option<u16> { Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?)) }
fn u32_at(b: &[u8], at: usize) -> Option<u32> { Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?)) }
fn signature(block: &[u8]) -> Option<u32> { u32_at(block, 4) }

/// Up to the first zero.
fn utf16(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|u| *u != 0).collect();
    String::from_utf16_lossy(&units)
}
/// Program names are plain letters; the rest only has to stay different.
fn ansi(bytes: &[u8]) -> String {
    bytes.iter().take_while(|b| **b != 0).map(|b| *b as char).collect()
}

/// Every longer piece of plain UTF-16 text in there.
fn texts(bytes: &[u8]) -> Vec<String> {
    let mut found = vec![];
    for start in 0..2 {
        let mut run = String::new();
        for pair in bytes.get(start..).unwrap_or_default().chunks(2) {
            if pair.len() == 2 && pair[1] == 0 && (0x20..0x7f).contains(&pair[0]) { run.push(pair[0] as char); continue; }
            if run.len() > 5 { found.push(std::mem::take(&mut run)); }
            run.clear();
        }
        if run.len() > 5 { found.push(run); }
    }
    found
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn wide(s: &str) -> Vec<u8> { s.encode_utf16().flat_map(u16::to_le_bytes).collect() }

    /// A small but complete link to `target`.
    pub(crate) fn link(target: &str, arguments: &str, id: &str) -> Vec<u8> {
        let mut file = vec![0u8; HEADER];
        file[0] = HEADER as u8;
        file[4..20].copy_from_slice(&CLASS);
        file[20..24].copy_from_slice(&(HAS_INFO | UNICODE | HAS_ICON_BLOCK | STRINGS[ARGUMENTS] | STRINGS[ICON]).to_le_bytes());
        file[56] = 7;
        let mut info: Vec<u8> = [0u32, 0x1c, 1, 0x1c, 0x1c, 0, 0x1c + target.len() as u32].iter().flat_map(|v| v.to_le_bytes()).collect();
        info.extend(target.as_bytes());
        info.extend([0, 0]);
        let len = info.len() as u32;
        info[..4].copy_from_slice(&len.to_le_bytes());
        file.extend(info);
        for text in [arguments, "old.dll"] {
            file.extend((text.len() as u16).to_le_bytes());
            file.extend(wide(text));
        }
        let mut block = |kind: u32, data: &[u8]| {
            file.extend((data.len() as u32 + 8).to_le_bytes());
            file.extend(kind.to_le_bytes());
            file.extend(data);
        };
        block(ICON_BLOCK, &[9; 780]);
        let text = [wide(id), vec![0, 0]].concat();
        let mut value = (17 + text.len() as u32).to_le_bytes().to_vec();
        value.extend(5u32.to_le_bytes());
        value.extend([0, 0x1f, 0, 0, 0]);
        value.extend((id.len() as u32 + 1).to_le_bytes());
        value.extend(&text);
        let len = value.len() as u32;
        value[..4].copy_from_slice(&len.to_le_bytes());
        let set = [&(24 + len + 4).to_le_bytes()[..], b"1SPS", &APP_USER_MODEL, &value, &[0; 4]].concat();
        if !id.is_empty() { block(PROPERTIES_BLOCK, &[&set[..], &[0; 4]].concat()); }
        file.extend([0; 4]);
        file
    }

    #[test]
    fn reads_what_it_starts() {
        assert_eq!(starts(&link(r"C:\Apps\spotify.exe", "", "Spotify")), ["Spotify".to_string(), r"C:\Apps\spotify.exe".into()]);
        assert_eq!(starts(&link(r"C:\Discord\Update.exe", "--processStart Discord.exe", "")), ["Discord.exe"]);
        assert_eq!(starts(&link(r"C:\Windows\cmd.exe", "/k build", "")), Vec::<String>::new());
        assert_eq!(starts(&link(r"C:\chrome_proxy.exe", "--app-id=abc", "Chrome._crx_abc")), Vec::<String>::new());
        let mut folder = link(r"D:\Stuff\Downloads", "", "");
        folder[24] = 0x10;
        assert_eq!(starts(&folder), ["downloads"]);
        assert_eq!(texts(&[&[1, 2, 3][..], &wide("Vendor.App_abc!App"), &[0, 0]].concat()), ["Vendor.App_abc!App"]);
    }

    #[test]
    fn changes_only_the_icon() {
        let before = link(r"C:\a.exe", "-x", "Some.App");
        assert_eq!(Link::read(&before).unwrap().write(), before);
        let ours = with_icon(&before, r"C:\Zoë\pack.ico").unwrap();
        let read = Link::read(&ours).unwrap();
        assert_eq!((read.text(ICON).as_deref(), read.number(56), read.flags() & HAS_ICON_BLOCK), (Some(r"C:\Zoë\pack.ico"), 0, 0));
        assert_eq!((read.text(ARGUMENTS).as_deref(), read.app_id().as_deref(), read.blocks.len()), (Some("-x"), Some("Some.App"), 1));

        assert_eq!(without_ours(&ours, &ours, &before).unwrap(), before);
        assert_eq!(icon(&ours).as_deref(), Some(r"C:\Zoë\pack.ico"));
        let plain = without_icon(&ours).unwrap();
        assert!(icon(&plain).is_none() && is_whole(&plain) && starts(&plain) == starts(&before));
        assert!(!is_whole(&[]) && !is_whole(&vec![0; before.len()]) && !is_whole(&before[..before.len() / 2]));

        // Windows notes a moved target in the file; only the icon goes back.
        let mut touched = ours.clone();
        touched[28] = 42;
        let back = without_ours(&touched, &ours, &before).unwrap();
        let read = Link::read(&back).unwrap();
        assert_eq!((read.text(ICON).as_deref(), read.number(56), read.header[28], read.blocks.len()), (Some("old.dll"), 7, 42, 2));
        assert_eq!(without_ours(&with_icon(&before, "C:\\own.ico").unwrap(), &ours, &before), None);
    }

    #[test]
    fn damaged_files_are_refused() {
        let good = link(r"C:\a.exe", "-x", "Some.App");
        for len in 0..good.len() - 4 {
            let _ = starts(&good[..len]);
            let _ = with_icon(&good[..len], "a.ico");
        }
        for at in 0..good.len() {
            let mut bad = good.clone();
            bad[at] = 0xff;
            let _ = starts(&bad);
            let _ = with_icon(&bad, "a.ico");
        }
    }
}
