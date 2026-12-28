//! Serves theme files to the page as `http://wt.localhost/<root>/<reference>`.
//! They may come from strangers, so nothing here can run as a page.
use std::{fs::File, io::{Read, Seek, SeekFrom}};
use tauri::http::{header, Request, Response, StatusCode};
use winthemr_studio_core::store::Store;
use winthemr_theme::Asset;

/// Videos arrive in pieces of at most this size.
const CHUNK: u64 = 4 << 20;

pub fn serve(store: &Store, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    find(store, request).unwrap_or_else(|| Response::builder().status(StatusCode::NOT_FOUND).header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "http://tauri.localhost").body(vec![]).unwrap_or_default())
}

fn find(store: &Store, request: &Request<Vec<u8>>) -> Option<Response<Vec<u8>>> {
    let path = percent_encoding::percent_decode_str(request.uri().path().trim_start_matches('/')).decode_utf8().ok()?;
    let (root, reference) = path.split_once('/')?;
    let asset = store.asset(root, reference).ok()?;
    let kind = match asset.extension().as_str() {
        "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "webp" => "image/webp", "gif" => "image/gif", "bmp" => "image/bmp", "ico" | "cur" => "image/x-icon", "svg" => "image/svg+xml",
        "mp4" => "video/mp4", "webm" => "video/webm", "mkv" => "video/x-matroska", "wav" => "audio/wav", "ogg" => "audio/ogg", "mp3" => "audio/mpeg", "m4a" => "audio/mp4", "flac" => "audio/flac",
        "ttf" => "font/ttf", "otf" => "font/otf", "woff2" => "font/woff2", _ => return None,
    };
    let answer = Response::builder()
        .header(header::CONTENT_TYPE, kind).header(header::ACCEPT_RANGES, "bytes").header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "http://tauri.localhost")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff").header(header::CONTENT_SECURITY_POLICY, "default-src 'none'; style-src 'unsafe-inline'; sandbox");
    let size = match &asset { Asset::File(p) => p.metadata().ok()?.len(), Asset::Builtin { bytes, .. } => bytes.len() as u64 };
    let wanted = request.headers().get(header::RANGE).and_then(|r| r.to_str().ok()).and_then(|r| range(r, size));
    let (from, length) = wanted.unwrap_or((0, size));
    let mut body = Vec::with_capacity(length as usize);
    match asset {
        Asset::Builtin { bytes, .. } => body.extend_from_slice(bytes.get(from as usize..(from + length) as usize)?),
        Asset::File(p) => { let mut file = File::open(p).ok()?; file.seek(SeekFrom::Start(from)).ok()?; file.take(length).read_to_end(&mut body).ok()?; }
    }
    let answer = if wanted.is_some() { answer.status(StatusCode::PARTIAL_CONTENT).header(header::CONTENT_RANGE, format!("bytes {from}-{}/{size}", from + length - 1)) } else { answer };
    answer.header(header::CONTENT_LENGTH, body.len()).body(body).ok()
}

/// `bytes=a-b` as (start, length), cut to one piece.
fn range(text: &str, size: u64) -> Option<(u64, u64)> {
    let (from, to) = text.strip_prefix("bytes=")?.split(',').next()?.split_once('-')?;
    let (from, to) = if from.is_empty() { (size.checked_sub(to.parse().ok()?)?, size.checked_sub(1)?) } else { (from.parse().ok()?, to.parse().unwrap_or(u64::MAX).min(size.checked_sub(1)?)) };
    (from <= to).then(|| (from, (to - from + 1).min(CHUNK)))
}

#[cfg(test)]
mod tests {
    use super::range;
    #[test]
    fn ranges_stay_inside_the_file() {
        assert_eq!(range("bytes=0-", 100), Some((0, 100)));
        assert_eq!(range("bytes=10-19", 100), Some((10, 10)));
        assert_eq!(range("bytes=-20", 100), Some((80, 20)));
        assert_eq!(range("bytes=0-", 100 << 20), Some((0, 4 << 20)));
        for bad in ["bytes=100-", "bytes=9-3", "bytes=-200", "lines=0-1", "bytes=a-b", ""] { assert_eq!(range(bad, 100), None, "{bad}"); }
        assert_eq!(range("bytes=0-", 0), None);
    }
}
