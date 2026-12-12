//! Resources of a Windows PE file (`.msstyles`, `.dll`, `.exe`, `.icl` in PE
//! form) read in Rust — without `wrestool`/`7z`.
//!
//! Why our own reader: the Windows theme importers need the pictures inside a
//! visual style and the icon groups inside a library. `wrestool` (icoutils) is
//! missing from the base install almost everywhere, and `7z` refuses some
//! perfectly valid files: the `.msstyles` that Wine itself builds (11.x,
//! `aero.msstyles`) is rejected with "Cannot open the file as archive", so the
//! import of the very theme Wine ships ended with "no bitmap resources".
//!
//! Format: the PE/COFF specification (Microsoft, "PE Format", sections
//! "The .rsrc Section" and "Optional Header Data Directories"): the resource
//! directory is data directory #2; a three-level tree type → name → language,
//! leaves are `IMAGE_RESOURCE_DATA_ENTRY` with an RVA mapped to the file through
//! the section table. Every offset is checked: a damaged file gives an error
//! text, never a panic.

/// A resource identifier: a number or a name.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ResId {
    Id(u32),
    Name(String),
}

impl ResId {
    /// As a file name part: the name itself, a number in decimal.
    pub fn file_part(&self) -> String {
        match self {
            ResId::Id(n) => n.to_string(),
            ResId::Name(s) => s.clone(),
        }
    }
}

/// Standard resource types used here.
pub const RT_CURSOR: u32 = 1;
pub const RT_BITMAP: u32 = 2;
pub const RT_ICON: u32 = 3;
pub const RT_GROUP_CURSOR: u32 = 12;
pub const RT_GROUP_ICON: u32 = 14;

/// One resource leaf.
#[derive(Clone, Debug)]
pub struct Resource {
    pub kind: ResId,
    pub name: ResId,
    pub lang: u32,
    pub data: Vec<u8>,
}

/// Upper bounds against crafted files: entries per directory and leaves in total.
const MAX_ENTRIES: usize = 65_536;
const MAX_LEAVES: usize = 100_000;

fn u16_at(b: &[u8], o: usize) -> Option<u16> {
    b.get(o..o.checked_add(2)?)
        .map(|s| u16::from_le_bytes([s[0], s[1]]))
}

fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    b.get(o..o.checked_add(4)?)
        .map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

struct Section {
    va: u32,
    size: u32,
    raw_ptr: u32,
    raw_size: u32,
}

/// RVA → file offset through the section table.
fn rva_to_offset(sections: &[Section], rva: u32) -> Option<usize> {
    sections.iter().find_map(|s| {
        let span = s.size.max(s.raw_size);
        if rva >= s.va && rva < s.va.checked_add(span)? {
            let delta = rva - s.va;
            (delta < s.raw_size).then(|| (s.raw_ptr + delta) as usize)
        } else {
            None
        }
    })
}

/// Whether the bytes look like a PE image ("MZ" + "PE\0\0").
pub fn is_pe(data: &[u8]) -> bool {
    data.starts_with(b"MZ")
        && u32_at(data, 0x3C)
            .and_then(|o| data.get(o as usize..o as usize + 4))
            .is_some_and(|sig| sig == b"PE\0\0")
}

/// Every resource of a PE file.
pub fn read_resources(data: &[u8]) -> Result<Vec<Resource>, String> {
    if !data.starts_with(b"MZ") {
        return Err("not a Windows executable (no MZ header)".into());
    }
    let pe = u32_at(data, 0x3C).ok_or("truncated DOS header")? as usize;
    if data.get(pe..pe + 4) != Some(b"PE\0\0".as_slice()) {
        return Err("not a PE file (16-bit or damaged)".into());
    }
    let coff = pe + 4;
    let nsections = u16_at(data, coff + 2).ok_or("truncated COFF header")? as usize;
    let opt_size = u16_at(data, coff + 16).ok_or("truncated COFF header")? as usize;
    let opt = coff + 20;
    let magic = u16_at(data, opt).ok_or("truncated optional header")?;
    let dirs = match magic {
        0x10b => opt + 96,
        0x20b => opt + 112,
        _ => return Err(format!("unknown optional header magic {magic:#x}")),
    };
    let ndirs = u32_at(data, dirs - 4).ok_or("truncated optional header")?;
    if ndirs < 3 || dirs + 3 * 8 > opt + opt_size {
        return Ok(Vec::new()); // no resource directory
    }
    let rsrc_rva = u32_at(data, dirs + 16).ok_or("truncated data directory")?;
    let rsrc_size = u32_at(data, dirs + 20).ok_or("truncated data directory")?;
    if rsrc_rva == 0 || rsrc_size == 0 {
        return Ok(Vec::new());
    }
    let mut sections = Vec::new();
    let table = opt + opt_size;
    for i in 0..nsections.min(96) {
        let s = table + i * 40;
        sections.push(Section {
            size: u32_at(data, s + 8).ok_or("truncated section table")?,
            va: u32_at(data, s + 12).ok_or("truncated section table")?,
            raw_size: u32_at(data, s + 16).ok_or("truncated section table")?,
            raw_ptr: u32_at(data, s + 20).ok_or("truncated section table")?,
        });
    }
    let base = rva_to_offset(&sections, rsrc_rva).ok_or("resource section outside the file")?;
    let mut out = Vec::new();
    let mut path: Vec<ResId> = Vec::new();
    walk(data, &sections, base, 0, 0, &mut path, &mut out)?;
    Ok(out)
}

fn read_name(data: &[u8], base: usize, off: usize) -> Option<String> {
    let at = base.checked_add(off)?;
    let len = u16_at(data, at)? as usize;
    let bytes = data.get(at + 2..at + 2 + len * 2)?;
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    Some(String::from_utf16_lossy(&units))
}

fn walk(
    data: &[u8],
    sections: &[Section],
    base: usize,
    dir_off: usize,
    depth: usize,
    path: &mut Vec<ResId>,
    out: &mut Vec<Resource>,
) -> Result<(), String> {
    if depth > 2 {
        return Err("resource tree is deeper than three levels".into());
    }
    let dir = base + dir_off;
    let named = u16_at(data, dir + 12).ok_or("truncated resource directory")? as usize;
    let ids = u16_at(data, dir + 14).ok_or("truncated resource directory")? as usize;
    let count = named + ids;
    if count > MAX_ENTRIES {
        return Err("too many resource entries".into());
    }
    for i in 0..count {
        let e = dir + 16 + i * 8;
        let name_field = u32_at(data, e).ok_or("truncated resource entry")?;
        let target = u32_at(data, e + 4).ok_or("truncated resource entry")?;
        let id = if name_field & 0x8000_0000 != 0 {
            ResId::Name(
                read_name(data, base, (name_field & 0x7FFF_FFFF) as usize)
                    .ok_or("resource name outside the file")?,
            )
        } else {
            ResId::Id(name_field)
        };
        path.push(id);
        if target & 0x8000_0000 != 0 {
            let sub = (target & 0x7FFF_FFFF) as usize;
            // A subdirectory must lie further than its parent: no loops.
            if sub <= dir_off {
                path.pop();
                return Err("resource directory loop".into());
            }
            walk(data, sections, base, sub, depth + 1, path, out)?;
        } else if path.len() == 3 {
            let leaf = base + target as usize;
            let rva = u32_at(data, leaf).ok_or("truncated resource data entry")?;
            let size = u32_at(data, leaf + 4).ok_or("truncated resource data entry")? as usize;
            let at = rva_to_offset(sections, rva).ok_or("resource data outside the file")?;
            let bytes = data
                .get(at..at.checked_add(size).ok_or("resource size overflow")?)
                .ok_or("resource data runs past the end of the file")?;
            if out.len() >= MAX_LEAVES {
                return Err("too many resources".into());
            }
            let lang = match &path[2] {
                ResId::Id(n) => *n,
                ResId::Name(_) => 0,
            };
            out.push(Resource {
                kind: path[0].clone(),
                name: path[1].clone(),
                lang,
                data: bytes.to_vec(),
            });
        }
        path.pop();
    }
    Ok(())
}

/// An `RT_BITMAP` resource (a DIB without the file header) as a `.bmp` file.
/// `None` — not a DIB.
pub fn dib_to_bmp(dib: &[u8]) -> Option<Vec<u8>> {
    let header = u32_at(dib, 0)? as usize;
    if !(12..=124).contains(&header) || dib.len() < header {
        return None;
    }
    let (bits, colors_used, compression) = if header == 12 {
        (u16_at(dib, 10)? as u32, 0, 0)
    } else {
        (u16_at(dib, 14)? as u32, u32_at(dib, 32)?, u32_at(dib, 16)?)
    };
    let entry = if header == 12 { 3 } else { 4 };
    let palette = if bits <= 8 {
        let n = if colors_used == 0 {
            1u32 << bits
        } else {
            colors_used
        };
        n as usize * entry
    } else if header == 40 && (compression == 3 || compression == 6) {
        // BI_BITFIELDS / BI_ALPHABITFIELDS masks follow a v1 header.
        if compression == 3 {
            12
        } else {
            16
        }
    } else {
        colors_used as usize * entry
    };
    let pixels = 14 + header + palette;
    let total = 14 + dib.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(pixels as u32).to_le_bytes());
    out.extend_from_slice(dib);
    Some(out)
}

/// Icon groups (`RT_GROUP_ICON` + their `RT_ICON` images) as `.ico` files:
/// (group name, file bytes). A group whose images are missing is skipped.
pub fn icon_groups(resources: &[Resource]) -> Vec<(String, Vec<u8>)> {
    let image = |id: u32| {
        resources
            .iter()
            .find(|r| r.kind == ResId::Id(RT_ICON) && r.name == ResId::Id(id))
    };
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for g in resources
        .iter()
        .filter(|r| r.kind == ResId::Id(RT_GROUP_ICON))
    {
        let name = g.name.file_part();
        if out.iter().any(|(n, _)| *n == name) {
            continue; // another language of the same group
        }
        let Some(count) = u16_at(&g.data, 4) else {
            continue;
        };
        // GRPICONDIRENTRY: 14 bytes, the last two are the RT_ICON id.
        let mut entries: Vec<([u8; 12], &[u8])> = Vec::new();
        for i in 0..count as usize {
            let e = 6 + i * 14;
            let (Some(head), Some(id)) = (g.data.get(e..e + 12), u16_at(&g.data, e + 12)) else {
                break;
            };
            if let Some(img) = image(id as u32) {
                let mut h = [0u8; 12];
                h.copy_from_slice(head);
                entries.push((h, &img.data));
            }
        }
        if entries.is_empty() {
            continue;
        }
        let mut ico = Vec::new();
        ico.extend_from_slice(&[0, 0, 1, 0]);
        ico.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        let mut offset = 6 + 16 * entries.len();
        for (head, img) in &entries {
            ico.extend_from_slice(&head[..8]);
            ico.extend_from_slice(&(img.len() as u32).to_le_bytes());
            ico.extend_from_slice(&(offset as u32).to_le_bytes());
            offset += img.len();
        }
        for (_, img) in &entries {
            ico.extend_from_slice(img);
        }
        out.push((name, ico));
    }
    out
}

/// Pictures of a visual style: (file name, bytes). `RT_BITMAP` → `.bmp` (the
/// DIB gets its file header), the `IMAGE` type of Vista and later and any
/// other resource that already is a PNG → `.png`. Names keep the resource
/// name (`BLUE_WINDOW_CAPTION_BMP.bmp`), so the part classification sees them.
pub fn style_images(resources: &[Resource]) -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for r in resources {
        let stem = sanitize(&r.name.file_part());
        let (name, bytes) = if r.data.starts_with(b"\x89PNG\r\n\x1a\n") {
            (format!("{stem}.png"), r.data.clone())
        } else if r.kind == ResId::Id(RT_BITMAP) {
            match dib_to_bmp(&r.data) {
                Some(b) => (format!("{stem}.bmp"), b),
                None => continue,
            }
        } else {
            continue;
        };
        if out.iter().any(|(n, _)| *n == name) {
            continue; // another language of the same picture
        }
        out.push((name, bytes));
    }
    out
}

/// A resource name as a safe file name: no path separators, no control
/// characters, no leading dot.
fn sanitize(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c == '/' || c == '\\' || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let s = s.trim_start_matches('.').to_string();
    if s.is_empty() {
        "resource".into()
    } else {
        s
    }
}

/// Text resources of a visual style (`TEXTFILE`), decoded: (name, text).
/// `themes.ini` names the style (`DisplayName=`).
pub fn text_files(resources: &[Resource]) -> Vec<(String, String)> {
    resources
        .iter()
        .filter(|r| r.kind == ResId::Name("TEXTFILE".into()))
        .map(|r| (r.name.file_part(), crate::wincursor::decode_text(&r.data)))
        .collect()
}

#[cfg(test)]
pub(crate) mod testbytes {
    //! A minimal PE32+ builder for checks: one `.rsrc` section with the
    //! given (type, name, data) leaves, language 1033.
    use super::ResId;

    fn id_field(id: &ResId, strings: &mut Vec<u8>, strings_at: usize) -> u32 {
        match id {
            ResId::Id(n) => *n,
            ResId::Name(s) => {
                let off = strings_at + strings.len();
                let units: Vec<u16> = s.encode_utf16().collect();
                strings.extend_from_slice(&(units.len() as u16).to_le_bytes());
                for u in units {
                    strings.extend_from_slice(&u.to_le_bytes());
                }
                0x8000_0000 | off as u32
            }
        }
    }

    pub fn pe_with(leaves: &[(ResId, ResId, Vec<u8>)]) -> Vec<u8> {
        const RVA: usize = 0x1000;
        const FILE_AT: usize = 0x200;
        // Group by type, then by name; one language each.
        let mut types: Vec<(ResId, Vec<(ResId, Vec<u8>)>)> = Vec::new();
        for (t, n, d) in leaves {
            match types.iter_mut().find(|(k, _)| k == t) {
                Some((_, v)) => v.push((n.clone(), d.clone())),
                None => types.push((t.clone(), vec![(n.clone(), d.clone())])),
            }
        }
        // Layout: root dir, type dirs, name→lang dirs, data entries, strings, data.
        let root = 16 + 8 * types.len();
        let mut type_dirs = Vec::new();
        let mut off = root;
        for (_, names) in &types {
            type_dirs.push(off);
            off += 16 + 8 * names.len();
        }
        let mut lang_dirs = Vec::new();
        for (_, names) in &types {
            let mut v = Vec::new();
            for _ in names {
                v.push(off);
                off += 16 + 8;
            }
            lang_dirs.push(v);
        }
        let mut entries = Vec::new();
        for (_, names) in &types {
            let mut v = Vec::new();
            for _ in names {
                v.push(off);
                off += 16;
            }
            entries.push(v);
        }
        let strings_at = off;
        let mut strings = Vec::new();
        let type_fields: Vec<u32> = types
            .iter()
            .map(|(t, _)| id_field(t, &mut strings, strings_at))
            .collect();
        let name_fields: Vec<Vec<u32>> = types
            .iter()
            .map(|(_, ns)| {
                ns.iter()
                    .map(|(n, _)| id_field(n, &mut strings, strings_at))
                    .collect()
            })
            .collect();
        let mut data_at = strings_at + strings.len();
        data_at = (data_at + 7) & !7;
        let mut rsrc = vec![0u8; data_at];
        let dir = |rsrc: &mut Vec<u8>, at: usize, named: usize, ids: usize| {
            rsrc[at + 12..at + 14].copy_from_slice(&(named as u16).to_le_bytes());
            rsrc[at + 14..at + 16].copy_from_slice(&(ids as u16).to_le_bytes());
        };
        let put = |rsrc: &mut Vec<u8>, at: usize, a: u32, b: u32| {
            rsrc[at..at + 4].copy_from_slice(&a.to_le_bytes());
            rsrc[at + 4..at + 8].copy_from_slice(&b.to_le_bytes());
        };
        let named = |f: &u32| f & 0x8000_0000 != 0;
        dir(
            &mut rsrc,
            0,
            type_fields.iter().filter(|f| named(f)).count(),
            type_fields.iter().filter(|f| !named(f)).count(),
        );
        for (ti, (_, names)) in types.iter().enumerate() {
            put(
                &mut rsrc,
                16 + ti * 8,
                type_fields[ti],
                0x8000_0000 | type_dirs[ti] as u32,
            );
            let nf = &name_fields[ti];
            dir(
                &mut rsrc,
                type_dirs[ti],
                nf.iter().filter(|f| named(f)).count(),
                nf.iter().filter(|f| !named(f)).count(),
            );
            for (ni, (_, data)) in names.iter().enumerate() {
                put(
                    &mut rsrc,
                    type_dirs[ti] + 16 + ni * 8,
                    nf[ni],
                    0x8000_0000 | lang_dirs[ti][ni] as u32,
                );
                dir(&mut rsrc, lang_dirs[ti][ni], 0, 1);
                put(
                    &mut rsrc,
                    lang_dirs[ti][ni] + 16,
                    1033,
                    entries[ti][ni] as u32,
                );
                let at = rsrc.len();
                put(
                    &mut rsrc,
                    entries[ti][ni],
                    (RVA + at) as u32,
                    data.len() as u32,
                );
                rsrc.extend_from_slice(data);
                while rsrc.len() % 8 != 0 {
                    rsrc.push(0);
                }
            }
        }
        rsrc[strings_at..strings_at + strings.len()].copy_from_slice(&strings);

        let mut pe = vec![0u8; FILE_AT];
        pe[0..2].copy_from_slice(b"MZ");
        pe[0x3C..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        pe[0x40..0x44].copy_from_slice(b"PE\0\0");
        let coff = 0x44;
        pe[coff..coff + 2].copy_from_slice(&0x8664u16.to_le_bytes());
        pe[coff + 2..coff + 4].copy_from_slice(&1u16.to_le_bytes());
        let opt_size = 112 + 16 * 8;
        pe[coff + 16..coff + 18].copy_from_slice(&(opt_size as u16).to_le_bytes());
        let opt = coff + 20;
        pe[opt..opt + 2].copy_from_slice(&0x20bu16.to_le_bytes());
        pe[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes());
        let dirs = opt + 112;
        pe[dirs + 16..dirs + 20].copy_from_slice(&(RVA as u32).to_le_bytes());
        pe[dirs + 20..dirs + 24].copy_from_slice(&(rsrc.len() as u32).to_le_bytes());
        let sec = opt + opt_size;
        pe[sec..sec + 5].copy_from_slice(b".rsrc");
        pe[sec + 8..sec + 12].copy_from_slice(&(rsrc.len() as u32).to_le_bytes());
        pe[sec + 12..sec + 16].copy_from_slice(&(RVA as u32).to_le_bytes());
        pe[sec + 16..sec + 20].copy_from_slice(&(rsrc.len() as u32).to_le_bytes());
        pe[sec + 20..sec + 24].copy_from_slice(&(FILE_AT as u32).to_le_bytes());
        pe.extend_from_slice(&rsrc);
        pe
    }
}

#[cfg(test)]
mod tests {
    use super::testbytes::pe_with;
    use super::*;

    fn dib(w: u32, h: u32) -> Vec<u8> {
        let mut d = Vec::new();
        for v in [40u32, w, h] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        d.extend_from_slice(&1u16.to_le_bytes());
        d.extend_from_slice(&24u16.to_le_bytes());
        d.extend_from_slice(&[0u8; 24]);
        d.extend(std::iter::repeat_n(
            0x80u8,
            (w * 3).div_ceil(4) as usize * 4 * h as usize,
        ));
        d
    }

    #[test]
    fn reads_named_bitmaps_and_text() {
        let pe = pe_with(&[
            (
                ResId::Id(RT_BITMAP),
                ResId::Name("BLUE_CAPTION_BMP".into()),
                dib(4, 2),
            ),
            (
                ResId::Name("TEXTFILE".into()),
                ResId::Name("THEMES_INI".into()),
                b"DisplayName=Blue".to_vec(),
            ),
            (
                ResId::Name("IMAGE".into()),
                ResId::Id(7),
                b"\x89PNG\r\n\x1a\nrest".to_vec(),
            ),
        ]);
        assert!(is_pe(&pe));
        let res = read_resources(&pe).unwrap();
        assert_eq!(res.len(), 3);
        let imgs = style_images(&res);
        let names: Vec<&str> = imgs.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["BLUE_CAPTION_BMP.bmp", "7.png"]);
        let bmp = &imgs[0].1;
        assert_eq!(&bmp[..2], b"BM");
        // pixel data offset = 14 + 40, no palette for 24 bits
        assert_eq!(u32_at(bmp, 10), Some(54));
        assert_eq!(u32_at(bmp, 2), Some(bmp.len() as u32));
        assert_eq!(
            text_files(&res),
            [("THEMES_INI".to_string(), "DisplayName=Blue".to_string())]
        );
    }

    #[test]
    fn icon_groups_become_ico_files() {
        let img = dib(16, 32);
        let mut grp = vec![0, 0, 1, 0, 1, 0];
        grp.extend_from_slice(&[16, 16, 0, 0, 1, 0, 24, 0]);
        grp.extend_from_slice(&(img.len() as u32).to_le_bytes());
        grp.extend_from_slice(&5u16.to_le_bytes());
        let pe = pe_with(&[
            (ResId::Id(RT_ICON), ResId::Id(5), img.clone()),
            (
                ResId::Id(RT_GROUP_ICON),
                ResId::Name("COMPUTER".into()),
                grp,
            ),
        ]);
        let groups = icon_groups(&read_resources(&pe).unwrap());
        assert_eq!(groups.len(), 1);
        let (name, ico) = &groups[0];
        assert_eq!(name, "COMPUTER");
        assert_eq!(&ico[..6], &[0, 0, 1, 0, 1, 0]);
        assert_eq!(u32_at(ico, 18), Some(22)); // image right after the directory
        assert_eq!(&ico[22..], &img[..]);
        let parsed = crate::wincursor::parse_icondir(ico).unwrap();
        assert_eq!(parsed.len(), 1);
    }

    #[test]
    fn damaged_files_give_errors_not_panics() {
        let pe = pe_with(&[(ResId::Id(RT_BITMAP), ResId::Id(1), dib(4, 4))]);
        for cut in [0, 2, 0x3C, 0x50, 0x100, 0x210, pe.len() - 10] {
            let r = read_resources(&pe[..cut]);
            assert!(r.is_err() || r.as_ref().unwrap().is_empty(), "cut {cut}");
        }
        assert!(read_resources(b"MZ").is_err());
        assert!(read_resources(b"PK\x03\x04").is_err());
        // A directory pointing at itself is a loop, not a stack overflow.
        let mut looped = pe.clone();
        let root_entry = 0x200 + 16 + 4;
        looped[root_entry..root_entry + 4].copy_from_slice(&0x8000_0000u32.to_le_bytes());
        assert!(read_resources(&looped).is_err());
        assert!(dib_to_bmp(b"\x05\0\0\0").is_none());
    }
}
