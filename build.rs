use std::env;
use std::fs;
use std::path::PathBuf;

const ICON: &str = "site/assets/niron.ico";

// The MSVC linker accepts compiled .res files. Numeric type and name
// identifiers make every record header 32 bytes.
fn resource(output: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    output.extend((data.len() as u32).to_le_bytes());
    output.extend(32_u32.to_le_bytes());
    for value in [0xffff, kind, 0xffff, id] {
        output.extend(value.to_le_bytes());
    }
    output.extend([0; 16]); // Data version, flags, neutral language, version and characteristics.
    output.extend(data);
    output.resize(output.len().next_multiple_of(4), 0);
}

fn icon_resources(icon: &[u8]) -> Vec<u8> {
    assert_eq!(&icon[..4], &[0, 0, 1, 0], "expected a Windows ICO");
    let count = u16::from_le_bytes(icon[4..6].try_into().unwrap());
    assert!(count > 0, "expected at least one ICO frame");

    let mut output = Vec::new();
    let mut group = icon[..6].to_vec();
    resource(&mut output, 0, 0, &[]);
    for id in 1..=count {
        let entry = 6 + 16 * usize::from(id - 1);
        let directory = &icon[entry..entry + 16];
        let length = u32::from_le_bytes(directory[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(directory[12..].try_into().unwrap()) as usize;
        group.extend(&directory[..12]);
        group.extend(id.to_le_bytes());
        resource(&mut output, 3, id, &icon[offset..offset + length]); // RT_ICON
    }
    resource(&mut output, 14, 1, &group); // RT_GROUP_ICON
    output
}

fn main() {
    println!("cargo:rerun-if-changed={ICON}");
    if env::var("TARGET").as_deref() != Ok("x86_64-pc-windows-msvc") {
        return;
    }
    let icon = fs::read(ICON).expect("read the Niron icon");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    let resources = output.join("niron-icon.res");
    fs::write(&resources, icon_resources(&icon)).expect("write the compiled icon resource");
    println!("cargo:rustc-link-arg-bin=niron={}", resources.display());
}
