mod nt_dir;


use std::io::ErrorKind;
use std::sync::Arc;

use crate::nt_dir::NtDir;


#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum Children {
    Leaf,
    PermissionDenied,
    Branch(Vec<DirEntry>),
}


#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct DirEntry {
    pub name: String,
    pub type_name: String,
    pub children: Children,
}


fn collect_children(dir: Arc<NtDir>, entries: &mut Vec<DirEntry>) {
    let dir_entries = dir.get_entries();
    for entry_res in dir_entries {
        match entry_res {
            Ok(entry) => {
                let children = if entry.type_name == "SymbolicLink" {
                    // do not follow these, we might overflow the stack
                    Children::Leaf
                } else {
                    match entry.open_as_dir() {
                        Ok(as_dir) => {
                            let mut entry_children = Vec::new();
                            collect_children(as_dir, &mut entry_children);
                            Children::Branch(entry_children)
                        },
                        Err(e) if e.kind() == ErrorKind::PermissionDenied => {
                            Children::PermissionDenied
                        },
                        Err(e) if e.raw_os_error() == Some(6) => {
                            // invalid handle => assume not-a-directory
                            Children::Leaf
                        },
                        Err(e) => panic!(
                            "failed to open {} ({} entry) as dir: {}",
                            entry.name, entry.type_name, e,
                        ),
                    }
                };

                let (name, type_name) = entry.into_name_and_type();
                entries.push(DirEntry {
                    name: name,
                    type_name: type_name,
                    children,
                });
            },
            Err(e) => {
                eprintln!("error obtaining entry: {}", e);
            },
        }
    }
}


fn main() {
    let root_dir = NtDir::open("\\")
        .expect("failed to open root directory");
    let mut root_children = Vec::new();
    collect_children(root_dir, &mut root_children);
    let root = DirEntry {
        name: "\\".to_owned(),
        type_name: "".to_owned(),
        children: Children::Branch(root_children),
    };
    println!("{:#?}", root);
}
