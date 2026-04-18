pub fn emit_scad(scad: impl AsRef<str>, fn_resolution: u32) {
    println!("$fn={};\n{}", fn_resolution, scad.as_ref());
}
