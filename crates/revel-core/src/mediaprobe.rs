//! Format d'une vidéo ou d'un son (fiche d'un média, D-222) : conteneur et codecs lus dans
//! l'en-tête du fichier, sans le décoder. MP4, MOV et M4A/M4V : boîtes `moov › trak › mdia ›
//! minf › stbl › stsd` (type de l'entrée de description) ; WebM et Matroska : éléments `CodecID`
//! de l'en-tête.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use revel_protocol::MediaFormat;

/// Boîte `moov` lue au plus (les plus grandes font quelques mégaoctets).
const MOOV_MAX: u64 = 64 << 20;
/// En-tête Matroska parcouru (pistes décrites au début du fichier).
const EBML_HEAD: usize = 1 << 20;

/// Format du média `file` ; `None` : conteneur non reconnu.
pub fn probe(file: &Path) -> Option<MediaFormat> {
    let mut f = std::fs::File::open(file).ok()?;
    let mut head = [0u8; 12];
    let n = f.read(&mut head).ok()?;
    if n >= 4 && head[..4] == [0x1A, 0x45, 0xDF, 0xA3] {
        let mut buf = Vec::with_capacity(EBML_HEAD);
        f.seek(SeekFrom::Start(0)).ok()?;
        f.take(EBML_HEAD as u64).read_to_end(&mut buf).ok()?;
        return Some(matroska(&buf));
    }
    if n >= 8 && &head[4..8] == b"ftyp" {
        let brand = String::from_utf8_lossy(&head[8..12.min(n)]).to_string();
        let moov = find_moov(&mut f)?;
        let (video, audio) = mp4_codecs(&moov);
        let ext = file
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        let container = if brand.starts_with("qt") || ext == "mov" {
            "QuickTime"
        } else {
            "MP4"
        };
        return Some(MediaFormat {
            container: container.into(),
            video,
            audio,
        });
    }
    None
}

/// Contenu de la boîte `moov` (parcours des boîtes de premier niveau, sans lire les données).
fn find_moov(f: &mut std::fs::File) -> Option<Vec<u8>> {
    let len = f.metadata().ok()?.len();
    let mut pos = 0u64;
    while pos + 8 <= len {
        f.seek(SeekFrom::Start(pos)).ok()?;
        let mut h = [0u8; 16];
        f.read_exact(&mut h[..8]).ok()?;
        let mut size = u64::from(u32::from_be_bytes([h[0], h[1], h[2], h[3]]));
        let mut header = 8;
        if size == 1 {
            f.read_exact(&mut h[8..16]).ok()?;
            size = u64::from_be_bytes(h[8..16].try_into().ok()?);
            header = 16;
        } else if size == 0 {
            size = len - pos;
        }
        if size < header {
            return None;
        }
        if &h[4..8] == b"moov" {
            if size > MOOV_MAX {
                return None;
            }
            let mut body = vec![0u8; (size - header) as usize];
            f.read_exact(&mut body).ok()?;
            return Some(body);
        }
        pos += size;
    }
    None
}

/// Boîtes filles de `data` : (type, contenu).
fn boxes(data: &[u8]) -> Vec<([u8; 4], &[u8])> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 8 <= data.len() {
        let size = u32::from_be_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]) as usize;
        let kind = [data[i + 4], data[i + 5], data[i + 6], data[i + 7]];
        let (start, end) = match size {
            0 => (i + 8, data.len()),
            1 => {
                if i + 16 > data.len() {
                    break;
                }
                let big = u64::from_be_bytes(data[i + 8..i + 16].try_into().unwrap_or_default());
                (i + 16, i.saturating_add(big as usize))
            }
            s => (i + 8, i.saturating_add(s)),
        };
        if end < start || end > data.len() {
            break;
        }
        out.push((kind, &data[start..end]));
        i = end;
    }
    out
}

fn child<'a>(data: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    boxes(data)
        .into_iter()
        .find(|(k, _)| k == kind)
        .map(|(_, d)| d)
}

/// Codecs vidéo et son des pistes de `moov`.
fn mp4_codecs(moov: &[u8]) -> (Option<String>, Option<String>) {
    let (mut video, mut audio) = (None, None);
    for (k, trak) in boxes(moov) {
        if &k != b"trak" {
            continue;
        }
        let Some(mdia) = child(trak, b"mdia") else {
            continue;
        };
        // `hdlr` : version et drapeaux (4), prédéfini (4), type de piste (4).
        let handler = child(mdia, b"hdlr")
            .filter(|h| h.len() >= 12)
            .map(|h| [h[8], h[9], h[10], h[11]]);
        let entry = child(mdia, b"minf")
            .and_then(|m| child(m, b"stbl"))
            .and_then(|s| child(s, b"stsd"))
            // `stsd` : version et drapeaux (4), nombre d'entrées (4), puis la première entrée.
            .filter(|s| s.len() >= 16)
            .map(|s| [s[12], s[13], s[14], s[15]]);
        let Some(entry) = entry else {
            continue;
        };
        match &handler {
            Some(h) if h == b"vide" && video.is_none() => video = video_name(&entry),
            Some(h) if h == b"soun" && audio.is_none() => audio = audio_name(&entry),
            _ => {}
        }
    }
    (video, audio)
}

fn video_name(fourcc: &[u8; 4]) -> Option<String> {
    let s = match fourcc {
        b"avc1" | b"avc3" => "H.264",
        b"hvc1" | b"hev1" => "HEVC",
        b"av01" => "AV1",
        b"vp09" => "VP9",
        b"vp08" => "VP8",
        b"mp4v" => "MPEG-4",
        b"apch" | b"apcn" | b"apcs" | b"apco" | b"ap4h" | b"ap4x" => "ProRes",
        b"jpeg" | b"mjpa" => "Motion JPEG",
        other => return Some(String::from_utf8_lossy(other).trim().to_string()),
    };
    Some(s.into())
}

fn audio_name(fourcc: &[u8; 4]) -> Option<String> {
    let s = match fourcc {
        b"mp4a" => "AAC",
        b"Opus" => "Opus",
        b"ac-3" => "AC-3",
        b"ec-3" => "E-AC-3",
        b"fLaC" => "FLAC",
        b".mp3" => "MP3",
        b"alac" => "ALAC",
        b"lpcm" | b"sowt" | b"twos" | b"in24" | b"in32" | b"fl32" => "PCM",
        other => return Some(String::from_utf8_lossy(other).trim().to_string()),
    };
    Some(s.into())
}

/// WebM ou Matroska : premiers `CodecID` vidéo (`V_…`) et son (`A_…`) de l'en-tête.
fn matroska(head: &[u8]) -> MediaFormat {
    let webm = find(head, b"webm").is_some_and(|i| i < 64);
    let mut video = None;
    let mut audio = None;
    let mut i = 0;
    // Élément CodecID : identifiant 0x86, taille codée sur un octet (0x80 | n), puis le texte.
    while i + 2 < head.len() {
        if head[i] == 0x86 && head[i + 1] & 0x80 != 0 {
            let n = usize::from(head[i + 1] & 0x7F);
            if let Some(t) = head.get(i + 2..i + 2 + n)
                && let Ok(id) = std::str::from_utf8(t)
            {
                let name = |m: &[(&str, &str)]| {
                    m.iter()
                        .find(|(p, _)| id.starts_with(p))
                        .map(|(_, n)| (*n).to_string())
                };
                if id.starts_with("V_") && video.is_none() {
                    video = name(&[
                        ("V_VP9", "VP9"),
                        ("V_VP8", "VP8"),
                        ("V_AV1", "AV1"),
                        ("V_MPEG4/ISO/AVC", "H.264"),
                        ("V_MPEGH/ISO/HEVC", "HEVC"),
                    ])
                    .or_else(|| Some(id.trim_start_matches("V_").to_string()));
                } else if id.starts_with("A_") && audio.is_none() {
                    audio = name(&[
                        ("A_OPUS", "Opus"),
                        ("A_VORBIS", "Vorbis"),
                        ("A_AAC", "AAC"),
                        ("A_FLAC", "FLAC"),
                        ("A_MPEG/L3", "MP3"),
                        ("A_AC3", "AC-3"),
                    ])
                    .or_else(|| Some(id.trim_start_matches("A_").to_string()));
                }
                i += 2 + n;
                continue;
            }
        }
        i += 1;
    }
    MediaFormat {
        container: if webm { "WebM" } else { "Matroska" }.into(),
        video,
        audio,
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bx(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut v = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend_from_slice(kind);
        v.extend_from_slice(body);
        v
    }

    fn trak(handler: &[u8; 4], entry: &[u8; 4]) -> Vec<u8> {
        let mut hdlr = vec![0u8; 8];
        hdlr.extend_from_slice(handler);
        hdlr.extend_from_slice(&[0; 12]);
        let mut stsd = vec![0, 0, 0, 0, 0, 0, 0, 1];
        stsd.extend_from_slice(&bx(entry, &[0; 8]));
        let stbl = bx(b"stbl", &bx(b"stsd", &stsd));
        let minf = bx(b"minf", &stbl);
        let mut mdia = bx(b"hdlr", &hdlr);
        mdia.extend(minf);
        bx(b"trak", &bx(b"mdia", &mdia))
    }

    #[test]
    fn mp4_et_webm_reconnus() {
        let d = tempfile::tempdir().unwrap();
        // MP4 : `ftyp`, données, puis `moov` à la fin (fichier non « faststart »).
        let mut f = bx(b"ftyp", b"isom\0\0\0\0isomavc1");
        f.extend(bx(b"mdat", &[7; 300]));
        let mut moov = bx(b"mvhd", &[0; 100]);
        moov.extend(trak(b"vide", b"avc1"));
        moov.extend(trak(b"soun", b"mp4a"));
        f.extend(bx(b"moov", &moov));
        let p = d.path().join("film.mp4");
        std::fs::write(&p, &f).unwrap();
        let m = probe(&p).unwrap();
        assert_eq!(
            (m.container.as_str(), m.video.as_deref(), m.audio.as_deref()),
            ("MP4", Some("H.264"), Some("AAC"))
        );
        // QuickTime : marque `qt  `, ProRes sans son.
        let mut q = bx(b"ftyp", b"qt  \0\0\0\0");
        q.extend(bx(b"moov", &trak(b"vide", b"apcn")));
        let p = d.path().join("plan.mov");
        std::fs::write(&p, &q).unwrap();
        let m = probe(&p).unwrap();
        assert_eq!(
            (m.container.as_str(), m.video.as_deref(), m.audio),
            ("QuickTime", Some("ProRes"), None)
        );
        // WebM : en-tête EBML, CodecID VP9 et Opus.
        let mut w = vec![0x1A, 0x45, 0xDF, 0xA3, 0x9F, 0x42, 0x82, 0x84];
        w.extend_from_slice(b"webm");
        w.extend_from_slice(&[0; 20]);
        w.extend_from_slice(&[0x86, 0x85]);
        w.extend_from_slice(b"V_VP9");
        w.extend_from_slice(&[0; 9]);
        w.extend_from_slice(&[0x86, 0x86]);
        w.extend_from_slice(b"A_OPUS");
        let p = d.path().join("boucle.webm");
        std::fs::write(&p, &w).unwrap();
        let m = probe(&p).unwrap();
        assert_eq!(
            (m.container.as_str(), m.video.as_deref(), m.audio.as_deref()),
            ("WebM", Some("VP9"), Some("Opus"))
        );
        // Fichier quelconque : non reconnu.
        let p = d.path().join("note.txt");
        std::fs::write(&p, b"bonjour tout le monde").unwrap();
        assert!(probe(&p).is_none());
    }
}
