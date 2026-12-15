// Golden helper for tigr_tar: writes archives with the Rust `tar` crate (0.4.46) and lists archives.
//
//   tar_golden write SPEC OUTDIR   writes rust-ustar.tar rust-gnu.tar rust-gnu.tar.gz (+ .expected listings)
//   tar_golden list ARCHIVE OUT    writes the canonical listing of a .tar or .tar.gz
use std::fs;
use std::io::{Read, Write};
use tar::{Archive, Builder, EntryType, Header};

struct Row {
    fmts: String,
    kind: String,
    name: String,
    link: String,
    uname: String,
    gname: String,
    mode: u32,
    uid: u64,
    gid: u64,
    mtime: i64,
    length: usize,
    seed: u64,
}

fn dash(s: &str) -> String {
    if s == "-" { String::new() } else { s.to_string() }
}

fn read_spec(path: &str) -> Vec<Row> {
    let text = fs::read_to_string(path).unwrap();
    let mut rows = Vec::new();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let p: Vec<&str> = line.split('\t').collect();
        rows.push(Row {
            fmts: p[0].to_string(),
            kind: p[1].to_string(),
            name: p[2].to_string(),
            mode: u32::from_str_radix(p[3], 8).unwrap(),
            uid: p[4].parse().unwrap(),
            gid: p[5].parse().unwrap(),
            uname: dash(p[6]),
            gname: dash(p[7]),
            mtime: p[8].parse().unwrap(),
            link: dash(p[9]),
            length: p[10].parse().unwrap(),
            seed: p[11].parse().unwrap(),
        });
    }
    rows
}

fn body(length: usize, seed: u64) -> Vec<u8> {
    (0..length as u64).map(|i| ((seed * 131 + i * 7 + (i >> 8) * 13) & 255) as u8).collect()
}

fn crc32(data: &[u8]) -> u32 {
    let mut c: u32 = 0xFFFF_FFFF;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
        }
    }
    !c
}

fn pax_value(pax: &Option<Vec<(String, String)>>, key: &str) -> Option<String> {
    pax.as_ref().and_then(|v| v.iter().find(|(k, _)| k == key).map(|(_, x)| x.clone()))
}

fn listing(reader: Box<dyn Read>) -> Vec<u8> {
    let mut archive = Archive::new(reader);
    let mut out: Vec<u8> = Vec::new();
    for entry in archive.entries().unwrap() {
        let mut entry = entry.unwrap();
        let mut pax: Option<Vec<(String, String)>> = None;
        if let Some(ext) = entry.pax_extensions().unwrap() {
            let mut v = Vec::new();
            for e in ext {
                let e = e.unwrap();
                v.push((e.key().unwrap().to_string(), e.value().unwrap().to_string()));
            }
            pax = Some(v);
        }
        let kind = entry.header().entry_type().as_byte();
        let name = entry.path_bytes().to_vec();
        let link = entry.link_name_bytes().map(|b| b.to_vec()).unwrap_or_default();
        let size = entry.size();
        let mode = entry.header().mode().unwrap();
        let uid = entry.header().uid().unwrap();
        let gid = entry.header().gid().unwrap();
        let uname = match pax_value(&pax, "uname") {
            Some(v) => v.into_bytes(),
            None => entry.header().username_bytes().map(|b| b.to_vec()).unwrap_or_default(),
        };
        let gname = match pax_value(&pax, "gname") {
            Some(v) => v.into_bytes(),
            None => entry.header().groupname_bytes().map(|b| b.to_vec()).unwrap_or_default(),
        };
        let mtime: i64 = match pax_value(&pax, "mtime") {
            Some(v) => {
                let whole = v.split('.').next().unwrap();
                whole.parse().unwrap()
            }
            None => entry.header().mtime().unwrap() as i64,
        };
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        out.push(kind);
        out.push(b'\t');
        out.extend_from_slice(&name);
        out.extend_from_slice(format!("\t{}\t{}\t{}\t{}\t", size, mode, uid, gid).as_bytes());
        out.extend_from_slice(&uname);
        out.push(b'\t');
        out.extend_from_slice(&gname);
        out.extend_from_slice(format!("\t{}\t", mtime).as_bytes());
        out.extend_from_slice(&link);
        out.extend_from_slice(format!("\t{:08x}\n", crc32(&data)).as_bytes());
    }
    out
}

fn list_file(path: &str) -> Vec<u8> {
    let raw = fs::read(path).unwrap();
    if raw.len() >= 2 && raw[0] == 0x1f && raw[1] == 0x8b {
        listing(Box::new(flate2::read::GzDecoder::new(std::io::Cursor::new(raw))))
    } else {
        listing(Box::new(std::io::Cursor::new(raw)))
    }
}

fn write_archive(rows: &[Row], letter: &str, gnu: bool) -> Vec<u8> {
    let mut builder = Builder::new(Vec::new());
    for r in rows {
        if !r.fmts.contains(letter) || r.mtime < 0 {
            continue;
        }
        let mut h = if gnu { Header::new_gnu() } else { Header::new_ustar() };
        h.set_mode(r.mode);
        h.set_uid(r.uid);
        h.set_gid(r.gid);
        h.set_mtime(r.mtime as u64);
        if !r.uname.is_empty() {
            h.set_username(&r.uname).unwrap();
        }
        if !r.gname.is_empty() {
            h.set_groupname(&r.gname).unwrap();
        }
        match r.kind.as_str() {
            "f" => {
                let data = body(r.length, r.seed);
                h.set_entry_type(EntryType::Regular);
                h.set_size(data.len() as u64);
                builder.append_data(&mut h, &r.name, &data[..]).unwrap();
            }
            "d" => {
                h.set_entry_type(EntryType::Directory);
                h.set_size(0);
                builder.append_data(&mut h, &r.name, &b""[..]).unwrap();
            }
            "s" => {
                h.set_entry_type(EntryType::Symlink);
                h.set_size(0);
                builder.append_link(&mut h, &r.name, &r.link).unwrap();
            }
            "h" => {
                h.set_entry_type(EntryType::Link);
                h.set_size(0);
                builder.append_link(&mut h, &r.name, &r.link).unwrap();
            }
            _ => panic!("bad kind"),
        }
    }
    builder.into_inner().unwrap()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() == 4 && a[1] == "list" {
        fs::write(&a[3], list_file(&a[2])).unwrap();
        return;
    }
    if a.len() == 4 && a[1] == "write" {
        let rows = read_spec(&a[2]);
        let dir = std::path::Path::new(&a[3]);
        fs::create_dir_all(dir).unwrap();
        let jobs: [(&str, &str, bool, bool); 3] = [
            ("rust-ustar.tar", "u", false, false),
            ("rust-gnu.tar", "g", true, false),
            ("rust-gnu.tar.gz", "g", true, true),
        ];
        for (name, letter, gnu, gz) in jobs {
            let mut data = write_archive(&rows, letter, gnu);
            if gz {
                let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
                enc.write_all(&data).unwrap();
                data = enc.finish().unwrap();
            }
            let p = dir.join(name);
            fs::write(&p, &data).unwrap();
            let mut exp = p.clone().into_os_string();
            exp.push(".expected");
            fs::write(exp, list_file(p.to_str().unwrap())).unwrap();
        }
        return;
    }
    eprintln!("usage: tar_golden write SPEC OUTDIR | list ARCHIVE OUT");
    std::process::exit(2);
}
