//! Grace's icon and version as a Windows resource file (`.res`), which `build.rs` hands the linker to put in
//! `Grace.exe` (the version: `version`). The icon is the repository's `assets/icon.ico`, the one Electron Grace's exe carries. GPUI's Windows backend loads icon 1 of the exe
//! for the window, its title bar and its taskbar button, and Explorer shows the exe's first icon.
//!
//! The file is what `rc.exe` makes of `1 ICON "icon.ico"`, written here so that the build needs no resource compiler
//! and no crate. An `.ico` is a directory of images: the `.res` holds each image as an `RT_ICON` resource, numbered
//! from 1, then the directory as the `RT_GROUP_ICON` resource 1, each entry naming its image by that number.

/// A resource's type: one image of an icon.
pub const RT_ICON: u16 = 3;
/// A resource's type: an icon's directory of images.
pub const RT_GROUP_ICON: u16 = 14;
/// A resource's type: the version.
pub const RT_VERSION: u16 = 16;
/// US English, the language `rc.exe` gives a resource by default.
const LANGUAGE: u16 = 0x0409;
/// The memory flags `rc.exe` writes: moveable and discardable, and pure for the directory.
const IMAGE_FLAGS: u16 = 0x1010;
const GROUP_FLAGS: u16 = 0x1030;
/// And for the version: moveable and pure.
const VERSION_FLAGS: u16 = 0x0030;

/// The `.res` file holding `ico` as icon 1, or what is wrong with `ico`.
pub fn icon(ico: &[u8]) -> Result<Vec<u8>, String> {
    let bytes = |at: usize, len: usize| {
        ico.get(at..at + len)
            .ok_or_else(|| format!("the icon file ends at byte {}, before byte {}", ico.len(), at + len))
    };
    let word = |at: usize| bytes(at, 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let dword = |at: usize| bytes(at, 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if word(0)? != 0 || word(2)? != 1 {
        return Err("not an icon file: its header is not 0, 1".into());
    }
    let count = word(4)?;
    if count == 0 {
        return Err("the icon file holds no image".into());
    }
    // the empty resource every .res file starts with
    let mut res = Vec::new();
    resource(&mut res, 0, 0, 0, 0, &[]);
    let mut group = Vec::with_capacity(6 + 14 * usize::from(count));
    group.extend_from_slice(&[0, 0, 1, 0]);
    group.extend_from_slice(&count.to_le_bytes());
    for i in 0..count {
        let id = i + 1;
        let entry = 6 + 16 * usize::from(i);
        let size = dword(entry + 8)?;
        let image = bytes(dword(entry + 12)? as usize, size as usize)?;
        resource(&mut res, RT_ICON, id, IMAGE_FLAGS, LANGUAGE, image);
        // the entry as the file has it, its image's offset in the file replaced by its number
        group.extend_from_slice(bytes(entry, 12)?);
        group.extend_from_slice(&id.to_le_bytes());
    }
    resource(&mut res, RT_GROUP_ICON, 1, GROUP_FLAGS, LANGUAGE, &group);
    Ok(res)
}

/// The version resource, 1, that `rc.exe` makes of a `VERSIONINFO` block: what Explorer's Details tab, Task Manager
/// and SignPath read (`.signpath/artifact-configuration.xml` requires the product name `Grace` and the product version
/// the release is tagged with). The text versions are `version` as `package.json` has it; the numbers are its major,
/// minor and patch, then 0. Returned without the empty resource `icon` starts with, to follow it in one `.res` file.
pub fn version(version: &str) -> Result<Vec<u8>, String> {
    let numbers: Vec<u16> = version
        .split('-')
        .next()
        .unwrap_or_default()
        .split('.')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|_| format!("{version:?} is not a version: X.Y.Z, each below 65536"))?;
    let [major, minor, patch] = numbers[..] else {
        return Err(format!("{version:?} is not a version: X.Y.Z, each below 65536"));
    };
    let (high, low) = (u32::from(major) << 16 | u32::from(minor), u32::from(patch) << 16);
    let mut fixed = Vec::with_capacity(52);
    // signature, structure version, file version, product version, flags mask, flags, VOS_NT_WINDOWS32, VFT_APP,
    // subtype, date
    for n in [
        0xfeef_04bd,
        0x0001_0000,
        high,
        low,
        high,
        low,
        0x3f,
        0,
        0x0004_0004,
        1,
        0,
        0,
        0u32,
    ] {
        fixed.extend_from_slice(&n.to_le_bytes());
    }
    let strings = [
        ("FileDescription", "Grace"),
        ("FileVersion", version),
        ("ProductName", "Grace"),
        ("ProductVersion", version),
    ]
    .map(|(key, value)| block(key, Value::Text(value), &[]));
    // US English, Unicode: the string table's own name
    let table = block("040904B0", Value::None, &strings);
    let translation = block("Translation", Value::Binary(&[0x09, 0x04, 0xb0, 0x04]), &[]);
    let children = [
        block("StringFileInfo", Value::None, &[table]),
        block("VarFileInfo", Value::None, &[translation]),
    ];
    let info = block("VS_VERSION_INFO", Value::Binary(&fixed), &children);
    let mut res = Vec::new();
    resource(&mut res, RT_VERSION, 1, VERSION_FLAGS, LANGUAGE, &info);
    Ok(res)
}

/// A version block's value: text (counted in UTF-16 units with its NUL), bytes, or none.
enum Value<'a> {
    Text(&'a str),
    Binary(&'a [u8]),
    None,
}

/// One block of a version resource: its length, its value's length and type, its key in UTF-16 with a NUL, then
/// its value and each child, each starting on 4 bytes. The length leaves out the padding after the last part.
fn block(key: &str, value: Value, children: &[Vec<u8>]) -> Vec<u8> {
    let (value_length, kind, bytes) = match value {
        Value::Text(text) => {
            let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
            (units.len(), 1u16, units.iter().flat_map(|u| u.to_le_bytes()).collect())
        }
        Value::Binary(bytes) => (bytes.len(), 0, bytes.to_vec()),
        Value::None => (0, 1, Vec::new()),
    };
    let mut b = vec![0, 0];
    b.extend_from_slice(&u16::try_from(value_length).expect("a short value").to_le_bytes());
    b.extend_from_slice(&kind.to_le_bytes());
    b.extend(key.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    for part in std::iter::once(&bytes).chain(children) {
        if !part.is_empty() {
            b.resize(b.len().next_multiple_of(4), 0);
            b.extend_from_slice(part);
        }
    }
    let length = u16::try_from(b.len()).expect("a version resource under 64 KB");
    b[..2].copy_from_slice(&length.to_le_bytes());
    b
}

/// Appends one resource with a numbered type and name: its 32-byte header, then its data padded to 4 bytes.
fn resource(res: &mut Vec<u8>, kind: u16, name: u16, flags: u16, language: u16, data: &[u8]) {
    let size = u32::try_from(data.len()).expect("an image under 4 GB");
    res.extend_from_slice(&size.to_le_bytes());
    res.extend_from_slice(&32u32.to_le_bytes());
    for id in [kind, name] {
        res.extend_from_slice(&0xffffu16.to_le_bytes());
        res.extend_from_slice(&id.to_le_bytes());
    }
    // DataVersion, then MemoryFlags and LanguageId, then Version and Characteristics
    res.extend_from_slice(&0u32.to_le_bytes());
    res.extend_from_slice(&flags.to_le_bytes());
    res.extend_from_slice(&language.to_le_bytes());
    res.extend_from_slice(&[0; 8]);
    res.extend_from_slice(data);
    res.resize(res.len().next_multiple_of(4), 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One resource read back: its type, name, flags, language and data.
    #[derive(Debug, PartialEq)]
    struct Entry {
        kind: u16,
        name: u16,
        flags: u16,
        language: u16,
        data: Vec<u8>,
    }

    fn read(res: &[u8]) -> Vec<Entry> {
        let word = |at: usize| u16::from_le_bytes([res[at], res[at + 1]]);
        let dword = |at: usize| u32::from_le_bytes([res[at], res[at + 1], res[at + 2], res[at + 3]]) as usize;
        let mut at = 0;
        let mut entries = Vec::new();
        while at < res.len() {
            assert_eq!(at % 4, 0, "each resource starts on 4 bytes");
            let (size, header) = (dword(at), dword(at + 4));
            assert_eq!(header, 32, "a numbered type and name make a 32-byte header");
            assert_eq!(
                (word(at + 8), word(at + 12)),
                (0xffff, 0xffff),
                "the type and the name are numbers"
            );
            entries.push(Entry {
                kind: word(at + 10),
                name: word(at + 14),
                flags: word(at + 20),
                language: word(at + 22),
                data: res[at + 32..at + 32 + size].to_vec(),
            });
            at = (at + 32 + size).next_multiple_of(4);
        }
        assert_eq!(at, res.len(), "the file ends with its last resource");
        entries
    }

    fn graces_icon() -> Vec<u8> {
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/icon.ico")).unwrap()
    }

    #[test]
    fn holds_each_image_of_graces_icon_then_its_directory_as_icon_1() {
        let ico = graces_icon();
        let entries = read(&icon(&ico).unwrap());
        let count = usize::from(u16::from_le_bytes([ico[4], ico[5]]));
        assert!(count > 1, "Grace's icon has an image for each size");
        assert_eq!(entries.len(), 1 + count + 1);
        assert_eq!(
            entries[0],
            Entry {
                kind: 0,
                name: 0,
                flags: 0,
                language: 0,
                data: vec![]
            },
            "a .res file starts with an empty resource"
        );
        let field = |at: usize| u32::from_le_bytes([ico[at], ico[at + 1], ico[at + 2], ico[at + 3]]) as usize;
        let mut group = ico[..6].to_vec();
        for i in 0..count {
            let entry = 6 + 16 * i;
            let (size, offset) = (field(entry + 8), field(entry + 12));
            let image = &entries[1 + i];
            assert_eq!((image.kind, image.name), (RT_ICON, i as u16 + 1));
            assert_eq!((image.flags, image.language), (0x1010, 0x0409));
            assert_eq!(
                image.data,
                ico[offset..offset + size],
                "image {} as the file holds it",
                i + 1
            );
            group.extend_from_slice(&ico[entry..entry + 12]);
            group.extend_from_slice(&(i as u16 + 1).to_le_bytes());
        }
        let directory = &entries[1 + count];
        assert_eq!(
            (directory.kind, directory.name),
            (RT_GROUP_ICON, 1),
            "the directory is icon 1"
        );
        assert_eq!((directory.flags, directory.language), (0x1030, 0x0409));
        assert_eq!(
            directory.data, group,
            "the file's directory, each image named by its number"
        );
    }

    /// One block of a version resource read back: its key, its type, its value and the blocks inside it.
    #[derive(Debug)]
    struct Block {
        key: String,
        text: bool,
        value: Vec<u8>,
        children: Vec<Block>,
    }

    impl Block {
        fn child(&self, key: &str) -> &Block {
            let found = self.children.iter().find(|c| c.key == key);
            found.unwrap_or_else(|| panic!("{} holds no {key}", self.key))
        }

        fn text(&self) -> String {
            assert!(self.text, "{} is not text", self.key);
            let units: Vec<u16> = self.value.chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            assert_eq!(units.last(), Some(&0), "{} ends with a NUL", self.key);
            String::from_utf16(&units[..units.len() - 1]).unwrap()
        }
    }

    /// Reads the block at the start of `data`, as Windows' `VerQueryValue` walks it: every part on 4 bytes from the
    /// resource's start, a text value's length counted in UTF-16 units with its NUL.
    fn block(data: &[u8]) -> Block {
        let word = |at: usize| usize::from(u16::from_le_bytes([data[at], data[at + 1]]));
        let (length, value_length, kind) = (word(0), word(2), word(4));
        assert!(kind <= 1, "a block is text or binary");
        let mut at = 6;
        let mut key = Vec::new();
        while word(at) != 0 {
            key.push(word(at) as u16);
            at += 2;
        }
        at = (at + 2).next_multiple_of(4);
        let size = if kind == 1 { value_length * 2 } else { value_length };
        let value = data[at..at + size].to_vec();
        at = (at + size).next_multiple_of(4);
        let mut children = Vec::new();
        while at < length {
            let child = block(&data[at..]);
            at = (at + word(at)).next_multiple_of(4);
            children.push(child);
        }
        assert!(at >= length && at < length + 4, "the children end with the block");
        Block {
            key: String::from_utf16(&key).unwrap(),
            text: kind == 1,
            value,
            children,
        }
    }

    fn dwords(value: &[u8]) -> Vec<u32> {
        value
            .chunks(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect()
    }

    /// The version resource of `res`, read back.
    fn version_info(res: &[u8]) -> Block {
        let entries = read(res);
        let found = entries.iter().find(|e| (e.kind, e.name) == (RT_VERSION, 1));
        let entry = found.expect("a version resource, number 1");
        assert_eq!((entry.flags, entry.language), (0x0030, 0x0409));
        let info = block(&entry.data);
        assert_eq!(info.key, "VS_VERSION_INFO");
        info
    }

    #[test]
    fn holds_the_product_name_and_version_signpath_reads() {
        let res = version("1.0.0-rc.9").unwrap();
        let info = version_info(&res);
        let fixed = dwords(&info.value);
        assert_eq!(fixed.len(), 13, "VS_FIXEDFILEINFO is 13 numbers");
        assert_eq!(
            &fixed[..2],
            [0xfeef_04bd, 0x0001_0000],
            "its signature and structure version"
        );
        assert_eq!(
            &fixed[2..6],
            [0x0001_0000, 0, 0x0001_0000, 0],
            "the file and product versions as 1.0.0.0"
        );
        assert_eq!(fixed[8], 0x0004_0004, "for Windows NT");
        assert_eq!(fixed[9], 1, "an application");
        let strings = info.child("StringFileInfo").child("040904B0");
        for (key, value) in [
            ("ProductName", "Grace"),
            ("ProductVersion", "1.0.0-rc.9"),
            ("FileDescription", "Grace"),
            ("FileVersion", "1.0.0-rc.9"),
        ] {
            assert_eq!(strings.child(key).text(), value, "{key}");
        }
        let translation = info.child("VarFileInfo").child("Translation");
        assert_eq!(translation.value, [0x09, 0x04, 0xb0, 0x04], "US English, Unicode");
    }

    #[test]
    fn numbers_a_version_by_its_major_minor_and_patch() {
        let fixed = dwords(&version_info(&version("12.3.45").unwrap()).value);
        assert_eq!(&fixed[2..6], [0x000c_0003, 0x002d_0000, 0x000c_0003, 0x002d_0000]);
        for wrong in ["1.0", "1.0.0.0", "1.x.0", "70000.0.0", ""] {
            assert!(version(wrong).unwrap_err().contains("not a version"), "{wrong}");
        }
    }

    /// What `build.rs` gave the linker: Grace's icon, then the version `package.json` names.
    #[cfg(target_env = "msvc")]
    #[test]
    fn the_build_gives_the_linker_the_icon_and_package_jsons_version() {
        let res = std::fs::read(concat!(env!("OUT_DIR"), "/grace.res")).unwrap();
        let entries = read(&res);
        assert!(
            entries.iter().any(|e| (e.kind, e.name) == (RT_GROUP_ICON, 1)),
            "the icon"
        );
        let info = version_info(&res);
        let strings = info.child("StringFileInfo").child("040904B0");
        assert_eq!(strings.child("ProductVersion").text(), env!("GRACE_VERSION"));
    }

    #[test]
    fn refuses_a_file_that_is_not_a_whole_icon() {
        let ico = graces_icon();
        assert!(icon(b"<svg/>").unwrap_err().contains("not an icon file"));
        assert!(icon(&[0, 0, 1, 0, 0, 0]).unwrap_err().contains("no image"));
        assert!(icon(&ico[..ico.len() - 1]).unwrap_err().contains("the icon file ends"));
    }
}
