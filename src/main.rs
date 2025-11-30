mod nt_dir;


use crate::nt_dir::NtDir;


fn main() {
    let dir = NtDir::open("\\")
        .expect("failed to open root directory");
    let entries = dir.get_entries();
    for entry in &entries {
        println!("{:?}", entry);
    }
}
