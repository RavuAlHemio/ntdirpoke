mod interop;


use std::ffi::c_void;
use std::io;

use crate::nt_dir::interop::{
    DIRECTORY_QUERY, DIRECTORY_TRAVERSE, HANDLE, NTSTATUS, NtOpenDirectoryObject,
    NtQueryDirectoryObject, OBJECT_ATTRIBUTES, OBJECT_DIRECTORY_INFORMATION, OwnedUnicodeString,
    RtlNtStatusToDosError, STATUS_NO_MORE_ENTRIES, STATUS_SUCCESS,
};


fn wrap_windows_error(status: NTSTATUS) -> Result<(), io::Error> {
    if status == STATUS_SUCCESS {
        Ok(())
    } else {
        let windows_error = unsafe { RtlNtStatusToDosError(status) };
        Err(io::Error::from_raw_os_error(windows_error as i32))
    }
}


pub struct NtDir {
    handle: interop::HANDLE,
}
impl NtDir {
    pub fn open(path: &str) -> Result<Self, io::Error> {
        let mut path_u16 = OwnedUnicodeString::from(path);
        let path_us = path_u16.as_unicode_string();

        let mut handle = HANDLE::default();
        let mut attributes = OBJECT_ATTRIBUTES {
            Length: core::mem::size_of::<OBJECT_ATTRIBUTES>().try_into().unwrap(),
            RootDirectory: core::ptr::null_mut(),
            ObjectName: &path_us,
            Attributes: 0,
            SecurityDescriptor: core::ptr::null(),
            SecurityQualityOfService: core::ptr::null(),
        };
        let status = unsafe {
            NtOpenDirectoryObject(
                &mut handle,
                DIRECTORY_QUERY | DIRECTORY_TRAVERSE,
                &mut attributes,
            )
        };
        wrap_windows_error(status)?;
        Ok(Self {
            handle,
        })
    }

    pub fn get_entries(&self) -> Vec<Result<Entry, io::Error>> {
        // alright, let's query this object
        let mut restart_scan = true;
        let mut buf = vec![0u8; 4*1024*1024];
        let mut context = 0;
        let mut return_length = 0;
        let mut entries = Vec::new();
        loop {
            let status = unsafe {
                NtQueryDirectoryObject(
                    self.handle,
                    buf.as_mut_ptr() as *mut c_void,
                    buf.len().try_into().unwrap(),
                    true,
                    restart_scan,
                    &mut context,
                    &mut return_length,
                )
            };
            if status == STATUS_NO_MORE_ENTRIES {
                break;
            }
            if let Err(e) = wrap_windows_error(status) {
                entries.push(Err(e));
                continue;
            }
            restart_scan = false;

            let dir_info_ptr = buf.as_ptr() as *const OBJECT_DIRECTORY_INFORMATION;
            let dir_info_ref = unsafe { &*dir_info_ptr };
            let object_name = dir_info_ref.object_name.to_string();
            let type_name = dir_info_ref.object_type_name.to_string();
            entries.push(Ok(Entry {
                name: object_name,
                type_name,
            }));
        }
        entries
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Entry {
    pub name: String,
    pub type_name: String,
}
